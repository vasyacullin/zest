#![cfg(feature = "default-fonts")]
use zest_widgets::prelude::*;

fn show(ctx: &mut Context, list: &mut ListLayout) -> ListRange {
    let mut range = None;
    ctx.frame(FrameInput::new(240.0, 260.0), |ui| {
        range = Some(list.show(ui, "test", 70.0, |i| i, |_, _| {}));
    })
    .unwrap();
    range.unwrap()
}

#[test]
fn preserves_top_key_after_insert_and_remeasurement() {
    let mut ctx = Context::new();
    let old = ListLayout::fixed(8, 35.0).unwrap();
    let anchor = old.anchor(80.0, |row| row + 10).unwrap();
    assert_eq!(
        anchor,
        ListAnchor {
            key: 12,
            offset: 10.0
        }
    );
    assert_eq!(old.anchor(70.0, |row| row).unwrap().key, 2);
    let mut list = ListLayout::variable([22., 30., 31., 52., 40., 50., 50.])
        .unwrap()
        .overscan(0);
    assert!(list.restore(&anchor, |key| Some(key - 9)));
    assert!(!list.restore(&anchor, |_| None));
    let range = show(&mut ctx, &mut list);
    assert_eq!(range.offset, 93.0);
    assert_eq!(range.rows, 3..5);
    assert_eq!(list.anchor(range.offset, |i| i + 9).unwrap(), anchor);
    list.reveal(4);
    assert_eq!(show(&mut ctx, &mut list).offset, 105.0);
    list.reveal(4);
    assert_eq!(show(&mut ctx, &mut list).offset, 105.0);
    list.reveal(2);
    assert_eq!(show(&mut ctx, &mut list).offset, 52.0);
    list.reveal(6);
    assert_eq!(show(&mut ctx, &mut list).offset, 205.0);
    assert!(
        ListLayout::fixed(0, 10.0)
            .unwrap()
            .anchor(0.0, |i| i)
            .is_none()
    );
}

#[test]
fn resizing_a_fixed_list_preserves_overscan_and_drops_obsolete_pins_and_reveals() {
    let mut ctx = Context::new();
    let mut list = ListLayout::fixed(100_000, 10.).unwrap().overscan(1);
    list.scroll_to(90_000);
    assert_eq!(show(&mut ctx, &mut list).rows, 89_999..90_008);
    list.pin(99_999);
    list.reveal(95_000);
    assert!(list.resize_fixed(30));
    assert!(list.resize_fixed(100_000));
    let mut built = Vec::new();
    ctx.frame(FrameInput::new(240., 260.), |ui| {
        list.show(ui, "test", 70., |i| i, |_, i| built.push(i));
    })
    .unwrap();
    assert_eq!(built, (89_999..90_008).collect::<Vec<_>>());
    assert!(list.resize_fixed(30));
    assert_eq!(show(&mut ctx, &mut list).rows, 22..30);
    assert!(list.resize_fixed(0));
    assert_eq!(show(&mut ctx, &mut list).rows, 0..0);
    assert!(list.resize_fixed(4));
    assert_eq!(show(&mut ctx, &mut list).rows, 0..4);

    let mut huge = ListLayout::fixed(1, f32::MAX).unwrap();
    assert!(!huge.resize_fixed(2));
    assert_eq!(huge.len(), 1);
    let mut mixed = ListLayout::variable([10., 15.]).unwrap();
    assert!(!mixed.resize_fixed(12));
    assert_eq!(mixed.position(12), 25.);
}

