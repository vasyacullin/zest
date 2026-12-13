# Running Zest on Android

The [Android entry point](../demos/android/src/lib.rs) runs the same
[Journal](../demos/adaptive/src/app.rs) as the desktop demo. The app keeps
notes in memory. It needs no network or storage permissions.

<img src="android.png" width="300" alt="The illustrated field journal running on Android 15 with search, filters, notes and a new entry button">

## Build the sample

Use Rust 1.95 or newer, a JDK, Android SDK platform 35, Build Tools 35,
platform-tools and the Android NDK. Set `ANDROID_HOME` to the SDK folder and
`ANDROID_NDK_ROOT` to the selected NDK directory. Put `adb` on `PATH`. From the
workspace root, use [cargo-apk](https://github.com/rust-mobile/cargo-apk).

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

The debug APK is `target/debug/apk/zest-journal.apk`, relative to the Cargo
target directory. It contains `arm64-v8a` and `x86_64` libraries and the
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
[winit's AndroidApp](https://docs.rs/winit/0.30.13/winit/platform/android/index.html)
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
- A field requests the system keyboard on focus or a new tap. Android
  key events and plain-text clipboard operations are wired up. NativeActivity
  does not provide a complete rich IME or selection-handle integration here.
- Back maps to `ui.escape_pressed()` after the system keyboard dismisses.
  The sample closes popups, asks about unsaved edits, returns to the list,
  or calls `ui.minimize()` at the root. The Android accessibility bridge
  for TalkBack is still pending.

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
x86_64 emulator with gesture navigation and the default light keyboard. The
[PowerShell test](../demos/android/emulator-smoke.ps1) restarts the demo,
types in a draft, sends the activity to the background and resumes editing.
It checks the save state, cancel prompt, rotation and Back behavior, and
verifies that resume keeps the same process. It checks the serial and AVD name before
sending input. Sample setup for a disposable AVD named `zest_test` follows.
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
