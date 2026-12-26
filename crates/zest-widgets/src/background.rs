//! Background results can wake a sleeping host without sharing a UI or ECS world.
use crate::{Context, Ui};
use std::sync::{
    Arc, Mutex, MutexGuard, PoisonError, Weak,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, SyncSender, TryRecvError},
};

type Callback = Arc<dyn Fn() + Send + Sync>;

#[derive(Default)]
pub(crate) struct Wake {
    pub pending: AtomicBool,
    callback: Mutex<Option<Callback>>,
}

impl Wake {
    fn listener(&self) -> MutexGuard<'_, Option<Callback>> {
        self.callback.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn request(&self) -> Option<Callback> {
        // Publish this worker's writes to the frame even when joining a
        // pending request. Only the first request needs the listener lock.
        if self
            .pending
            .compare_exchange(true, true, Ordering::AcqRel, Ordering::Acquire)
            .is_ok()
        {
            return None;
        }
        // Publish the first request and select its listener together. An
        // installer racing this transition must not notify the same new
        // listener twice. Another worker may have won while we waited.
        let listener = self.listener();
        if self.pending.swap(true, Ordering::AcqRel) {
            return None;
        }
        listener.clone()
    }
}

/// Send this handle to any worker or async executor. Repeated requests before
/// a frame coalesce. Handles do not keep a context or its native window alive.
#[derive(Clone)]
pub struct RepaintSignal(Weak<Wake>);

impl RepaintSignal {
    /// Returns false if the context was dropped. Wake callbacks execute on
    /// the requesting thread and should enqueue a notification, then return.
    pub fn request(&self) -> bool {
        let Some(wake) = self.0.upgrade() else {
            return false;
        };
        if let Some(callback) = wake.request() {
            callback();
        }
        true
    }
}

impl Context {
    /// Create a weak handle that workers can use to wake this context.
    pub fn repaint_signal(&self) -> RepaintSignal {
        RepaintSignal(Arc::downgrade(&self.wake))
    }
    /// Whether a worker wakeup is pending. Starting a frame consumes the flag.
    pub fn repaint_requested(&self) -> bool {
        self.wake.pending.load(Ordering::Acquire)
    }
    /// Install a host wakeup. An already pending request also wakes the new
    /// listener. For a running desktop window this is installed by the runner.
    pub fn set_repaint_callback(&mut self, callback: impl Fn() + Send + Sync + 'static) {
        let callback: Callback = Arc::new(callback);
        let (previous, pending) = {
            let mut listener = self.wake.listener();
            (listener.replace(callback.clone()), self.repaint_requested())
        };
        // Captures may request a repaint in Drop (e.g. an unfinished
        // LoadRequest). Release them outside the lock and use the flag
        // observed at installation so that request gets just one wakeup.
        drop(previous);
        if pending {
            callback();
        }
    }
}
impl Ui<'_> {
    /// Use [Ui::request_repaint] for local work. A signal can outlive the UI closure.
    pub fn repaint_signal(&self) -> RepaintSignal {
        RepaintSignal(Arc::downgrade(self.previous.wake))
    }
}

/// Last published state of an [AsyncResource].
#[derive(Debug, Default)]
pub enum LoadState<T, E> {
    /// No request has been started.
    #[default]
    Idle,
    /// Waiting for [AsyncResource::poll] to publish a result or cancellation.
    Loading,
    /// The latest request produced a value.
    Ready(T),
    /// The latest request returned an application error.
    Failed(E),
    /// The request was cancelled or its producer was dropped without a result.
    Cancelled,
}

struct Pending<T, E> {
    receiver: Receiver<Result<T, E>>,
    owner: Arc<()>,
}

/// One application-owned resource, with at most one pending result. Starting a
/// newer load detaches the previous sender. Only [Self::poll] publishes data,
/// so the application chooses the frame boundary that observes it.
///
/// ```
/// # #[cfg(feature="default-fonts")] {
/// use zest_widgets::{AsyncResource, Context, LoadState};
/// let ctx = Context::new();
/// let mut file = AsyncResource::<String, std::io::Error>::new();
/// let request = file.begin(ctx.repaint_signal());
/// std::thread::spawn(move || request.finish(Ok("hello".into()))).join().unwrap();
/// assert!(ctx.repaint_requested());
/// assert!(matches!(file.poll(), LoadState::Ready(s) if s=="hello"));
/// # }
/// ```
pub struct AsyncResource<T, E> {
    state: LoadState<T, E>,
    pending: Option<Pending<T, E>>,
}
impl<T, E> Default for AsyncResource<T, E> {
    fn default() -> Self {
        Self::new()
    }
}
impl<T, E> AsyncResource<T, E> {
    /// Create an idle resource with no pending request.
    pub fn new() -> Self {
        Self {
            state: LoadState::Idle,
            pending: None,
        }
    }
    /// Start or replace a request. Move the returned producer into a task
    /// on the application's executor. No thread pool or runtime is installed.
    pub fn begin(&mut self, signal: RepaintSignal) -> LoadRequest<T, E> {
        let (sender, receiver) = mpsc::sync_channel(1);
        let pending = Pending {
            receiver,
            owner: Arc::new(()),
        };
        let owner = Arc::downgrade(&pending.owner);
        self.pending = Some(pending);
        self.state = LoadState::Loading;
        LoadRequest {
            sender: Some(sender),
            owner,
            signal,
        }
    }
    /// Borrow the published state without polling the result channel.
    pub fn state(&self) -> &LoadState<T, E> {
        &self.state
    }
    /// Detach the pending producer, if any. Returns whether a request was pending.
    /// The worker can detect cancellation with [LoadRequest::is_cancelled].
    pub fn cancel(&mut self) -> bool {
        if self.pending.take().is_none() {
            return false;
        }
        self.state = LoadState::Cancelled;
        true
    }
    /// Nonblocking. A dropped producer publishes cancellation instead of
    /// leaving a permanent loading placeholder.
    pub fn poll(&mut self) -> &LoadState<T, E> {
        if let Some(pending) = &self.pending {
            self.state = match pending.receiver.try_recv() {
                Ok(Ok(data)) => LoadState::Ready(data),
                Ok(Err(error)) => LoadState::Failed(error),
                Err(TryRecvError::Empty) => return &self.state,
                Err(TryRecvError::Disconnected) => LoadState::Cancelled,
            };
            self.pending = None;
        }
        &self.state
    }
}

/// Single-use producer for [AsyncResource::begin]. Dropping an unfinished
/// request lets the next poll observe [LoadState::Cancelled].
#[must_use = "move into a worker task or drop to cancel"]
pub struct LoadRequest<T, E> {
    sender: Option<SyncSender<Result<T, E>>>,
    owner: Weak<()>,
    signal: RepaintSignal,
}
impl<T, E> LoadRequest<T, E> {
    /// Cooperative cancellation check for expensive multistep work.
    pub fn is_cancelled(&self) -> bool {
        self.owner.strong_count() == 0
    }
    /// Publish once. Returns false when replaced, cancelled or dropped.
    pub fn finish(mut self, result: Result<T, E>) -> bool {
        if self.sender.take().unwrap().send(result).is_err() {
            return false;
        }
        self.signal.request();
        true
    }
}
impl<T, E> Drop for LoadRequest<T, E> {
    fn drop(&mut self) {
        if let Some(sender) = self.sender.take() {
            drop(sender);
            if !self.is_cancelled() {
                self.signal.request();
            }
        }
    }
}
