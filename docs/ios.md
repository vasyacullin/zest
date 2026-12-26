# Building the experimental Zest iOS host

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/ios.md) · [简体中文](zh-CN/ios.md) · [Español](es/ios.md) · [日本語](ja/ios.md) · [Português (Brasil)](pt-BR/ios.md)

The [field journal](../demos/adaptive/src/main.rs) uses the shared Rust
view on iOS. The library and demo have been cross-checked for a 64-bit
iPhone and the Apple Silicon simulator. Linking the final app with the
Xcode SDK and exercising UIKit and Metal require a Mac. Neither a device
run nor an App Store distribution build has been verified here.

## Build for Simulator

Use macOS with Xcode selected as the developer directory and a recent
iOS simulator runtime. From the repository root on Apple Silicon, run

```sh
rustup target add aarch64-apple-ios-sim
bash demos/adaptive/ios/build-simulator.sh
```

For an Intel Mac select `x86_64-apple-ios` in both the target and bundle path. See the
[Rust iOS target guide](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html).
The [script](../demos/adaptive/ios/build-simulator.sh) builds a debug binary,
copies the [bundle settings](../demos/adaptive/ios/Info.plist), and signs
the local simulator app ad hoc. It prints the resulting path. When the
intended simulator is booted, use its UDID from `xcrun simctl list devices
booted`. Substitute the actual identifier for `SIMULATOR_UDID`.

```sh
xcrun simctl install SIMULATOR_UDID target/aarch64-apple-ios-sim/debug/ZestJournal.app
xcrun simctl launch SIMULATOR_UDID org.zestui.journal
```

For a device-target compile check use
`cargo check -p zest-adaptive --target aarch64-apple-ios --locked` after
adding that Rust target with `rustup target add aarch64-apple-ios`. A real device build also needs provisioning and
a signing identity. The sample targets iOS 15 or later.

## Host behavior to verify on a device

Enable the `ios` feature on the `zest` facade. Call `zest::ios::run` on the
main thread with `WindowOptions`, a `Context` and your view. The host uses
one application window with winit's application lifecycle.

- Check all four edges in portrait and landscape. The Metal drawable covers
  the window. `ui.viewport()` excludes system insets and the docked keyboard
  measured with UIKit's [keyboard layout guide](https://developer.apple.com/documentation/uikit/uiview/keyboardlayoutguide).
- Enter text in a draft, rotate and return from the background. Check the
  cursor, visible field and save button. The focused editor uses a UIKit
  `UITextView` over the corresponding logical bounds. Try selecting a
  word, moving the selection handles and using the native edit menu.
  Include a non-BMP character when testing the conversion between UTF-16
  and Rust byte offsets.
- Turn VoiceOver on and off while the app is running. The host maps visible
  Zest nodes to UIKit labels and controls with names, values and enabled
  states. Swipe between elements, activate a note, open a modal and verify
  that focus stays inside it. The editor itself is a UIKit accessibility
  element. Selection and VoiceOver are cross-compiled and still need a
  physical device test.
- Simulate a [memory warning](widgets.md#memory-pressure) while editing.
  Continue typing and confirm the draft and insertion point survive.
- Try **Копировать** with a Cyrillic note. The
  [pasteboard](https://developer.apple.com/documentation/uikit/uipasteboard/setdata%28_%3Aforpasteboardtype%3A%29)
  implementation uses plain UTF-8 data. The journal stores edits in process
  memory. Restarting the process discards the session.
