# Theme files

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
Test the chosen font sizes with the application's scale factors, layout and
fallback fonts.

## Live reload

For one read use `Theme::read_json(path)`. For a live file keep a
`ThemeWatcher` alongside the context. Only the watcher starts a worker.
It reads at startup and every 350 ms. A change in file contents or read error
wakes the view. Call `poll` at a frame boundary to publish the most recent
result. This example works with any host.

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
if source.poll() {
    ctx.theme = source.theme();
}
ctx.frame(Size::new(640.0, 480.0), |ui| {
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
