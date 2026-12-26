# Choosing Zest for a Rust GUI

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/choosing-zest.md) · [简体中文](zh-CN/choosing-zest.md) · [Español](es/choosing-zest.md) · [日本語](ja/choosing-zest.md) · [Português (Brasil)](pt-BR/choosing-zest.md)

**On this page** · [When is Zest a good fit?](#when-is-zest-a-good-fit) · [Is Zest immediate mode or retained mode?](#is-zest-immediate-mode-or-retained-mode) · [Which Cargo features do I need?](#which-cargo-features-do-i-need) · [How does writing a UI differ in Zest, egui, Iced and Slint?](#how-does-writing-a-ui-differ-in-zest-egui-iced-and-slint) · [How does Zest compare with GPUI, gpui-fast and dear-imgui-rs?](#how-does-zest-compare-with-gpui-gpui-fast-and-dear-imgui-rs) · [What should I verify before shipping?](#what-should-i-verify-before-shipping)

Zest is a Rust GUI library for applications that need immediate-mode controls, persistent layout and the option to render through wgpu. A good way to evaluate it is to build one interaction from your app and test it twice, once without a window and once on your target GPU.

## When is Zest a good fit?

| Your project | What Zest provides | Try it |
| --- | --- | --- |
| A desktop editor | A command palette, undo, virtual tables, docking and a property inspector | [Move a tab between windows](demos.md#two-window-docking) |
| A game tool or visualizer | An owned UI frame and a render bundle for an existing wgpu pass | [Draw a live texture](widgets.md#embed-in-a-wgpu-application) |
| A data entry app | Named fields, keyboard input and a headless test harness | [Submit a form in a test](quickstart.md#test-the-form-without-a-window) |
| A design tool | Editable gradients, vector paths, isolated layers and live JSON themes | [Change a gradient and copy the Rust code](demos.md#gradient-editor) |

## Is Zest immediate mode or retained mode?

Both. The application declares controls in a closure each frame. A persistent `Context` tracks identity, focus, scrolling and layout. Use a stable key for each row that can move. Your model owns the data. The [widget guide](widgets.md#identity-and-input) explains how keys survive a reorder.

## Which Cargo features do I need?

Choose `desktop` for a native window, `widgets` for CPU-only widget frames or `widgets,gpu` to share your renderer. The default build provides a low-level scene and paint commands. The package on crates.io is [`zest-ui`](https://crates.io/crates/zest-ui). The local workspace uses [separate crates](reference.md#structure). Check the [feature table](reference.md#choose-a-feature-set) before copying imports between the two.

## How does writing a UI differ in Zest, egui, Iced and Slint?

| Library | Where does a click change the counter? |
| --- | --- |
| [Zest](../README.md#build-an-app) | The Rust view closure checks `.clicked()` and increments a captured value. The same `Context` retains widget state and layout across frames. |
| [egui](https://docs.rs/egui/latest/egui/) | The immediate-mode Rust UI can read a button response and update application data in the same function. |
| [Iced](https://book.iced.rs/architecture.html) | The view connects a button to a message. An update function handles the message and changes the model. |
| [Slint](https://docs.rs/slint/latest/slint/) | A component declared in `.slint` markup can expose properties and callbacks to Rust. Write the markup inline or in a separate file. |

For an editor, try a harder case than a counter. Move a row while a field has focus, undo the edit, then run that interaction in CI. In Zest, start with [stable keys](widgets.md#identity-and-input), [history](extras.md#undo-and-redo) and a [windowless test](widgets.md#drive-an-app-without-a-window). The CPU measurements below cover a different set of libraries.

## How does Zest compare with GPUI, gpui-fast and dear-imgui-rs?

In the [recorded Windows run](../README.md#cpu-frame-benchmarks), preparing 4,800 colored rectangles took **516.4 µs** at p50 in Zest, **3,752.5 µs** in GPUI, **2,034.2 µs** in gpui-fast and **429.1 µs** in dear-imgui-rs. In the scrolling case with 240 buttons, all three alternatives recorded a lower p50 than Zest.

The CPU was fully loaded. The adapters produce different outputs and the test omits text, GPU execution and presentation. The results describe these scenes on one machine. To evaluate your own app, [recalculate the table or run the comparison](../benchmarks/README.md), then [measure text and real input](performance.md#widget-frames) and profile presentation separately.

## What should I verify before shipping?

- **Native appearance.** Zest draws its controls. [System styling](themes.md#platform-appearance) uses platform colors, fonts and metrics where available. Check the [accessibility bridge](accessibility.md) with your screen reader.
- **Browser support.** The [WebAssembly demo](../demos/webgpu/README.md) needs WebGPU. It renders to a canvas and uses an HTML input for editing.
- **Mobile support.** [Android](android.md) has a native editor and TalkBack bridge. [iOS](ios.md) is experimental. Verify input, selection and VoiceOver on a device.
- **Languages and fonts.** The [bundled fonts](../assets/fonts/README.md) cover the Latin, Cyrillic and Arabic samples. Supply appropriate fonts for Chinese, Japanese, Korean or emoji.
- **API changes.** Review the [migration notes](reference.md#upgrading-from-02) before upgrading a custom renderer.
