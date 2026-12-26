#![cfg(feature = "default-fonts")]
use std::sync::{
    Arc,
    atomic::{AtomicU32, Ordering},
};
use zest_widgets::prelude::*;

fn render(ctx: &mut Context) {
    ctx.frame(FrameInput::new(64.0, 64.0), |_| {}).unwrap();
}

#[test]
fn only_one_callback_per_frame_even_from_multiple_threads() {
    let mut ctx = Context::new();
    let signal = ctx.repaint_signal();
    let count = Arc::new(AtomicU32::new(0));
    assert!(signal.request());
    let callback = count.clone();
    ctx.set_repaint_callback(move || {
        callback.fetch_add(1, Ordering::Relaxed);
    });
    assert_eq!(count.load(Ordering::Relaxed), 1);
    render(&mut ctx);
    std::thread::scope(|scope| {
        for _ in 0..8 {
            scope.spawn(|| {
                for _ in 0..50 {
                    assert!(signal.request());
                }
            });
        }
    });
    assert!(ctx.repaint_requested());
    assert_eq!(count.load(Ordering::Relaxed), 2);
    ctx.frame(FrameInput::new(64.0, 64.0), |ui| {
        assert!(ui.repaint_signal().request());
    })
    .unwrap();
    assert_eq!(count.load(Ordering::Relaxed), 3);
    assert!(ctx.repaint_requested());
    render(&mut ctx);
    assert!(!ctx.repaint_requested());
    drop(ctx);
    assert!(!signal.request());
}

#[test]
fn replacing_a_callback_can_drop_a_load_request_and_notify_the_new_listener_once() {
    // A watchdog turns a lock regression into a test failure instead of
    // hanging the entire test binary. The worker owns all context state.
    let (done, completion) = std::sync::mpsc::channel();
    let worker = std::thread::spawn(move || {
        let mut ctx = Context::new();
        for already_pending in [false, true] {
            let mut job = AsyncResource::<(), ()>::new();
            let signal = ctx.repaint_signal();
            let request = job.begin(signal.clone());
            ctx.set_repaint_callback(move || {
                assert!(!request.is_cancelled());
            });
            if already_pending {
                assert!(signal.request());
            }
            let count = Arc::new(AtomicU32::new(0));
            let notifications = count.clone();
            ctx.set_repaint_callback(move || {
                notifications.fetch_add(1, Ordering::Relaxed);
            });
            assert!(matches!(job.poll(), LoadState::Cancelled));
            assert!(ctx.repaint_requested());
            assert!(signal.request());
            assert_eq!(count.load(Ordering::Relaxed), 1);
            render(&mut ctx);
            assert!(!ctx.repaint_requested());
        }
        done.send(()).unwrap();
    });
    completion
        .recv_timeout(std::time::Duration::from_secs(30))
        .expect("replacing a repaint callback must release its captures outside the lock");
    worker.join().unwrap();
}

#[test]
fn a_racing_install_and_reentrant_signal_notify_the_new_listener_once() {
    let mut ctx = Context::new();
    let signal = ctx.repaint_signal();
    let start = std::sync::Barrier::new(2);
    for _ in 0..32 {
        let count = Arc::new(AtomicU32::new(0));
        std::thread::scope(|scope| {
            scope.spawn(|| {
                start.wait();
                assert!(signal.request());
            });
            let nested = signal.clone();
            let notifications = count.clone();
            start.wait();
            ctx.set_repaint_callback(move || {
                notifications.fetch_add(1, Ordering::Relaxed);
                assert!(nested.request());
            });
        });
        assert_eq!(count.load(Ordering::Relaxed), 1);
        assert!(ctx.repaint_requested());
        render(&mut ctx);
    }
}

#[test]
fn newest_resource_wins_and_disconnect_never_stays_pending() {
    let mut ctx = Context::new();
    let mut resource = AsyncResource::<String, &str>::new();
    let stale = resource.begin(ctx.repaint_signal());
    let live = resource.begin(ctx.repaint_signal());
    assert!(stale.is_cancelled());
    assert!(!stale.finish(Ok("obsolete".to_owned())));
    assert!(!ctx.repaint_requested());
    std::thread::spawn(move || assert!(live.finish(Ok("current".to_owned()))))
        .join()
        .unwrap();
    assert!(ctx.repaint_requested());
    assert!(matches!(resource.state(), LoadState::Loading));
    assert!(matches!(resource.poll(),LoadState::Ready(s) if s=="current"));
    render(&mut ctx);
    let abandoned = resource.begin(ctx.repaint_signal());
    drop(abandoned);
    assert!(ctx.repaint_requested());
    assert!(matches!(resource.poll(), LoadState::Cancelled));
    let retry = resource.begin(ctx.repaint_signal());
    assert!(retry.finish(Err("offline")));
    assert!(matches!(resource.poll(), LoadState::Failed("offline")));
    let stop = resource.begin(ctx.repaint_signal());
    assert!(resource.cancel());
    assert!(!stop.finish(Ok("late".to_owned())));
    assert!(!resource.cancel());
    let last = resource.begin(ctx.repaint_signal());
    drop(resource);
    assert!(last.is_cancelled());
}
