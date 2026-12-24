//! Opt-in native frame diagnostics. No input payloads, document names or paths.
use std::time::Duration;

#[derive(Clone, Copy)]
#[repr(usize)]
pub enum Phase {
    Input,
    Build,
    View,
    Model,
    Layout,
    Text,
    Paint,
    Render,
    TextureSync,
    Wsi,
    Submit,
    Present,
}

#[cfg(not(target_arch = "wasm32"))]
mod native {
    use super::{Duration, Phase};
    use std::{
        cell::RefCell,
        sync::OnceLock,
        time::{Instant, SystemTime, UNIX_EPOCH},
    };

    const COUNT: usize = 12;
    #[derive(Default)]
    struct Times {
        us: [u128; COUNT],
        inputs: u32,
        builds: u32,
    }
    thread_local! { static TIMES: RefCell<Times> = RefCell::new(Times::default()); }

    pub struct Span(Option<(Phase, Instant)>);
    impl Drop for Span {
        fn drop(&mut self) {
            if let Some((phase, start)) = self.0 {
                TIMES.with_borrow_mut(|trace| {
                    trace.us[phase as usize] += start.elapsed().as_micros();
                    trace.inputs += u32::from(matches!(phase, Phase::Input));
                    trace.builds += u32::from(matches!(phase, Phase::Build));
                });
            }
        }
    }

    fn enabled() -> bool {
        static TRACE: OnceLock<bool> = OnceLock::new();
        *TRACE.get_or_init(|| std::env::var("SURA_FRAME_TRACE").as_deref() == Ok("1"))
    }

    pub fn span(phase: Phase) -> Span {
        Span(enabled().then(|| (phase, Instant::now())))
    }

    pub fn finish(elapsed: Duration, [w, h]: [u32; 2], status: &str) {
        if !enabled() {
            return;
        }
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_micros();
        let Times { us, inputs, builds } = TIMES.with_borrow_mut(std::mem::take);
        let [
            input,
            build,
            view,
            model,
            layout,
            text,
            paint,
            render,
            sync,
            wsi,
            submit,
            present,
        ] = us;
        let elapsed = elapsed.as_micros();
        eprintln!(
            "SURA_TRACE,{now},{elapsed},{w},{h},{status},{inputs},{builds},{input},{build},{view},{model},{layout},{text},{paint},{render},{sync},{wsi},{submit},{present}"
        );
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub use native::{finish, span};
#[cfg(target_arch = "wasm32")]
mod wasm {
    use super::{Duration, Phase};

    // Callers end phases explicitly with drop() on every target. A zero-sized
    // guard keeps that contract without reading a clock in the browser.
    pub struct Span;
    impl Drop for Span {
        fn drop(&mut self) {}
    }

    pub fn span(_: Phase) -> Span {
        Span
    }
    pub fn finish(_: Duration, _: [u32; 2], _: &str) {}
}
#[cfg(target_arch = "wasm32")]
pub use wasm::{finish, span};
