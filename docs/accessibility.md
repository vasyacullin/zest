# Accessibility in Zest with AccessKit, TalkBack and VoiceOver

[Zest](../README.md) · [Documentation](index.md) · **English** · [Русский](ru/accessibility.md) · [简体中文](zh-CN/accessibility.md) · [Español](es/accessibility.md) · [日本語](ja/accessibility.md) · [Português (Brasil)](pt-BR/accessibility.md)

## Mobile accessibility

The [Android activity](android.md) projects Zest's active semantic scope
onto native controls for TalkBack. Text input uses an Android editor with
IME composition and selection handles. The [experimental iOS host](ios.md)
uses UIKit for editing and VoiceOver. Both bridges use UTF-16 selection
offsets and retain widget identities across updates. Give each field a
stable key and a descriptive accessible name.

## Desktop accessibility

Enable `accessibility` on `zest` to include the desktop runner and
[AccessKit](https://github.com/AccessKit/accesskit). The runner sets up an
[adapter](https://docs.rs/accesskit_winit/latest/accesskit_winit/struct.Adapter.html)
for every window. When a platform client requests a tree, Zest publishes the
active semantic scope, focus, names, values, actions and physical client
bounds. Subsequent updates send changed nodes. An inactive window adapter
does no tree projection.

Give controls descriptive names, including icon-only buttons and editable
fields. For a compound widget, declare a focusable role with `Ui::region`
and provide `SemanticProperties`. The accessible identity follows a stable
widget key. After a widget is removed, a delayed request for that instance
cannot activate a replacement. While a modal is open only its subtree is
exposed.

```rust
use zest::prelude::*;

fn editor(ui: &mut Ui<'_>, name: &mut TextBuffer) -> bool {
    ui.heading("Project details");
    ui.add(TextEdit::new(name).named("Project name").byte_limit(256));
    ui.add_enabled(
        !name.text().trim().is_empty(),
        Button::new("Save").description("Save the current project").primary(),
    ).clicked()
}
```

The adapter supports focus and activation, slider values and stepping,
whole-field text replacement, expandable controls, context menus and scrolling.
An owner registered with `Ui::context_menu` supports `ShowContextMenu`.
Open action menus expose menu items with labels, hints and enabled state. Text
replacements follow the widget's line-ending, IME, byte-limit and undo
rules. Only mounted elements, including overscan, appear in a virtual list.

### Text ranges

Each visible `TextEdit` publishes its committed text, caret and directional
selection. Its `TextRun` children describe the line breaks, writing direction,
word starts and physical coordinates calculated from the displayed paragraph.
An extended grapheme such as `👩🏽‍💻` is one selectable character. Empty fields
and trailing blank lines have an addressable caret. A placeholder stays
separate from the editable value.

`SetTextSelection` moves the caret or selects across runs. Both endpoints
must belong to the same live field. A request becomes stale if the text
changes before the selection is applied. While an IME owns the field,
only its committed value is exposed. Range support resumes after commit
or cancellation. A grapheme longer than 255 UTF-8 bytes exceeds AccessKit's
character length representation, so that field falls back to whole-value
access until its text can be represented.

The bridge reuses text runs on selection-only updates. It measures graphemes
only for an active accessibility client. Applications can also inspect
`Context::editor_snapshot` and use `Context::select_text` with directional
`zest::text::Selection` byte offsets in a custom host.

### A custom host

`zest::desktop::accessibility` re-exports the matching `accesskit` types.
Keep a single `Bridge` per window, run it on the UI thread and pass the scale
of the completed frame. Deliver updates to the consumer in order. On a new
initial-tree request or deactivation call `reset`. A successful `request`
means the host should build the next frame and publish the update.

> **Copying Rust examples.** Lines starting with `# ` (a hash and a space) support rustdoc tests. For use in an existing function, copy the visible logic and keep your own error handling. Leave Rust attributes such as `#[derive(...)]` intact.

```rust
use zest::{desktop::accessibility::{Bridge, accesskit}, prelude::*};

let mut ctx = Context::new();
let frame = ctx.frame(FrameInput::new(320., 240.), |ui| {
    ui.button("Apply");
})?;
let mut bridge = Bridge::default();
let first = bridge.update(&ctx, frame.scale, "Preferences");
assert!(first.tree.is_some());
assert!(first.nodes.iter().any(|(_, n)| n.role() == accesskit::Role::Button));
# Ok::<(), UiError>(())
```

### Verification

The platform tests feed incremental updates into the real AccessKit consumer.
All three desktop demos enable the bridge. On a Windows desktop, the
following smoke test starts a journal, searches for a record, navigates by
selection, checks disabled state and fills in a new entry. It reads text
ranges, checks their bounds, selects part of each field through Windows
UI Automation, saves the entry in memory and closes the test window.

```powershell
cargo test -p zest-platform --features accessibility --locked
cargo build -p zest-adaptive --locked
.\demos\adaptive\windows-uia.ps1
```

If using a separate Cargo target directory, pass the executable path with
`-Executable`. Automated checks do not cover the complete experience with a
screen reader. Verify reading order, names and keyboard access on the target OS.
