//! NativeActivity host. Keep a Java activity reference separately from the
//! native window, which Android can destroy and recreate on every resume.
pub use crate::{FrameRenderer, Result, WindowOptions, app::run_android as run};
pub use jni;
pub use winit::platform::android::activity::AndroidApp;

use jni::{
    Env, JValue, JavaVM,
    errors::Result as JavaResult,
    jni_sig, jni_str,
    objects::{JObject, JString},
    refs::Global,
};
use std::{
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use zest_widgets::{Edges, RepaintSignal};

/// An owned global reference to the running activity. The JNI entry point
/// retains it while Android still guarantees that the original is valid.
pub type Activity = Global<JObject<'static>>;

#[derive(Default)]
struct Insets {
    pending: AtomicBool,
    keyboard: AtomicBool,
    pixels: Mutex<[i32; 4]>,
}

pub(crate) struct Platform {
    app: AndroidApp,
    activity: Arc<Activity>,
    insets: Arc<Insets>,
    settle: Instant,
    api: i32,
}

impl Platform {
    pub fn new(app: AndroidApp, activity: Activity) -> Self {
        Self {
            app,
            activity: Arc::new(activity),
            insets: Arc::default(),
            settle: Instant::now() + Duration::from_millis(500),
            api: AndroidApp::sdk_version(),
        }
    }

    pub fn insets(&self, dpi: f64) -> Edges {
        let [left, top, right, bottom] =
            (*self.insets.pixels.lock().unwrap()).map(|n| (f64::from(n.max(0)) / dpi) as f32);
        Edges {
            left,
            top,
            right,
            bottom,
        }
    }

    pub fn keyboard_changed(&mut self) {
        self.settle = Instant::now() + Duration::from_millis(500);
    }

    pub fn keyboard_visible(&self) -> bool {
        self.insets.keyboard.load(Ordering::Acquire)
    }

    pub fn background(&self) {
        let activity = self.activity.clone();
        self.app.run_on_java_main_thread(Box::new(move || {
            java(|env| {
                env.call_method(
                    activity.as_ref(),
                    jni_str!("moveTaskToBack"),
                    jni_sig!("(Z)Z"),
                    &[JValue::Bool(true)],
                )?
                .z()
            });
        }));
    }

    // NativeActivity's content rectangle may cover system UI on edge-to-edge
    // displays. Read WindowInsets on the Java UI thread. Never block the
    // renderer waiting for the activity (particularly during suspend).
    pub fn refresh(&self, repaint: RepaintSignal, now: Instant, editing: bool) -> Option<Instant> {
        if !self.insets.pending.swap(true, Ordering::AcqRel) {
            let state = self.insets.clone();
            let activity = self.activity.clone();
            let api = self.api;
            self.app.run_on_java_main_thread(Box::new(move || {
                if let Some(Some((pixels, keyboard))) = java(|env| read_insets(env, &activity, api))
                {
                    let changed = state.keyboard.swap(keyboard, Ordering::AcqRel) != keyboard;
                    let mut last = state.pixels.lock().unwrap();
                    if changed || *last != pixels {
                        *last = pixels;
                        drop(last);
                        repaint.request();
                    }
                }
                state.pending.store(false, Ordering::Release);
            }));
        }
        // Back can dismiss the IME without sending an event to NativeActivity.
        // On resume the IME can arrive well after focus, especially during a
        // slow surface recreation. Keep a low-rate check while editing, even
        // when the keyboard hasn't appeared yet. A check alone never draws.
        if now < self.settle {
            Some(now + Duration::from_millis(50))
        } else if self.keyboard_visible() {
            Some(now + Duration::from_millis(180))
        } else if editing {
            Some(now + Duration::from_millis(750))
        } else {
            None
        }
    }

    pub fn copy(&self, text: &str) -> bool {
        java(|env| {
            let clipboard = clipboard(env, &self.activity)?;
            let label = env.new_string("Zest")?;
            let text = env.new_string(text)?;
            let clip = env.call_static_method(
                jni_str!("android/content/ClipData"), jni_str!("newPlainText"),
                jni_sig!("(Ljava/lang/CharSequence;Ljava/lang/CharSequence;)Landroid/content/ClipData;"),
                &[JValue::Object(&label), JValue::Object(&text)],
            )?.l()?;
            env.call_method(&clipboard, jni_str!("setPrimaryClip"), jni_sig!("(Landroid/content/ClipData;)V"), &[JValue::Object(&clip)])?;
            Ok(())
        }).is_some()
    }

    pub fn paste(&self) -> Option<String> {
        java(|env| {
            let clipboard = clipboard(env, &self.activity)?;
            let clip = env
                .call_method(
                    &clipboard,
                    jni_str!("getPrimaryClip"),
                    jni_sig!("()Landroid/content/ClipData;"),
                    &[],
                )?
                .l()?;
            if clip.is_null()
                || env
                    .call_method(&clip, jni_str!("getItemCount"), jni_sig!("()I"), &[])?
                    .i()?
                    == 0
            {
                return Ok(None);
            }
            let item = env
                .call_method(
                    &clip,
                    jni_str!("getItemAt"),
                    jni_sig!("(I)Landroid/content/ClipData$Item;"),
                    &[JValue::Int(0)],
                )?
                .l()?;
            let chars = env
                .call_method(
                    &item,
                    jni_str!("getText"),
                    jni_sig!("()Ljava/lang/CharSequence;"),
                    &[],
                )?
                .l()?;
            if chars.is_null() {
                return Ok(None);
            }
            let text = env
                .call_method(
                    &chars,
                    jni_str!("toString"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?
                .l()?;
            Ok(Some(env.as_cast::<JString>(&text)?.try_to_string(env)?))
        })
        .flatten()
    }
}

fn java<T>(f: impl FnOnce(&mut Env<'_>) -> JavaResult<T>) -> Option<T> {
    JavaVM::singleton()
        .and_then(|vm| {
            vm.attach_current_thread(|env| {
                let result = f(env);
                if result.is_err() && env.exception_check() {
                    env.exception_clear();
                }
                result
            })
        })
        .map_err(|err| eprintln!("Zest Android service: {err}"))
        .ok()
}

fn clipboard<'a>(env: &mut Env<'a>, activity: &Activity) -> JavaResult<JObject<'a>> {
    let name = env.new_string("clipboard")?;
    env.call_method(
        activity.as_obj(),
        jni_str!("getSystemService"),
        jni_sig!("(Ljava/lang/String;)Ljava/lang/Object;"),
        &[JValue::Object(&name)],
    )?
    .l()
}

fn read_insets(
    env: &mut Env<'_>,
    activity: &Activity,
    api: i32,
) -> JavaResult<Option<([i32; 4], bool)>> {
    let window = env
        .call_method(
            activity.as_obj(),
            jni_str!("getWindow"),
            jni_sig!("()Landroid/view/Window;"),
            &[],
        )?
        .l()?;
    let view = env
        .call_method(
            &window,
            jni_str!("getDecorView"),
            jni_sig!("()Landroid/view/View;"),
            &[],
        )?
        .l()?;
    let insets = env
        .call_method(
            &view,
            jni_str!("getRootWindowInsets"),
            jni_sig!("()Landroid/view/WindowInsets;"),
            &[],
        )?
        .l()?;
    if insets.is_null() {
        return Ok(None);
    }
    let mut pixels = [0; 4];
    let keyboard;
    if api >= 30 {
        let mut mask = env
            .call_static_method(
                jni_str!("android/view/WindowInsets$Type"),
                jni_str!("ime"),
                jni_sig!("()I"),
                &[],
            )?
            .i()?;
        keyboard = env
            .call_method(
                &insets,
                jni_str!("isVisible"),
                jni_sig!("(I)Z"),
                &[JValue::Int(mask)],
            )?
            .z()?;
        for key in [jni_str!("systemBars"), jni_str!("displayCutout")] {
            mask |= env
                .call_static_method(
                    jni_str!("android/view/WindowInsets$Type"),
                    key,
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?;
        }
        let area = env
            .call_method(
                &insets,
                jni_str!("getInsets"),
                jni_sig!("(I)Landroid/graphics/Insets;"),
                &[JValue::Int(mask)],
            )?
            .l()?;
        for (value, field) in pixels.iter_mut().zip([
            jni_str!("left"),
            jni_str!("top"),
            jni_str!("right"),
            jni_str!("bottom"),
        ]) {
            *value = env.get_field(&area, field, jni_sig!("I"))?.i()?;
        }
    } else {
        for (value, method) in pixels.iter_mut().zip([
            jni_str!("getSystemWindowInsetLeft"),
            jni_str!("getSystemWindowInsetTop"),
            jni_str!("getSystemWindowInsetRight"),
            jni_str!("getSystemWindowInsetBottom"),
        ]) {
            *value = env
                .call_method(&insets, method, jni_sig!("()I"), &[])?
                .i()?;
        }
        keyboard = pixels[3]
            > env
                .call_method(
                    &insets,
                    jni_str!("getStableInsetBottom"),
                    jni_sig!("()I"),
                    &[],
                )?
                .i()?;
    }
    Ok(Some((pixels, keyboard)))
}
