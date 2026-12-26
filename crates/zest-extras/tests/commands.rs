use zest_core::semantics::{SemanticQuery as Query, SemanticRole as Role};
use zest_extras::{Command, CommandError, CommandPalette, CommandRegistry};
use zest_widgets::prelude::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Reset,
    Save,
    Focus,
    Help,
}

const KEY: Shortcut = Shortcut::command('s');

#[test]
fn reject_overlapping_bindings_before_dispatch() {
    use Action::*;
    let mut registry = CommandRegistry::new([
        Command::new(Reset, "Reset")
            .when_focused(Role::Slider)
            .shortcut(KEY),
        Command::new(Save, "Save")
            .when_focused(Role::TextField)
            .shortcut(KEY),
    ])
    .unwrap();
    assert_eq!(
        registry.register(Command::new(Reset, "Reset again")),
        Err(CommandError::DuplicateAction)
    );
    assert_eq!(
        registry.register(Command::new(Focus, "Focus").shortcut(KEY)),
        Err(CommandError::DuplicateShortcut(KEY))
    );
    assert_eq!(
        registry.register(Command::new(Help, "  ")),
        Err(CommandError::EmptyLabel)
    );
    let bad = Shortcut::function(18);
    assert_eq!(
        registry.register(Command::new(Help, "Help").shortcut(bad)),
        Err(CommandError::UnsupportedShortcut(bad))
    );
    assert_eq!(registry.commands().len(), 2);
    assert_eq!(registry.get(&Save).unwrap().binding(), Some(KEY));
}

#[test]
fn invalid_control_height_keeps_the_palette_open_without_dispatching() -> Result<(), UiError> {
    let registry = CommandRegistry::new([Command::new(Action::Save, "Save")]).unwrap();
    let mut palette = CommandPalette::default();
    let mut ctx = Context::new();
    let input = FrameInput::new(550., 540.);
    for height in [f32::NAN, -1., f32::INFINITY, f32::NEG_INFINITY] {
        ctx.theme.control_height = height;
        let result = ctx.frame(input, |ui| {
            palette.open(ui);
            assert_eq!(palette.show(ui, &registry), None);
        });
        assert!(matches!(
            result,
            Err(UiError::InvalidWidget(_, "command row height"))
        ));
        assert!(palette.is_open());
        assert!(ctx.scene().modal_root().is_none());
    }
    ctx.theme = Theme::default();
    ctx.frame(input, |ui| {
        assert_eq!(palette.show(ui, &registry), None);
    })?;
    let save = ctx
        .semantics()
        .find_target(Query::new().named("Save"))
        .unwrap();
    assert!(ctx.activate(&save));
    ctx.frame(input, |ui| {
        assert_eq!(palette.show(ui, &registry), Some(&Action::Save));
    })?;
    assert!(!palette.is_open());
    Ok(())
}

#[test]
fn palette_uses_the_original_focus_and_rechecks_availability() {
    use Action::*;
    let mut registry = CommandRegistry::new([
        Command::new(Reset, "Reset")
            .when_focused(Role::Slider)
            .shortcut(KEY),
        Command::new(Save, "Сохранить")
            .keywords("document export")
            .when_focused(Role::TextField)
            .shortcut(KEY),
        Command::new(Help, "Help").shortcut(Shortcut::function(1)),
    ])
    .unwrap();
    let mut palette = CommandPalette::default();
    let mut text = TextBuffer::default();
    let mut ctx = Context::new();
    let mut action = None;
    let mut mounted = true;
    let mut frame = |ctx: &mut Context, registry: &CommandRegistry<Action>, mounted: bool| {
        ctx.frame(FrameInput::new(550.0, 540.0), |ui| {
            if mounted {
                ui.text_edit(&mut text, "Document");
            }
            if ui.take_shortcut(Shortcut::command('k')) {
                palette.open(ui);
            }
            action = registry
                .take_shortcut(ui)
                .or_else(|| palette.show(ui, registry))
                .copied();
        })
        .unwrap();
        action
    };
    frame(&mut ctx, &registry, mounted);
    let doc = ctx
        .semantics()
        .find_target(Query::new().named("Document"))
        .unwrap();
    assert!(ctx.focus(&doc));
    ctx.handle_event(Event::Shortcut(KEY));
    assert_eq!(frame(&mut ctx, &registry, mounted), Some(Save));
    ctx.handle_event(Event::Shortcut(Shortcut::command('k')));
    assert_eq!(frame(&mut ctx, &registry, mounted), None);
    let search = ctx
        .semantics()
        .find_target(Query::new().named("Find a command"))
        .unwrap();
    assert!(ctx.type_text(&search, "EXPORT сохр"));
    frame(&mut ctx, &registry, mounted);
    let save = ctx
        .semantics()
        .find_target(Query::new().named("Сохранить"))
        .unwrap();
    assert!(ctx.activate(&save));
    assert!(registry.set_enabled(&Save, false));
    assert_eq!(frame(&mut ctx, &registry, mounted), None);
    assert!(
        ctx.semantics()
            .find(Query::new().named("No matching commands"))
            .is_ok()
    );
    assert!(registry.set_enabled(&Save, true));
    frame(&mut ctx, &registry, mounted);
    assert!(
        ctx.semantics()
            .find(Query::new().named("Сохранить"))
            .is_ok()
    );
    mounted = false;
    frame(&mut ctx, &registry, mounted);
    mounted = true;
    frame(&mut ctx, &registry, mounted);
    assert!(
        ctx.semantics()
            .find(Query::new().named("Сохранить"))
            .is_err()
    );
    ctx.handle_event(Event::key(Key::Escape, true));
    frame(&mut ctx, &registry, mounted);
    frame(&mut ctx, &registry, mounted);
    assert!(ctx.scene().modal_root().is_none());
    assert!(!doc.is_live(ctx.scene()));
}
