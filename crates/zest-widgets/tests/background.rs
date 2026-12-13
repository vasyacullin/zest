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
