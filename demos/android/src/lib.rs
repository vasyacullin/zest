//! Minimal NativeActivity entry point. All UI code is shared with zest-adaptive.
#![cfg(target_os = "android")]

use zest::android::{
    self, AndroidApp, WindowOptions,
    jni::{JavaVM, objects::JObject, refs::Global},
};
use zest_adaptive::{Journal, context};

// SAFETY: android-activity looks up this unique Rust entry point by name.
// No other object in this application exports android_main.
#[allow(unsafe_code)]
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    let activity = JavaVM::singleton().and_then(|vm| {
        vm.attach_current_thread(|env| {
            // SAFETY: NativeActivity owns this global reference until the app
            // is dropped. Borrow it only inside the callback and retain our own
            // global for UI-thread callbacks that may outlive a window surface.
            let raw = app.activity_as_ptr().cast();
            let borrowed = unsafe { env.as_cast_raw::<Global<JObject>>(&raw)? };
            let object: &JObject = borrowed.as_ref();
            env.new_global_ref(object)
        })
    });
    if let Err(error) = activity
        .map_err(Into::into)
        .and_then(|activity| run(app, activity))
    {
        eprintln!("Zest journal failed: {error}");
    }
}

fn run(app: AndroidApp, activity: android::Activity) -> android::Result {
    let mut journal = Journal::new()?;
    let mut options = WindowOptions::new("Полевой дневник");
    options.native_theme = cfg!(feature = "native-theme");
    options.renderer.sample_count = 4;
    android::run(app, activity, options, context(), |ui| journal.ui(ui))
}
