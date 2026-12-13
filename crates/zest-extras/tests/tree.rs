use zest_core::semantics::{SemanticQuery as Query, SemanticTarget};
use zest_extras::{Tree, TreeError, TreeItem};
use zest_widgets::prelude::*;

struct Explorer {
    ctx: Context,
    tree: Tree<usize>,
}

impl Explorer {
    fn new() -> Self {
        let items = [
            TreeItem::new(0, 0, "Project"),
            TreeItem::new(1, 1, "Samples"),
        ]
        .into_iter()
        .chain((2..=100_001).map(|id| TreeItem::new(id, 2, format!("Sample {id}"))))
        .chain([TreeItem::new(100_002, 0, "Archive")]);
        Self {
            ctx: Context::new(),
            tree: Tree::new("Files", items).unwrap(),
        }
    }
    fn frame(&mut self) {
        self.ctx
            .frame(FrameInput::new(360., 480.), |ui| {
                let result = self.tree.show(ui, "files", 292.0);
                assert!(result.range.rows.len() < 16);
            })
            .unwrap();
        assert!(self.ctx.scene().stats().nodes < 70);
    }
    fn node(&self, name: &str) -> SemanticTarget {
        self.ctx
            .semantics()
            .find_target(Query::new().named(name))
            .unwrap()
    }
    fn key(&mut self, key: Key) {
        self.ctx.handle_event(Event::key(key, true));
        self.frame();
        self.ctx.handle_event(Event::key(key, false));
        self.frame();
    }
}

#[test]
fn reveal_expands_ancestors_and_keyboard_can_leave_a_virtual_subtree() {
    let mut app = Explorer::new();
    assert_eq!(app.tree.visible_count(), 2);
    app.frame();
    assert!(app.tree.reveal(&99_500, true));
    app.frame();
    assert_eq!(app.tree.visible_count(), 100_003);
    assert_eq!(
        app.ctx.scene().focused(),
        Some(app.node("Sample 99500").id())
    );
    app.key(Key::Left);
    assert_eq!(app.ctx.scene().focused(), Some(app.node("Samples").id()));
    assert_eq!(app.tree.selected(), Some(&1));
    app.key(Key::Left);
    assert_eq!(app.tree.expanded(&1), Some(false));
    assert_eq!(app.tree.visible_count(), 3);
    app.key(Key::Right);
    app.key(Key::Right);
    assert_eq!(app.tree.selected(), Some(&2));
    app.key(Key::End);
    assert_eq!(app.ctx.scene().focused(), Some(app.node("Archive").id()));
    app.key(Key::Home);
    assert!(app.ctx.activate(&app.node("Collapse Project")));
    app.frame();
    assert_eq!(app.tree.visible_count(), 2);
    app.frame();
    let project = app.node("Project");
    assert_eq!(app.ctx.scene().focused(), Some(project.id()));
    assert_eq!(
        app.ctx.semantics().node(project.id()).unwrap().value,
        Some(SemanticValue::TreeItem {
            level: 1,
            expanded: Some(false),
            selected: true
        })
    );
    assert!(!app.tree.reveal(&100_003, false));
}

#[test]
fn invalid_updates_leave_the_model_intact_and_reorder_keeps_selection() {
    let mut tree = Tree::new("Tiny", [TreeItem::new(0, 0, "A"), TreeItem::new(1, 1, "B")]).unwrap();
    assert!(tree.reveal(&1, false));
    assert_eq!(
        tree.replace([TreeItem::new(2, 1, "C")]),
        Err(TreeError::MissingParent(0))
    );
    assert_eq!(
        tree.replace([TreeItem::new(2, 0, "C"), TreeItem::new(2, 0, "D")]),
        Err(TreeError::DuplicateKey(1))
    );
    assert_eq!(tree.expanded(&0), Some(true));
    tree.replace([
        TreeItem::new(3, 0, "Earlier"),
        TreeItem::new(0, 0, "Renamed"),
        TreeItem::new(1, 1, "B"),
    ])
    .unwrap();
    assert_eq!(tree.visible_count(), 3);
    assert_eq!(tree.selected(), Some(&1));
    assert!(tree.set_expanded(&0, false));
    assert_eq!(tree.selected(), Some(&0));
    assert_eq!(tree.visible_count(), 2);
    tree.replace([]).unwrap();
    assert_eq!(tree.selected(), None);
    assert_eq!(tree.visible_count(), 0);
}
