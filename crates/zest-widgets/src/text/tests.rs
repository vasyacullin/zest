use super::*;

fn cache() -> TextCache {
    TextCache::new(&[include_bytes!("../../../../assets/fonts/NotoSans.ttf")]).unwrap()
}

#[test]
fn borrowed_measurements_share_prepared_shapes_and_respect_font_and_scale() {
    let mut cache = cache();
    let font = Font::new(16., 400);
    let mut stats = FrameStats::default();
    let label = String::from("Response · время");
    let width = cache.line_width(&label, font, &mut stats).unwrap();
    drop(label);
    let run = Run::new("Response · время".into(), font);
    let rect = Rect::from_xywh(0., 0., 240., 40.);
    let first = cache.prepare(&run, rect, rect, None, &mut stats).unwrap();
    assert_eq!(width, f64::from(first.paragraph.size().0.ceil()));
    assert_eq!((stats.shaped, stats.rasterized), (1, 1));
    assert_eq!(first.tiles.len(), 1);
    assert!(!first.tiles.spilled());
    assert!(!first.tiles.clone().spilled());
    cache.finish();
    cache.begin(ScaleFactor::default());
    let second = cache.prepare(&run, rect, rect, None, &mut stats).unwrap();
    assert!(Arc::ptr_eq(&first.paragraph, &second.paragraph));
    assert_eq!(first.tiles[0].id, second.tiles[0].id);
    for other in [Font::new(18., 400), Font::new(16., 600)] {
        cache
            .line_width(run.text.resolve("").unwrap(), other, &mut stats)
            .unwrap();
    }
    assert_eq!(stats.shaped, 3);
    cache.begin(ScaleFactor::new(1.25).unwrap());
    let scaled = cache.prepare(&run, rect, rect, None, &mut stats).unwrap();
    assert_eq!((stats.shaped, stats.rasterized), (4, 2));
    assert_ne!(first.tiles[0].id, scaled.tiles[0].id);
    assert_eq!(scaled.paragraph.scale(), 1.25);
}

#[test]
fn packed_labels_keep_offsets_through_growth_and_release_capacity_on_trim() {
    let mut cache = cache();
    let font = Font::new(14., 500);
    let source = "Привет";
    let early = cache.run(Cow::Borrowed(source), font);
    let empty = cache.run(Cow::Borrowed(""), font);
    let owned = String::from("By value");
    let pointer = owned.as_ptr();
    let moved = cache.run(Cow::Owned(owned), font);
    let large = "拡大".repeat(500);
    let late = cache.run(Cow::Borrowed(&large), font);
    assert_eq!(early.text.resolve(&cache.labels).unwrap(), source);
    assert_eq!(empty.text.resolve(&cache.labels).unwrap(), "");
    assert_eq!(moved.text.resolve(&cache.labels).unwrap().as_ptr(), pointer);
    assert_eq!(late.text.resolve(&cache.labels).unwrap(), large);
    let capacity = cache.labels.capacity();
    cache.begin(ScaleFactor::default());
    assert!(cache.labels.is_empty());
    assert_eq!(cache.labels.capacity(), capacity);
    cache.run(Cow::Borrowed(&large), font);
    cache.finish();
    assert!(cache.labels.is_empty());
    assert_eq!(cache.labels.capacity(), capacity);
    cache.trim_memory();
    assert_eq!(cache.labels.capacity(), 0);
}

#[test]
fn prepare_accepts_empty_labels_and_does_not_cache_invalid_shapes() {
    let mut cache = cache();
    let mut stats = FrameStats::default();
    let font = Font::new(16., 400);
    let rect = Rect::from_xywh(0., 0., 200., 32.);
    let empty = Run::new(String::new(), font);
    let text = cache.prepare(&empty, rect, rect, None, &mut stats).unwrap();
    assert!(text.tiles.is_empty());
    assert_eq!(stats.rasterized, 0);
    let invalid = Run::new("x".repeat(zest_text::raster::MAX_TEXT_BYTES + 1), font);
    assert!(matches!(
        cache.prepare(&invalid, rect, rect, None, &mut stats),
        Err(RasterError::InputTooLarge)
    ));
    assert_eq!(cache.shapes.len(), 1);
    assert!(cache.line_width("OK", font, &mut stats).unwrap() > 0.);
}

#[test]
fn only_visible_tiles_are_visited_across_a_column_boundary() {
    let mut cache = cache();
    let mut stats = FrameStats::default();
    let font = Font::new(16., 400);
    let run = Run::new("Wide ".repeat(140), font);
    let rect = Rect::from_xywh(0., 0., 8_000., 32.);
    // The run is vertically centered. Stay inside one row so this
    // exercises only the boundary between columns 0 and 1.
    let clip = Rect::from_xywh(510., 16., 6., 6.);
    let text = cache.prepare(&run, rect, clip, None, &mut stats).unwrap();
    assert_eq!(text.tiles.len(), 2);
    assert_eq!(text.tiles[0].bitmap.origin_x, 0);
    assert_eq!(text.tiles[1].bitmap.origin_x, 512);
    let right = Rect::from_xywh(512., 16., 6., 6.);
    let text = cache.prepare(&run, rect, right, None, &mut stats).unwrap();
    assert_eq!(text.tiles.len(), 1);
    assert_eq!(text.tiles[0].bitmap.origin_x, 512);
    assert_eq!(stats.rasterized, 2);
}
