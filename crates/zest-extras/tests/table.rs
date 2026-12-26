use zest_core::semantics::{SemanticQuery as Query, SemanticTarget};
use zest_extras::*;
use zest_widgets::prelude::*;

struct Model {
    ctx: Context,
    table: Table<usize>,
    layout: ListLayout,
    reversed: bool,
    nested: Option<usize>,
}

impl Model {
    fn frame(&mut self) -> TableResponse<usize> {
        let mut output = None;
        let count = self.layout.len();
        let mut cells = 0;
        self.ctx
            .frame(FrameInput::new(600.0, 400.0), |ui| {
                output = Some(self.table.show(
                    ui,
                    "table",
                    290.0,
                    &mut self.layout,
                    |i| if self.reversed { count - i } else { i + 1 },
                    |ui, &key, column| {
                        cells += 1;
                        if column == 0 {
                            ui.add(Label::new(format!("Data {key}")).single_line().grow());
                        } else if ui
                            .add(Button::new("Pin").named(format!("Pin {key}")).height(26.0))
                            .clicked()
                        {
                            self.nested = Some(key);
                        }
                    },
                ));
            })
            .unwrap();
        let output = output.unwrap();
        assert_eq!(cells, output.range.rows.len() * 2);
        assert!(cells < 30);
        if let Some(sort) = output.sort_changed {
            self.reversed = sort.direction == SortDirection::Descending;
        }
        output
    }
    fn new() -> Self {
        let mut table = Table::new(
            "Samples",
            [
                Column::new("ID").sortable(),
                Column::new("Options").width(88.0),
            ],
        );
        assert!(!table.set_sort(Some(Sort {
            column: 1,
            direction: SortDirection::Ascending
        })));
        Self {
            ctx: Context::new(),
            table,
            layout: ListLayout::fixed(100_000, 36.0).unwrap(),
            reversed: false,
            nested: None,
        }
    }
    fn find(&self, label: &str) -> SemanticTarget {
        self.ctx
            .semantics()
            .find_target(Query::new().named(label))
            .unwrap()
    }
    fn click(&mut self, label: &str) -> TableResponse<usize> {
        let b = self
            .ctx
            .layout()
            .unwrap()
            .visible_bounds(self.find(label).id())
            .unwrap();
        let p = Point::new(
            b.origin.x + b.size.width / 2.0,
            b.origin.y + b.size.height / 2.0,
        );
        self.ctx.handle_event(Event::press(p));
        self.frame();
        self.ctx.handle_event(Event::Release(p));
        self.frame()
    }
    fn key(&mut self, k: Key) {
        self.ctx.handle_event(Event::key(k, true));
        self.frame();
        self.ctx.handle_event(Event::key(k, false));
        self.frame();
    }
}

#[test]
fn building_the_table_looks_up_each_mounted_source_key_once() {
    let mut app = Model::new();
    let lookups = std::cell::RefCell::new(Vec::new());
    let mut cells = Vec::new();
    app.layout.scroll_to(80_000);
    app.layout.pin(1);
    app.layout.pin(1);
    app.ctx
        .frame(FrameInput::new(600., 400.), |ui| {
            let response = app.table.show(
                ui,
                "table",
                260.,
                &mut app.layout,
                |i| {
                    lookups.borrow_mut().push(i);
                    i + 5
                },
                |_, &key, column| {
                    if column == 0 {
                        cells.push(key - 5);
                    }
                },
            );
            assert_eq!(cells.len(), response.range.rows.len() + 1);
        })
        .unwrap();
    assert_eq!(cells.first(), Some(&1));
    assert_eq!(cells, lookups.into_inner());
}

#[test]
fn only_mounted_cells_are_built_and_nested_controls_do_not_select_the_row() {
    let mut app = Model::new();
    app.frame();
    assert_eq!(app.click("Pin 2").activated, None);
    assert_eq!(app.nested, Some(2));
    assert!(app.table.selected().is_none());
    assert_eq!(app.click("Data 3").activated, Some(3));
    app.frame();
    let row = app.find("Samples 3");
    assert_eq!(app.ctx.scene().focused(), Some(row.id()));
    assert_eq!(
        app.ctx.semantics().node(row.id()).unwrap().value,
        Some(SemanticValue::Selected(true))
    );
    app.key(Key::End);
    assert_eq!(app.table.selected(), Some(&100_000));
    assert_eq!(
        app.ctx.scene().focused(),
        Some(app.find("Samples 100000").id())
    );
    assert!(!row.is_live(app.ctx.scene()));
    app.key(Key::Up);
    assert_eq!(app.table.selected(), Some(&99_999));
    app.key(Key::PageUp);
    assert_eq!(app.table.selected(), Some(&99_992));
    app.key(Key::Home);
    assert_eq!(app.table.selected(), Some(&1));
    assert_eq!(app.ctx.scene().focused(), Some(app.find("Samples 1").id()));
}

#[test]
fn sort_direction_and_keyed_selection_survive_reordered_data() {
    let mut app = Model::new();
    app.frame();
    app.click("Data 2");
    assert_eq!(
        app.click("Sort by ID").sort_changed.unwrap().direction,
        SortDirection::Ascending
    );
    assert_eq!(
        app.click("Sort by ID").sort_changed.unwrap().direction,
        SortDirection::Descending
    );
    app.frame();
    app.find("Samples 100000");
    assert_eq!(app.table.selected(), Some(&2));
    app.layout.scroll_to(99998);
    app.frame();
    let selected = app.find("Samples 2");
    assert_eq!(
        app.ctx.semantics().node(selected.id()).unwrap().value,
        Some(SemanticValue::Selected(true))
    );
    assert!(
        app.ctx
            .layout()
            .unwrap()
            .boxes()
            .iter()
            .all(|b| b.scroll.max_offset.x == 0.0)
    );
}
