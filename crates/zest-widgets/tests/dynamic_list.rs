use zest_widgets::ListLayout;

#[test]
fn updates_match_rebuilt_prefixes_across_blocks_and_boundaries() {
    // Include both sides of block and tree-level boundaries.
    let mut seed = 0x31415926_u32;
    for count in [1, 2, 31, 32, 33, 63, 64, 65, 257, 1003] {
        let mut heights: Vec<_> = (0..count).map(|i| 4.25 + (i % 11) as f32 * 0.1).collect();
        let mut dynamic = ListLayout::dynamic(heights.iter().copied())
            .unwrap()
            .overscan(0);
        for step in 0..96 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let row = (seed >> 5) as usize % count;
            let height = (seed % 1777 + 1) as f32 * 0.075;
            assert!(dynamic.set_row_height(row, height));
            heights[row] = height;
            let rebuilt = ListLayout::variable(heights.iter().copied())
                .unwrap()
                .overscan(0);
            for i in [0, row, row + 1, count - 1, count] {
                let y = rebuilt.position(i);
                assert_eq!(dynamic.position(i), y);
                assert_eq!(dynamic.row_height(i), rebuilt.row_height(i));
                for point in [y.next_down(), y, y.next_up()] {
                    assert_eq!(dynamic.index_at(point), rebuilt.index_at(point));
                    let view = (step % 19 + 1) as f64 * 5.125;
                    assert_eq!(dynamic.range(point, view), rebuilt.range(point, view));
                }
            }
            let y = dynamic.position(row);
            assert_eq!(dynamic.range(y, f64::from(height)).rows, row..row + 1);
        }
    }
}

#[test]
fn empty_static_and_invalid_edits_are_safe_and_atomic() {
    let mut empty = ListLayout::dynamic([]).unwrap();
    assert!(empty.is_empty());
    assert_eq!(empty.range(1., 50.).rows, 0..0);
    assert_eq!(empty.index_at(0.), None);
    assert_eq!(empty.row_height(usize::MAX), None);
    assert!(!empty.set_row_height(0, 1.));
    assert!(ListLayout::dynamic(std::iter::repeat_n(1., usize::MAX)).is_none());
    for invalid in [-1., 0., f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        assert!(ListLayout::dynamic([1., invalid]).is_none());
    }
    assert!(ListLayout::dynamic([f32::MAX, 1.]).is_none());
    assert!(ListLayout::dynamic([f32::MAX, f32::MAX]).is_none());
    for mut list in [
        ListLayout::fixed(2, 4.).unwrap(),
        ListLayout::variable([4., 7.]).unwrap(),
    ] {
        assert!(!list.set_row_height(0, 1.));
        assert_eq!(list.row_height(0), Some(4.));
        assert_eq!(list.row_height(usize::MAX), None);
    }
    let mut huge = ListLayout::dynamic([f32::MAX / 2.; 2]).unwrap();
    assert!(!huge.set_row_height(1, f32::MAX));
    assert_eq!(huge.position(2), f64::from(f32::MAX));
    let mut list = ListLayout::dynamic([4., 5., 8.]).unwrap();
    assert!(!list.resize_fixed(1));
    assert!(list.set_row_height(1, 5.));
    assert!(!list.set_row_height(usize::MAX, 10.));
    for invalid in [
        0.,
        -0.01,
        f32::NAN,
        f32::INFINITY,
        f32::MAX,
        f32::MIN_POSITIVE,
    ] {
        assert!(!list.set_row_height(1, invalid));
        assert_eq!(list.position(usize::MAX), 17.);
        assert_eq!(list.row_height(1), Some(5.));
        assert_eq!(list.index_at(9.), Some(2));
    }
    for height in [0., -1., f64::NAN, f64::INFINITY] {
        assert_eq!(list.range(0., height).rows, 0..0);
    }
    assert_eq!(list.index_at(f64::NAN), None);
    assert_eq!(list.index_at(17.), None);
}

#[test]
fn distant_rows_and_repeated_toggles_do_not_drift() {
    let mut list = ListLayout::dynamic(std::iter::repeat_n(25.1, 100_000)).unwrap();
    let total = list.position(list.len());
    for _ in 0..1_024 {
        assert!(list.set_row_height(32_768, 98.6));
        assert_eq!(list.index_at(list.position(99_999)), Some(99_999));
        assert!(list.set_row_height(32_768, 25.1));
        assert_eq!(list.position(list.len()), total);
    }
    assert!(list.set_row_height(99_999, 38.));
    assert_eq!(list.range(f64::INFINITY, 20.).rows, 99_997..100_000);
    assert_eq!(list.range(0., 100.).rows, 0..6);
}

#[cfg(feature = "default-fonts")]
#[test]
fn anchors_pins_and_reveals_follow_resized_rows() -> Result<(), zest_widgets::UiError> {
    use zest_widgets::prelude::*;
    let mut ctx = Context::new();
    let mut list = ListLayout::dynamic(std::iter::repeat_n(25., 100_000))
        .unwrap()
        .overscan(0);
    let anchor = list.anchor(2_000_018., |i| i).unwrap();
    assert_eq!((anchor.key, anchor.offset), (80_000, 18.));
    assert!(list.restore(&anchor, |&i| Some(i)));
    list.pin(12);
    list.pin(12);
    assert!(list.set_row_height(12, 52.));
    let mut seen = Vec::new();
    let input = FrameInput::new(300., 220.);
    let frame = ctx.frame(input, |ui| {
        let range = list.show(ui, "events", 60., |i| i, |_, i| seen.push(i));
        assert_eq!(range.offset, 2_000_045.);
        assert_eq!(range.rows, 80_000..80_004);
    })?;
    assert_eq!(seen, [12, 80_000, 80_001, 80_002, 80_003]);
    assert!(frame.layout.boxes().len() < 16);
    assert!(
        frame
            .layout
            .boxes()
            .iter()
            .any(|b| b.bounds.size.height == 52.)
    );
    assert!(list.restore(&anchor, |&i| Some(i)));
    assert!(list.set_row_height(80_000, 12.));
    ctx.frame(input, |ui| {
        let range = list.show(ui, "events", 60., |i| i, |_, _| {});
        assert_eq!(range.offset, 2_000_027.);
    })?;
    list.reveal(99_999);
    assert!(list.set_row_height(99_999, 55.));
    ctx.frame(input, |ui| {
        let range = list.show(ui, "events", 60., |i| i, |_, _| {});
        assert_eq!(range.rows, 99_998..100_000);
        assert_eq!(range.offset, list.position(list.len()) - 60.);
    })?;
    Ok(())
}
