use zest_extras::{Dock, Edge};
#[test]
fn nested_splits_selection_and_handles_survive_reload() {
    let mut dock = Dock::new(["a", "b"]).unwrap();
    let a = dock.first_pane();
    let right = dock.split(a, Edge::Right, 0.3, ["c", "d"]).unwrap();
    dock.split(right, Edge::Top, 0.4, ["e"]).unwrap();
    dock.select(&"d");
    dock.move_tab(&"b", right, 0).unwrap();
    let json = dock.save_layout().unwrap();
    let mut restored = Dock::<&str>::load_layout(&json).unwrap();
    assert_eq!(restored.tabs(right).unwrap(), &["b", "c", "d"]);
    assert_eq!(restored.active(right), Some(&"b"));
    assert_eq!(restored.save_layout().unwrap(), json);
    restored.split(a, Edge::Left, 0.2, ["f"]).unwrap();
    assert_eq!(restored.panes().len(), 4);
    for (from, to) in [
        ("\"d\"", "\"b\""),
        ("\"active\": 0", "\"active\": 9"),
        ("\"ratio\": 0.7", "\"ratio\": -1"),
        ("\"next\": 3", "\"next\": 1"),
        ("\"version\": 1", "\"version\": 2"),
    ] {
        let broken = json.replacen(from, to, 1);
        assert_ne!(broken, json);
        assert!(Dock::<String>::load_layout(&broken).is_err());
    }
}
