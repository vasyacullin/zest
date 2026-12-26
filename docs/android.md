# Running Zest on Android

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/android.md) · [简体中文](zh-CN/android.md) · [Español](es/android.md) · [日本語](ja/android.md) · [Português (Brasil)](pt-BR/android.md)

**On this page** · [Build the sample](#build-the-sample) · [Reuse the host](#reuse-the-host) · [Repeat the emulator checks](#repeat-the-emulator-checks)

The [Android entry point](../demos/android/src/lib.rs) runs the same
[Journal](../demos/adaptive/src/app.rs) as the desktop demo. The app keeps
notes in memory. It needs no network or storage permissions.

<img src="android.png" width="300" alt="The illustrated field journal running on Android 15 with search, filters, notes and a new entry button">

## Build the sample

Use Rust 1.95 or newer, a JDK, Android SDK platform 35, Build Tools 35,
platform-tools and the Android NDK. Set `ANDROID_HOME` to the SDK folder and
`ANDROID_NDK_ROOT` to the selected NDK directory. Put `adb` on `PATH`. From the
workspace root you can build the sample with the native text and accessibility
bridge or with the stock NativeActivity.

### Native editor and TalkBack

On Windows set `JAVA_HOME` to the JDK directory. The
[debug packaging script](../demos/android/build-native.ps1) uses
`cargo-ndk`, SDK Build Tools 35.0.0 and a local debug signing key.
Select your emulator from `adb devices` and replace the example serial.

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

For a phone, select `-Abi arm64-v8a` and use the printed APK path.
The two packaging methods use different debug keys. Use a clean test
device or sign both builds with the same key. Both packages have the
same app ID.

For a custom build, include
[ZestActivity.java](../crates/zest-platform/android/org/zestui/ZestActivity.java)
in the Android application and register `org.zestui.ZestActivity` as in the
[manifest](../demos/android/AndroidManifest.xml). Preserve the class name
and its `zestPublish`, `zestPoll` and `zestSystemBars` methods when using a shrinker.
Keep the native library name consistent with the `cdylib` target.
Retain `uiMode` and `fontScale` in `android:configChanges` so appearance
changes reach the current activity. The native theme reads both values
from Android resources without recreating the editor.

The focused text field uses a real `EditText`. The IME manages composing
spans, selection handles, magnification and the system edit menu. Native
UTF-16 offsets are checked and converted to UTF-8 byte offsets before
updating a Zest buffer. The adapter mirrors visible semantic nodes as
Android views for TalkBack. Name custom controls and provide semantic
values so the adapter can describe them. An open modal limits the exposed
tree. Actions carry the target's identity, so a delayed action cannot edit
a control that was replaced under the same key.

For a manual check, focus the search field, type a word on the software
keyboard, long-press to select it, then use Cut and Paste. Verify the
list updates. With `-NativeTheme`, type in the search field, increase the
system text size, enable dark mode and rotate the emulator while the
keyboard is visible. Continue typing, then restore the previous settings.
The field should keep focus and its contents. The detail pane should
follow the appearance in both orientations.

With TalkBack enabled, explore the filter buttons, activate
one and check the list again. `adb shell uiautomator dump` can inspect
the native nodes independently of speech output.

To run the [instrumentation test](../demos/android/tests/TestJournal.java),
install the native debug APK first. These commands launch a fresh journal
process on a disposable emulator. The test exercises a scroll action,
filter activation, native text editing and a UTF-16 selection spanning an
emoji. It also works while TalkBack is running.

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

A passing run prints `PASS` and `INSTRUMENTATION_CODE: -1`.

### Stock NativeActivity

For the smaller Rust-only host, use
[cargo-apk](https://github.com/rust-mobile/cargo-apk). This variant
has basic key and clipboard support and omits the Java bridge.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

With the default Cargo directory, the debug APK is
`target/debug/apk/zest-journal.apk` relative to the workspace root. It contains `arm64-v8a` and `x86_64` libraries and the
[font notices](../assets/fonts/licenses) in its `assets` folder. To build
only the emulator library append `--target x86_64-linux-android`. The
[manifest settings](../demos/android/Cargo.toml) select a minimum API level
of 26 and target API 35. The device also needs a compatible Vulkan driver.

Choose the intended emulator's serial from `adb devices`. These commands use
`emulator-5554` as an example.

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

The [build script](../demos/android/build.rs) sets 16 KiB ELF alignment for
the demo's shared library, including builds with NDK r27. When packaging a
different application, check both ELF alignment and APK alignment using the
[Android page size guide](https://developer.android.com/guide/practices/page-sizes).
Use a separate app identity and your own signing setup for distribution.

## Reuse the host

In an Android `cdylib` depend on `zest` with feature `android`. Use the
sample's `android_main` as the entry point. It receives
[winit's AndroidApp](https://docs.rs/winit/0.30.13/winit/platform/android/)
and retains a global activity reference for Java services. The unsafe pointer
borrow stays inside the application entry point. The libraries use safe Rust.
Avoid bringing in a second version of
[android-activity](https://docs.rs/android-activity/0.6.1/android_activity/).

Pass the app, activity, `WindowOptions`, `Context` and view closure to
`zest::android::run`. Keep the model in that closure. The host drops the
surface and GPU resources on suspension, then creates them again on resume.
Suspension also [releases cached text pixels](widgets.md#memory-pressure).
The same cleanup runs on winit memory warnings where available.

[Android API 34 and later](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29)
no longer deliver `onLowMemory` to NativeActivity. The host does not rely
on that callback to free background surfaces and caches.
A process restart loses an in-memory model. Save persistent data in the
application as needed.

- [Window insets](https://developer.android.com/develop/ui/views/layout/edge-to-edge)
  reserve space for system bars, cutouts and the on-screen keyboard. Use
  `ui.viewport()` to choose the layout and `ui.content_rect()` for placement
  in window coordinates. The host checks for a keyboard hidden by Back
  without redrawing when the insets stay unchanged.
- A field requests the system keyboard when focused. The
  [native editor](#native-editor-and-talkback) adds system selection,
  IME integration and TalkBack to the shared touch and clipboard support.
- Back maps to `ui.escape_pressed()` after the system keyboard dismisses.
  The sample closes popups, asks about unsaved edits, returns to the list,
  or calls `ui.minimize()` at the root.

## Repeat the emulator checks

Use `cargo-ndk` to run the desktop demo's GPU tests directly in an Android
shell. This binary has no Activity and does not install the APK. It checks
touch navigation, frame replay and pixel readback at 150% DPI using Vulkan.
The commands below target a dedicated x86_64 emulator with API level 26 or
newer. Adjust the serial to match your test device.

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

For a Rust-only cross-check run
`cargo check -p zest-android --target aarch64-linux-android --locked`.
To exercise the rendered UI on Windows, use a dedicated, unlocked Android 15
x86_64 emulator with gesture navigation and the default light keyboard.

The
[PowerShell test](../demos/android/emulator-smoke.ps1) restarts the stock NativeActivity demo,
types in a draft, sends the activity to the background and resumes editing.
It checks the save state, cancel prompt, rotation and Back behavior, and
verifies that resume keeps the same process. It checks the serial and AVD name before
sending input.

Sample setup for a disposable AVD named `zest_test` follows.
These display and keyboard settings persist on that AVD.

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

The script reads solid colors from screenshots in memory. It does not run
on a phone. The [headless tests](../demos/adaptive/src/tests.rs) cover the
same model at other sizes without assuming a particular device theme.
