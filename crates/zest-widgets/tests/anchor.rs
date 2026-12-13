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
