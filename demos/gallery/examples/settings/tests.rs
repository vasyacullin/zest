use super::*;
use zest::widgets::testing::{Harness, Query};

fn app() -> Harness<Settings> {
    Harness::new(
        context(),
        FrameInput::new(840., 580.),
        Settings::default(),
        Settings::ui,
    )
    .unwrap()
}

fn choice(name: &str) -> Query<'_> {
    Query::new().role(SemanticRole::Selectable).named(name)
}

#[test]
fn appearance_controls_update_the_live_preview_and_reset() {
    let mut app = app();
    app.find(choice("Тёмная")).unwrap().click().unwrap();
    assert_eq!(app.state.prefs.appearance, 1);
    app.find(choice("Зелёный")).unwrap().tap().unwrap();
    assert_eq!(app.state.prefs.accent, 7);
    app.find(choice("Крупный")).unwrap().click().unwrap();
    assert_eq!(app.state.prefs.size, 2);
    app.find(
        Query::new()
            .named("Размер текста")
            .role(SemanticRole::Slider),
    )
    .unwrap()
    .set_value(15.)
    .unwrap();
    assert_eq!(app.state.prefs.font, 15.);
    app.find(Query::new().named("Предпросмотр"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.context().scene().modal_root().is_some());
    app.find(Query::new().named("Заметка"))
        .unwrap()
        .replace_text("Проверка")
        .unwrap();
    app.send([Event::Shortcut(Shortcut::command('4'))]).unwrap();
    assert_eq!(app.state.page, 0, "Dialog must block sidebar shortcuts");
    app.find(Query::new().named("Готово"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.state.dialog.is_none());
    app.find(Query::new().named("Сбросить…"))
        .unwrap()
        .click()
        .unwrap();
    app.key(Key::Escape).unwrap();
    assert_eq!(app.state.prefs.font, 15.);
    app.find(Query::new().named("Сбросить…"))
        .unwrap()
        .click()
        .unwrap();
    app.find(Query::new().named("Сбросить"))
        .unwrap()
        .click()
        .unwrap();
    assert!(app.state.prefs == Preferences::default());
    assert_eq!(app.state.note.text(), "Проверка");
}

#[test]
fn search_and_navigation_keep_the_same_preferences() {
    let mut app = app();
    app.send([Event::Shortcut(Shortcut::command('f'))]).unwrap();
    let field = Query::new().named("Поиск настроек");
    let id = app.find(field).unwrap().target().id().clone();
    assert_eq!(app.context().scene().focused(), Some(&id));
    app.find(field).unwrap().replace_text("шрифт").unwrap();
    assert!(app.find(choice("Боковая панель")).is_err());
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.page, 2);
    assert!(app.state.search.text().is_empty());
    app.key(Key::Down).unwrap();
    assert_eq!(app.state.page, 3);
    app.key(Key::Up).unwrap();
    assert_eq!(app.state.page, 2);
    app.find(choice("Боковая панель")).unwrap().click().unwrap();
    app.find(Query::new().named("Значки разделов"))
        .unwrap()
        .tap()
        .unwrap();
    assert!(!app.state.prefs.icons);
    app.send([Event::Shortcut(Shortcut::command('1'))]).unwrap();
    assert_eq!(app.state.page, 0);
    app.find(
        Query::new()
            .named("Значки в боковой панели")
            .value(&SemanticValue::Checked(false)),
    )
    .unwrap();
}

#[test]
fn sidebar_choices_accessibility_and_clipboard_work_across_pages() {
    let mut app = app();
    app.find(choice("Боковая панель")).unwrap().click().unwrap();
    app.find(Query::new().named("Интервал"))
        .unwrap()
        .click()
        .unwrap();
    app.key(Key::End).unwrap();
    app.key(Key::Enter).unwrap();
    assert_eq!(app.state.prefs.spacing, 2);
    app.find(choice("Универсальный доступ"))
        .unwrap()
        .click()
        .unwrap();
    app.find(Query::new().named("16 пт"))
        .unwrap()
        .click()
        .unwrap();
    app.find(Query::new().named("Уменьшить движение"))
        .unwrap()
        .click()
        .unwrap();
    app.find(Query::new().named("Повысить контраст"))
        .unwrap()
        .click()
        .unwrap();
    let theme = app.state.prefs.theme(app.context().theme);
    assert_eq!(theme.body.size, 16.);
    assert_eq!(theme.transition, Duration::ZERO);
    assert_eq!(theme.colors.muted, theme.colors.text);
    app.find(choice("О Zest")).unwrap().click().unwrap();
    app.find(Query::new().named("Скопировать версию"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(
        app.clipboard(),
        Some(concat!("Zest ", env!("CARGO_PKG_VERSION")))
    );
}

#[test]
fn empty_search_results_can_be_cleared_by_mouse_or_keyboard() {
    let mut app = app();
    let field = Query::new().named("Поиск настроек");
    let id = app.find(field).unwrap().target().id().clone();
    app.find(field)
        .unwrap()
        .replace_text("несуществующее")
        .unwrap();
    app.find(Query::new().named("Ничего не найдено")).unwrap();
    app.find(Query::new().named("Очистить поиск"))
        .unwrap()
        .click()
        .unwrap();
    assert_eq!(app.context().scene().focused(), Some(&id));
    assert!(app.state.search.text().is_empty());
    app.find(field).unwrap().replace_text("тЕмНаЯ").unwrap();
    app.find(choice("Оформление")).unwrap();
    app.key(Key::Escape).unwrap();
    assert!(app.state.search.text().is_empty());
    assert_eq!(app.state.page, 0);
}

#[test]
fn pages_fit_without_horizontal_scroll_and_idle_frames_reuse_layout() {
    let mut app = app();
    for (width, height, font) in [(840., 580., 13.), (720., 440., 16.), (1100., 720., 11.)] {
        app.state.prefs.font = font;
        for (i, (page, _)) in PAGES.iter().enumerate() {
            app.state.page = i;
            app.step(FrameInput::new(width, height), []).unwrap();
            for b in app.frame().layout.boxes() {
                assert!(
                    b.scroll.max_offset.x < 0.1,
                    "{page}: {:?} {:?}",
                    b.id,
                    b.scroll
                );
            }
            app.step(app.input(), []).unwrap();
            assert!(!app.frame().stats.layout.performed);
            assert_eq!(app.frame().stats.rasterized, 0);
        }
    }
}
