# Zest themes, system appearance and live JSON editing

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/themes.md) · [简体中文](zh-CN/themes.md) · [Español](es/themes.md) · [日本語](ja/themes.md) · [Português (Brasil)](pt-BR/themes.md)

**On this page** · [Platform appearance](#platform-appearance) · [File format](#file-format) · [Live reload](#live-reload) · [Visual editing](#visual-editing)

The optional `theme-files` feature provides JSON import and export on `Theme`.
Add `desktop` for a native window. To try live editing, run the gallery with
the [Orchard preset](../demos/gallery/themes/orchard.json).

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

Save changes while the gallery is open, or drop a local JSON file into the
window. Select a built-in scheme to stop watching it. **Edit** opens a live
preview. Choose an accent swatch or expand **Custom color** to edit
saturation, value, hue and hex. The editor picks light or dark button text
from the accent's luminance. **Copy JSON** exports a complete theme to the clipboard. Escape
discards the preview, and **Apply** keeps changes in memory. The gallery
leaves the original file untouched.

## Platform appearance

The snippets using `PlatformStyle`, `apply_native_theme` and macOS controls
require the local checkout. With `zest-ui` 0.3.0 from crates.io, use
`WindowOptions::new("Notes").with_native_theme(true)` for system styling.

Platform styling is opt-in per window. The default leaves the context's theme
and fonts unchanged. With the desktop feature, start a window like this.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```no_run
# #[cfg(feature = "desktop")] {
use zest::prelude::*;

let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
run_with(options, Context::new(), |ui| {
    ui.heading("Notes");
    ui.primary_button("Create");
})?;
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

The existing `.with_native_theme(true)` enables the same setting.
`PlatformStyle::Classic` leaves your context intact. The host reads the
system appearance when opening the window and updates the
theme on supported appearance changes. Zest draws its own controls using
the resulting colors, fonts, spacing and corner radii. Windows uses
UISettings and looks for Segoe UI. macOS uses AppKit colors and font size.
On Linux the host consults GNOME settings and fontconfig when available.
Android uses the system font scale and, on API 31 or later, system palette
resources. UIKit supplies appearance information on iOS. The host keeps
bundled fallback fonts if a system font is unavailable.

For a one-time theme without changing the font collection, call
`zest::desktop::native_theme(dark)`. Use
`zest::desktop::apply_native_theme(&mut ctx, dark)` to also try loading the
system font for an embedded or offscreen view. Explicit styles on a button take
precedence over its component defaults. To try the editor and compare
the two startup modes, run [Studio](demos.md#studio).

The [Android journal](android.md) running with `-NativeTheme` changes its
palette and system bar icons when Android switches modes.

<p align="center">
  <img src="android-native-light.png" width="32%" alt="Journal in the Android light theme">
  <img src="android-native-dark.png" width="32%" alt="Same journal after Android switched to dark mode">
</p>

### macOS controls

On macOS the [settings example](demos.md#macos-settings) uses the system
window frame and reads AppKit colors, font metrics, Increase Contrast and
Reduce Motion. The host checks for changes when the window regains focus.
Zest renders the controls and handles their input, focus and
accessibility tree. This works without a SwiftUI view hierarchy.

Use `Theme::macos(false)` for a portable light preview or `Theme::macos(true)`
for dark. The controls include compact buttons, trailing switches, checkboxes,
radio buttons, sliders, combo boxes and text fields. To try a different
accent, call `theme.with_accent(Color::rgb(0x0069da))`. This updates the
selection, focus and foreground colors together.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.theme = Theme::macos(false);
let mut query = TextBuffer::new("");
let mut size = 1;
let mut icons = true;
ctx.frame(FrameInput::new(420., 220.), |ui| {
    ui.add(TextEdit::search(&mut query).named("Search").placeholder("Search"));
    ui.segmented("Size", &mut size, &["Small", "Medium", "Large"]);
    ui.switch(&mut icons, "Show icons");
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`TextEdit::search` uses the regular editor and reports `submitted()` on Enter.
`ui.segmented` reports `changed()` when the bound index changes.
With a segment focused, use Left, Right, Home or End to move the selection.
Both widgets also work with classic themes.

## File format

Every file needs `"version": 1`. Unspecified tokens inherit from `base`.
Choose `light` (default), `dark` or `contrast`. Version 1 accepts UTF-8 files
up to 64 KiB. An unknown field or invalid value returns an error.

```rust
use zest::prelude::*;

let theme = Theme::from_json(r##"{
    "version": 1,
    "base": "dark",
    "colors": {
        "accent": "#74f0d4",
        "selection": "#369e8760",
        "on_accent": "#112921"
    },
    "components": {
        "button_background": "#305f53",
        "button_text": "#ffffff",
        "button_radius": 9,
        "button_padding": 12
    },
    "body": { "size": 15, "weight": 520 },
    "radius": 12,
    "transition_ms": 0
}"##)?;
assert_eq!(theme.colors.background, Theme::dark().colors.background);
assert_eq!(theme.colors.selection.0, [0x36, 0x9e, 0x87, 0x60]);
let export = theme.to_json()?;
assert_eq!(Theme::from_json(&export)?, theme);
# Ok::<(), zest::widgets::ThemeError>(())
```

| Token | Values |
| --- | --- |
| `colors` | sRGB strings `#RRGGBB` or `#RRGGBBAA`, with alpha last |
| `body`, `heading`, `caption` | A font with `size` from 1 to 128 logical pixels and integer `weight` from 1 to 1000 |
| `control_height` | 1 to 512 logical pixels |
| `gap` and `radius` | 0 to 512 logical pixels |
| `transition_ms` | 0 to 60000 milliseconds, zero disables transitions |

The color tokens are `background`, `surface`, `raised`, `text`, `muted`,
`border`, `control`, `accent`, `on_accent`, `selection`, `focus` and `danger`.
The optional `components` object accepts `button_background`,
`button_text`, `label_text` and `heading_text` as hex colors, plus
`button_radius` and `button_padding` from 0 to 512 logical pixels and
`editor_height` from 1 to 512 logical pixels. Set `control_style` to
`"macos"` for macOS control geometry and painting with your own palette,
or `"classic"` for the default. Legacy files use `"classic"`.
Omit a field to use the normal component style. The Rust equivalents live
on `Theme::components`.

Test the chosen font sizes with the application's scale factors, layout and
fallback fonts.

## Live reload

For one read use `Theme::read_json(path)`. For a live file keep a
`ThemeWatcher` alongside the context. Only the watcher starts a worker.
It reads at startup and every 350 ms. A change in file contents or read error
wakes the view. Call `poll` inside the frame callback. The host has then
cleared the previous wakeup, so newer changes can request another frame.
A changed theme takes effect on the next frame.

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
ctx.frame(Size::new(640.0, 480.0), |ui| {
    if source.poll() {
        ui.set_theme(source.theme());
    }
    if let Some(message) = source.error() {
        ui.caption(message);
    }
    ui.heading("Live preview");
})?;
# Ok(()) }
# render(&mut ctx, &mut source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

The watcher retains the last valid theme through a parse failure or deletion.
Before the first successful read it uses the supplied fallback. Dropping it
stops observation. The [gallery integration](../demos/gallery/src/theme.rs)
uses `ui.set_theme` when polling from inside an existing view.

## Visual editing

`ThemeEditor::new(theme)` creates an in-memory draft. The editor includes
a color picker, component overrides and controls for spacing, typography
and transition timing. Its `show` method updates the window on the next frame.
Put it in a scrollable panel and keep the editor between frames.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` creates a new file without
replacing an existing one. `ThemeEditor::open(path, ctx.repaint_signal())`
starts with an existing file. Both watch for external changes. A clean draft
updates automatically. If both versions change, the editor keeps the local
draft and reports the conflict. Choose **Reload** to discard local edits or
**Save as** in Studio to keep a separate copy. Failed reads preserve the draft.
Only an explicit save writes to disk.

A writer that truncates a file before writing JSON can trigger two wakeups.
The first may report an incomplete file. Call `editor.poll()` inside each
frame, as `editor.show(ui)` does. The return value indicates a change to
the accepted theme. Check `editor.error()` for read errors even when
`poll()` returns false. If the draft is clean, the next valid update
clears the error.

The editor coordinates saves and reloads with its own background reader.
Polling a frame only collects a completed update. A successful save records
the exact bytes written, so restoring the previous file before the next
poll still counts as an external edit. Saves check the on-disk theme just
before replacement. Other processes can still change or lock the file.
On a failed replacement the draft remains available for another save.
