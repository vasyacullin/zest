# Inspecting a Zest window and replaying input

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/devtools.md) · [简体中文](zh-CN/devtools.md) · [Español](es/devtools.md) · [日本語](ja/devtools.md) · [Português (Brasil)](pt-BR/devtools.md)

Press **F12** in an application that uses the native host. A custom host
can forward `Event::Shortcut(Shortcut::function(12))` or set
`ctx.inspector_mut().open = true`. Use the same context across frames.

- Enable **Pick widget** and hover over a control to outline its bounds.
  The panel moves out of the way. Click to inspect the control's ECS
  identifier, style, bounds and focus, or press Escape to cancel.
  The picker consumes the click and reopens on the opposite side. The
  outline follows the current transform and clipping. You can also select
  entries in the scene tree.
- Enable **Show repaint regions** to see added and removed widgets, layout
  shifts, scrolling, style changes and paint invalidations. While enabled,
  the inspector keeps the previous display list and compares each widget's
  draw commands, including animations and scrollbars. A texture updated in
  place can change its pixels without changing the commands that draw it.
  The highlighted regions describe UI changes. GPU presentation is separate.
- Enable **Texture atlas** to see live text slots on each atlas page.
  The host reconstructs these previews from retained bitmaps for the previous
  frame, without a GPU readback. An embedding host can provide
  `FrameRenderer::atlas_pages(frame)` via `ctx.inspector_mut().pages`.

## Recording a scenario

For an interactive check, choose **Record until F12**, perform the actions
and press **F12** again. **Replay** sends them to the current window with
their original delays. It can repeat commands and edits. Restore the starting
view first, or use a test model. F12 cancels replay. Changing the viewport
or losing window focus stops it. **Discard** releases the saved trace.

`Context::start_recording` starts an in-memory trace. Each completed frame
stores the input snapshot and preceding events in order. Limit recording to
the scenario you need. The trace may contain typed text and dropped paths.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```rust
use zest::prelude::*;

fn view(ui: &mut Ui<'_>) {
    ui.button("Continue");
}

let mut ctx = Context::new();
ctx.start_recording();
ctx.frame(FrameInput::new(640., 480.), view)?;
ctx.handle_event(Event::Shortcut(Shortcut::function(12)));
ctx.frame(FrameInput::new(640., 480.), view)?;
let recording = ctx.stop_recording().unwrap();

let mut replay = Context::new();
recording.replay(&mut replay, view)?;
assert!(replay.inspector().open);
# Ok::<(), UiError>(())
```

Recreate the starting application state, fonts and resources. Recording
does not capture file contents or external services. Replay runs your view
again, so use a test model for side effects. `replay_harness` drives a
`zest::widgets::testing::Harness`. The [diagnostic tests](../crates/zest-widgets/tests/diagnostics.rs)
exercise recording, picking and damage.

## Reading the graphs

The inspector retains up to 120 samples. The native desktop host reports
frame build time, CPU usage of the current process normalized by available
parallelism and resident memory in MiB. GPU percentage estimates the
fraction of wall time covered by observed Zest GPU timings. Other
applications and unrelated GPU work are outside that measurement.
Some adapters have no timestamp queries. Missing counters stay unavailable.
Custom hosts can set the fields of `ctx.inspector_mut().performance`.

For independent GPU profiling, enable `FrameRenderer::profile_gpu(true)`.
It returns whether the device can collect timestamps. Read
`renderer.renderer().gpu_timings()` after device polling. Results arrive
asynchronously. Check the serial before counting a sample. `upload_ms`
covers the instance buffer copy when measured. `draw_ms` covers the UI draw
interval. See [performance checks](performance.md).

## WESL materials

Enable the facade's `shaders` feature. Supply a WESL function named
`material` taking normalized UV coordinates and four uniform parameters.
Create the material once on the renderer that will display the image.

```rust
# #[cfg(feature = "shaders")] {
use zest::{gpu::{FrameRenderer, Material}, prelude::*};

fn create(gpu: &mut FrameRenderer) -> Result<Material, zest::gpu::RenderError> {
    Material::new(gpu, r#"
        fn material(uv: vec2<f32>, params: vec4<f32>) -> vec4<f32> {
            return vec4(params.x, uv.y, uv.x, 1.0);
        }
    "#, 256, 128)
}
# }
```

`material.render(&gpu, [0.25, 0., 0., 0.])?` returns an image widget
backed by a texture on that device. Submit it with `ui.add(image)`.
Rendering again updates the same texture. Use separate materials for
independent images. When the component is retired, call
`material.remove(&mut gpu)?`. Recreate it after a device change.
See the [GPU image test](../crates/zest-gpu/tests/material.rs).
