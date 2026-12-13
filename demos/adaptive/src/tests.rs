use crate::app::{Journal, context};
use SemanticRole::*;
use zest::{
    prelude::*,
    widgets::testing::{Harness, Query, TestError},
};

type Result = std::result::Result<(), TestError>;
fn test_app(w: f64, h: f64) -> Harness<Journal> {
    Harness::new(
        context(),
        FrameInput::new(w, h),
        Journal::new().unwrap(),
        Journal::ui,
    )
    .unwrap()
}
fn named(s: &str) -> Query<'_> {
    Query::new().named(s)
}
fn button(s: &str) -> Query<'_> {
    named(s).role(SemanticRole::Button)
}
fn entry(s: &str) -> Query<'_> {
    named(s).role(Row)
}
fn input(s: &str) -> Query<'_> {
    named(s).role(TextField)
}

#[test]
fn narrow_to_wide_without_resetting_the_selection() -> Result {
    let mut app = test_app(390., 760.);
    let row = app.find(entry("Тропа в ельнике"))?.target().clone();
    app.find(entry("Тропа в ельнике"))?.tap()?;
    assert!(app.state.detail);
    assert!(!row.is_live(app.context().scene()));
    app.resize(Size::new(970., 650.), ScaleFactor::new(1.25).unwrap())?;
    app.find_visible(named("Тропа в ельнике").role(Heading))?;
    app.find_visible(entry("Тропа в ельнике").value(&SemanticValue::Selected(true)))?;
    app.resize(Size::new(360., 760.), ScaleFactor::default())?;
    app.key(Key::Escape)?;
    assert!(!app.state.detail);
    let new_row = app.find_visible(entry("Тропа в ельнике"))?.target().clone();
    assert_eq!(app.context().scene().focused(), Some(new_row.id()));
    assert_ne!(row, new_row);
    Ok(())
}

#[test]
fn swipe_then_open_and_back_restores_virtual_list_anchor() -> Result {
    let mut app = test_app(390., 786.);
    let id = Query::new().test_id("entry-3");
    let start = app.find_visible(id)?.bounds().unwrap().origin;
    let touch = |phase, dy| Event::Touch {
        id: 3,
        phase,
        position: Point::new(start.x + 110., start.y + 22. - dy),
    };
    app.send([
        touch(TouchPhase::Start, 0.),
        touch(TouchPhase::Move, 71.),
        touch(TouchPhase::Move, 135.),
        touch(TouchPhase::End, 211.),
    ])?;
    assert!(!app.state.detail);
    let target = Query::new().test_id("entry-5");
    let original = app.find_visible(target)?.bounds().unwrap();
    assert!((original.origin.y - start.y + 55.).abs() < 1e-4);
    app.find(target)?.tap()?;
    app.find(button("Назад"))?.tap()?;
    assert_eq!(original, app.find_visible(target)?.bounds().unwrap());
    Ok(())
}

#[test]
fn form_validates_title_preserves_edits_and_commits_from_the_keyboard() -> Result {
    let mut app = test_app(390., 844.);
    app.find(button("Новая запись"))?.tap()?;
    let field = app.find(input("Название"))?.target().clone();
    assert_eq!(app.context().scene().focused(), Some(field.id()));
    app.find(input("Название"))?.type_text("   ")?;
    app.find(button("Сохранить").enabled(false))?;
    app.send([Event::Shortcut(Shortcut::command('S'))])?;
    app.find(input("Название"))?.type_text("После дождя")?;
    app.find(input("Место"))?.type_text("Выборг")?;
    app.find(named("Обложка").role(SemanticRole::ComboBox))?
        .tap()?;
    app.find_visible(named("Хвойный лес").role(Selectable))?
        .tap()?;
    app.find(input("Заметка"))?
        .type_text("Мокрые крыши.\nТуман.")?;
    app.find(named("В избранном").role(Switch))?.activate()?;
    app.resize(Size::new(1000., 680.), ScaleFactor::new(1.5).unwrap())?;
    assert!(field.is_live(app.context().scene()));
    app.find(input("Поиск").enabled(false))?;
    assert!(app.find(button("Новая запись"))?.click().is_err());
    app.find(named("Обложка").value(&SemanticValue::Choice {
        selected: Some("Хвойный лес".into()),
        expanded: false,
    }))?;
    app.send([Event::Shortcut(Shortcut::command('S'))])?;
    app.find_visible(named("После дождя").role(Heading))?;
    app.find_visible(entry("После дождя"))?;
    app.find(button("Копировать"))?.click()?;
    assert_eq!(
        app.clipboard(),
        Some("После дождя\nВыборг\nСегодня\nМокрые крыши.\nТуман.")
    );
    app.find(named("Избранное"))?.click()?;
    app.find(entry("После дождя"))?;
    Ok(())
}

#[test]
fn cancelling_a_changed_draft_needs_an_explicit_discard() -> Result {
    let mut app = test_app(360., 672.);
    app.find(entry("Свет над Ладогой"))?.tap()?;
    app.find(button("Изменить"))?.tap()?;
    app.key(Key::SelectAll)?;
    app.find(input("Название"))?.type_text("Новое")?;
    app.key(Key::Escape)?;
    assert!(app.context().scene().modal_root().is_some());
    assert!(app.find(button("Сохранить"))?.activate().is_err());
    app.find(button("Продолжить правку"))?.tap()?;
    app.find(input("Название").value(&SemanticValue::Text("Новое".into())))?;
    app.find(button("Отмена"))?.tap()?;
    app.find(button("Не сохранять"))?.tap()?;
    app.find(named("Свет над Ладогой").role(Heading))?;
    Ok(())
}

