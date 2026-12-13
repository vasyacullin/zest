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
    bridge: Option<crate::mobile::Bridge>,
    sent: String,
    sequence: u64,
}

impl Platform {
    pub fn new(app: AndroidApp, activity: Activity) -> Self {
        let native = java(|env| {
            let class = env.get_object_class(activity.as_obj())?;
            let name = env
                .call_method(
                    &class,
                    jni_str!("getName"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?
                .l()?;
            Ok(env.as_cast::<JString>(&name)?.try_to_string(env)? == "org.zestui.ZestActivity")
        })
        .unwrap_or(false);
        Self {
            bridge: native.then(crate::mobile::Bridge::default),
            sent: String::new(),
            sequence: 0,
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

    pub fn native(&self) -> bool {
        self.bridge.is_some()
    }

    pub fn theme(&self) -> zest_widgets::Theme {
        use winit::platform::android::activity::ndk::configuration::UiModeNight;
        use zest_widgets::Color;
        // The NativeActivity configuration snapshot can lag a Java
        // onConfigurationChanged callback. Read appearance and type scale
        // from the same live Resources instance.
        let (dark, scale) = java(|env| {
            let resources = env
                .call_method(
                    self.activity.as_obj(),
                    jni_str!("getResources"),
                    jni_sig!("()Landroid/content/res/Resources;"),
                    &[],
                )?
                .l()?;
            let config = env
                .call_method(
                    &resources,
                    jni_str!("getConfiguration"),
                    jni_sig!("()Landroid/content/res/Configuration;"),
                    &[],
                )?
                .l()?;
            let scale = env
                .get_field(&config, jni_str!("fontScale"), jni_sig!("F"))?
                .f()?;
            let mode = env
                .get_field(&config, jni_str!("uiMode"), jni_sig!("I"))?
                .i()?;
            // Configuration.UI_MODE_NIGHT_MASK and UI_MODE_NIGHT_YES.
            Ok((mode & 0x30 == 0x20, scale))
        })
        .unwrap_or_else(|| {
            (
                matches!(self.app.config().ui_mode_night(), UiModeNight::Yes),
                1.,
            )
        });
        let mut theme = crate::native::native_theme(dark);
        theme.body.size *= scale.clamp(0.5, 3.);
        if self.native() {
            java(|env| {
                env.call_method(
                    self.activity.as_obj(),
                    jni_str!("zestSystemBars"),
                    jni_sig!("(Z)V"),
                    &[JValue::Bool(dark)],
                )?
                .v()
            });
        }
        if self.api >= 31 {
            let color = |field, default| {
                java(|env| {
                    let resource = env
                        .get_static_field(jni_str!("android/R$color"), field, jni_sig!("I"))?
                        .i()?;
                    let value = env
                        .call_method(
                            self.activity.as_obj(),
                            jni_str!("getColor"),
                            jni_sig!("(I)I"),
                            &[JValue::Int(resource)],
                        )?
                        .i()?;
                    Ok(Color::rgb(value as u32))
                })
                .unwrap_or(default)
            };
            let c = &mut theme.colors;
            c.accent = color(
                if dark {
                    jni_str!("system_accent1_200")
                } else {
                    jni_str!("system_accent1_600")
                },
                c.accent,
            );
            c.background = color(
                if dark {
                    jni_str!("system_neutral1_900")
                } else {
                    jni_str!("system_neutral1_50")
                },
                c.background,
            );
            c.surface = color(
                if dark {
                    jni_str!("system_neutral1_800")
                } else {
                    jni_str!("system_neutral1_10")
                },
                c.surface,
            );
            c.text = color(
                if dark {
                    jni_str!("system_neutral1_100")
                } else {
                    jni_str!("system_neutral1_900")
                },
                c.text,
            );
        }
        crate::native::finish(&mut theme);
        theme
    }
    pub fn poll_actions(&mut self, ctx: &mut zest_widgets::Context, native_theme: bool) -> bool {
        let Some(bridge) = self.bridge.as_ref() else {
            return false;
        };
        let Some(data) = java(|env| {
            let result = env
                .call_method(
                    self.activity.as_obj(),
                    jni_str!("zestPoll"),
                    jni_sig!("()Ljava/lang/String;"),
                    &[],
                )?
                .l()?;
            if result.is_null() {
                return Ok(None);
            }
            Ok(Some(env.as_cast::<JString>(&result)?.try_to_string(env)?))
        })
        .flatten() else {
            return false;
        };
        let Ok(events) = serde_json::from_str::<Vec<crate::mobile::Action>>(&data) else {
            return false;
        };
        for e in events {
            self.sequence = self.sequence.max(e.seq);
            if native_theme && e.kind == "appearance" {
                crate::native::apply(ctx, self.theme(), false);
            } else {
                bridge.apply(ctx, e);
            }
        }
        self.sent.clear();
        true
    }
    pub fn publish(&mut self, ctx: &zest_widgets::Context, scale: f64) {
        let Some(bridge) = self.bridge.as_mut() else {
            return;
        };
        let Ok(data) = serde_json::to_string(
            &serde_json::json!({"seq":self.sequence,"items":bridge.snapshot(ctx,scale)}),
        ) else {
            return;
        };
        if self.sent == data {
            return;
        }
        if java(|env| {
            let json = env.new_string(&data)?;
            env.call_method(
                self.activity.as_obj(),
                jni_str!("zestPublish"),
                jni_sig!("(Ljava/lang/String;)V"),
                &[JValue::Object(&json)],
            )?
            .v()
        })
        .is_some()
        {
            self.sent = data;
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