#[test]
fn borrowed_list_keys_preserve_focus_and_full_identity_across_reorder() {
    use std::{cell::Cell, fmt};
    use zest_core::semantics::SemanticQuery;

    struct Key<'a> {
        prefix: &'a str,
        suffix: &'a str,
        calls: &'a Cell<usize>,
    }
    impl fmt::Display for Key<'_> {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            self.calls.set(self.calls.get() + 1);
            f.write_str(self.prefix)?;
            f.write_str(self.suffix)?;
            f.write_str("🧭")
        }
    }

    let mut list = ListLayout::fixed(2, 48.).unwrap();
    let mut ctx = Context::new();
    let input = FrameInput::new(340., 220.);
    // The shared prefix exactly fills the inline buffer after "row:".
    let prefix = "Ж".repeat(62);
    let mut labels = ["Alpha", "Beta"];
    let first = ctx
        .frame(input, |ui| {
            list.show_keyed(
                ui,
                "records",
                96.,
                |i| format!("{prefix}{}🧭", labels[i]),
                |ui, i, _| {
                    ui.add_keyed_ref("item", Button::borrowed(labels[i]));
                },
            );
        })
        .unwrap();
    let alpha = ctx
        .semantics()
        .find_target(SemanticQuery::new().named("Alpha"))
        .unwrap();
    assert!(ctx.focus(&alpha));
    labels.reverse();
    let calls = Cell::new(0);
    let second = ctx
        .frame(input, |ui| {
            list.show_keyed_ref(
                ui,
                "records",
                96.,
                |i| Key {
                    prefix: &prefix,
                    suffix: labels[i],
                    calls: &calls,
                },
                |ui, i, key| {
                    assert_eq!(key.suffix, labels[i]);
                    ui.add_keyed_ref("item", Button::borrowed(key.suffix));
                },
            );
        })
        .unwrap();
    assert_eq!(calls.get(), 2);
    assert!(alpha.is_live(ctx.scene()));
    assert_eq!(ctx.scene().focused(), Some(alpha.id()));
    let y = |frame: &Frame| frame.layout.bounds(alpha.id()).unwrap().origin.y;
    assert_eq!(y(&second) - y(&first), 48.);
}

#[test]
fn row_format_errors_do_not_commit_partial_keys_or_retain_pins() {
    struct Broken;
    impl std::fmt::Display for Broken {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("partial")?;
            Err(std::fmt::Error)
        }
    }
    let mut list = ListLayout::fixed(10, 20.).unwrap().overscan(0);
    let mut ctx = Context::new();
    let input = FrameInput::new(240., 160.);
    list.pin(8);
    let mut built = Vec::new();
    let result = ctx.frame(input, |ui| {
        list.show_keyed_ref(ui, "items", 40., |_| Broken, |_, i, _| built.push(i));
    });
    assert!(matches!(
        result,
        Err(UiError::InvalidWidget(_, "row key formatting"))
    ));
    assert!(built.is_empty());
    ctx.frame(input, |ui| {
        list.show_keyed_ref(ui, "items", 40., |i| i, |_, i, _| built.push(i));
    })
    .unwrap();
    assert_eq!(built, [0, 1]);
}

#[test]
fn keyed_rows_receive_one_owned_key_per_index_including_duplicate_pins() {
    struct Key(usize);
    impl std::fmt::Display for Key {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "record:{}", self.0)
        }
    }
    let mut list = ListLayout::fixed(100_000, 20.).unwrap().overscan(0);
    let mut ctx = Context::new();
    list.scroll_to(40);
    for pass in 0..2 {
        let mut requested = Vec::new();
        let mut mounted = Vec::new();
        if pass == 0 {
            for i in [99_999, 40, 5, 41, 5, 50, 43, 50, usize::MAX] {
                list.pin(i);
            }
        }
        ctx.frame(FrameInput::new(300., 160.), |ui| {
            let range = list.show_keyed(
                ui,
                "data",
                60.,
                |i| {
                    requested.push(i);
                    Key(i + 1)
                },
                |ui, i, key| {
                    assert_eq!(key.0, i + 1);
                    mounted.push(i);
                    ui.label(key.to_string());
                },
            );
            assert_eq!(range.rows, 40..43);
        })
        .unwrap();
        assert_eq!(requested, mounted);
        if pass == 0 {
            assert_eq!(mounted, [5, 40, 41, 42, 43, 50, 99_999]);
        } else {
            assert_eq!(mounted, [40, 41, 42]);
        }
    }
}