#[test]
fn an_oversized_paste_is_explained_and_the_filter_stays_editable() -> Result {
    let mut app = test_app(320., 480.);
    app.find(input("Поиск"))?.tap()?;
    app.send([Event::Text("пару".into())])?;
    app.send([Event::Text("запись".repeat(100))])?;
    app.find_visible(named("Слишком длинный запрос"))?;
    app.find_visible(entry("Свет над Ладогой"))?;
    app.send([Event::Text("с".into())])?;
    assert!(app.find(named("Слишком длинный запрос")).is_err());
    app.find_visible(entry("Свет над Ладогой"))?;
    Ok(())
}

#[test]
fn filters_search_notes_and_empty_results_can_be_reset() -> Result {
    let mut app = test_app(320., 540.);
    app.send([Event::Shortcut(Shortcut::command('F'))])?;
    app.send([Event::Text("ПАРУС".into())])?;
    app.find_visible(entry("Свет над Ладогой"))?;
    app.find(input("Поиск"))?.type_text("ы")?;
    app.find_visible(named("Записей не найдено"))?;
    app.find(button("Сбросить фильтры"))?.tap()?;
    app.find(named("Избранное"))?.tap()?;
    assert!(app.find(entry("Тропа в ельнике")).is_err());
    app.find(entry("Свет над Ладогой"))?.tap()?;
    app.find(button("В избранном"))?.tap()?;
    app.find(button("Назад"))?.tap()?;
    assert!(app.find(entry("Свет над Ладогой")).is_err());
    app.find(named("Все записи"))?.tap()?;
    app.find(entry("Свет над Ладогой"))?;
    Ok(())
}

#[test]
fn touch_targets_fit_their_pane_and_use_at_least_48_logical_pixels() -> Result {
    let mut app = test_app(320., 640.);
    for (w, h) in [
        (320., 320.),
        (320., 568.),
        (340., 720.),
        (390., 844.),
        (540., 600.),
        (768., 1024.),
        (779., 620.),
        (780., 360.),
        (844., 390.),
        (960., 680.),
        (1100., 780.),
    ] {
        for stage in 0..3 {
            app.state.detail = stage == 1;
            if stage == 2 {
                app.state.edit_selected();
            }
            app.resize(Size::new(w, h), ScaleFactor::new(1.25).unwrap())?;
            for node in app.frame().layout.boxes() {
                let b = node.bounds;
                assert!(
                    node.scroll.max_offset.x < 0.001,
                    "{w}×{h} stage {stage} overflow {node:?}"
                );
                if node.id.role().focusable() {
                    assert!(
                        b.size.height >= 48.
                            && b.size.width >= 48.
                            && b.origin.x >= -0.001
                            && b.origin.x + b.size.width <= w + 0.001,
                        "{w}×{h} stage {stage} bad touch bounds {node:?}"
                    );
                }
            }
            if stage == 2 {
                app.find_visible(button("Отмена"))?.tap()?;
            }
        }
    }
    Ok(())
}

#[test]
fn detail_and_draft_follow_the_live_palette_after_rotation() {
    let mut ctx = context();
    let original = ctx.theme;
    let mut journal = Journal::new().unwrap();
    journal.detail = true;
    for editing in [false, true] {
        if editing {
            journal.edit_selected();
        }
        for (width, height, theme) in [
            (390., 800., original),
            (850., 390., Theme::dark()),
            (390., 800., Theme::dark()),
            (850., 390., Theme::light()),
        ] {
            ctx.theme = theme;
            let frame = ctx
                .frame(FrameInput::new(width, height), |ui| journal.ui(ui))
                .unwrap();
            let paper = frame.display_list.quads().iter().find(|q| {
                let b = q.bounds;
                b.size.height == height
                    && b.origin.x + b.size.width == width
                    && b.origin.x == if width > 780. { 331. } else { 0. }
                    && q.color == theme.colors.surface.linear()
            });
            assert!(
                paper.is_some(),
                "wrong page surface at {width} × {height}, editing={editing}"
            );
            if !editing && width < 780. {
                let note = &crate::journal::samples()[0].note;
                let tree = ctx.semantics();
                let id = &tree.nodes().iter().find(|n| n.name == *note).unwrap().id;
                let body = frame.layout.visible_bounds(id).unwrap();
                assert!(
                    frame.display_list.images().iter().any(|image| {
                        image.bounds.intersection(&body).is_some()
                            && image.tint == theme.colors.text.linear()
                    }),
                    "the paragraph must use the active theme's text color"
                );
            }
        }
    }
}

#[test]
fn landscape_keyboard_keeps_both_columns_reachable_with_large_text() -> Result {
    let mut ctx = context();
    ctx.theme.body.size = 19.2;
    let mut app = Harness::new(
        ctx,
        FrameInput::new(808., 118.),
        Journal::new().unwrap(),
        Journal::ui,
    )?;
    app.find(input("Поиск"))?.type_text("query")?;
    app.find_visible(named("Избранное"))?;
    for target in ["Новая запись", "Копировать", "Изменить"] {
        app.find(button(target))?.focus()?;
        let visible = app.find_visible(button(target))?.bounds().unwrap();
        assert!(visible.size.height >= 48., "clipped action {target}");
    }
    app.find(input("Поиск"))?.focus()?;
    app.find_visible(input("Поиск").value(&SemanticValue::Text("query".into())))?;
    Ok(())
}
