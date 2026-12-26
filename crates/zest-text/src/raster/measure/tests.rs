use super::*;
fn rasterizer() -> Rasterizer {
    let mut raster = Rasterizer::new();
    raster
        .register_font(include_bytes!("../../../../../assets/fonts/NotoSans.ttf").to_vec())
        .unwrap();
    raster
        .register_font(include_bytes!("../../../../../assets/fonts/NotoSansArabic.ttf").to_vec())
        .unwrap();
    raster
}
const FAMILIES: &[&str] = &["Noto Sans", "Noto Sans Arabic"];

#[test]
fn rasterization_from_a_shape_matches_direct_paragraphs_at_multiple_widths_and_dpi() {
    let source = "office e\u{301} Привет\nلا العربية one two three";
    let mut raster = rasterizer();
    for scale in [1.0, 1.25, 1.5] {
        let shaped = raster
            .shape(
                source,
                FAMILIES,
                ShapeOptions {
                    font_size: 18.0,
                    scale,
                },
            )
            .unwrap();
        assert_eq!(shaped.scale(), scale);
        for width in [110.0, 400.0, 110.0] {
            let cached = raster.paragraph_from_shape(&shaped, width).unwrap();
            let direct = raster
                .paragraph(
                    source,
                    FAMILIES,
                    RasterOptions {
                        font_size: 18.0,
                        scale,
                        width,
                    },
                )
                .unwrap();
            assert_eq!(cached.bitmap(), direct.bitmap());
            assert_eq!(cached.text(), source);
            assert_eq!(
                cached.caret(source.len()).unwrap(),
                direct.caret(source.len()).unwrap()
            );
            let measured = shaped.measure(MeasureWidth::Definite(width)).unwrap();
            assert_eq!(measured.height, cached.bitmap().metrics.height);
            assert_eq!(measured.lines, cached.bitmap().metrics.lines);
        }
    }
}

#[test]
fn rasterization_from_a_shape_needs_no_registered_fonts_in_the_destination() {
    let mut source = rasterizer();
    let shaped = source
        .shape("Привет العربية e\u{301}", FAMILIES, ShapeOptions::default())
        .unwrap();
    let expected = source.paragraph_from_shape(&shaped, 200.0).unwrap();
    drop(source);
    let mut destination = Rasterizer::new();
    assert!(
        destination
            .paragraph(shaped.text(), FAMILIES, RasterOptions::default())
            .is_err()
    );
    let restored = destination.paragraph_from_shape(&shaped, 200.0).unwrap();
    assert_eq!(restored.bitmap(), expected.bitmap());
}

#[test]
fn invalid_raster_widths_and_bitmap_budget_failures_leave_shapes_and_paragraphs_valid() {
    let mut raster = rasterizer();
    let shaped = raster
        .shape(
            "e\u{301} one two three",
            FAMILIES,
            ShapeOptions {
                font_size: 18.0,
                scale: 1.25,
            },
        )
        .unwrap();
    let paragraph = raster.paragraph_from_shape(&shaped, 100.0).unwrap();
    let guard = paragraph
        .layout_selection(crate::Selection::caret(0))
        .unwrap();
    for width in [0.0, -1.0, f32::NAN, f32::INFINITY, 4096.0] {
        assert!(raster.paragraph_from_shape(&shaped, width).is_err());
    }
    assert!(shaped.measure(MeasureWidth::Definite(0.0)).is_ok());
    let next = raster.paragraph_from_shape(&shaped, 100.0).unwrap();
    assert_eq!(paragraph.bitmap(), next.bitmap());
    paragraph.selection_caret(&guard).unwrap();
    assert!(matches!(
        next.selection_caret(&guard),
        Err(RasterError::ForeignSelection)
    ));
    let large = raster
        .shape(&"one\n".repeat(5000), FAMILIES, ShapeOptions::default())
        .unwrap();
    assert!(matches!(
        raster.paragraph_from_shape(&large, 200.0),
        Err(RasterError::LayoutTooLarge)
    ));
    assert!(large.measure(MeasureWidth::Definite(200.0)).is_ok());
    assert_eq!(
        raster
            .paragraph_from_shape(&shaped, 100.0)
            .unwrap()
            .bitmap(),
        paragraph.bitmap()
    );
}

#[test]
fn measuring_reflows_the_same_shape_and_matches_rasterized_line_metrics() {
    let text = "office Привет e\u{301} العربية one two three four five\nlast ";
    let mut raster = rasterizer();
    for scale in [1.0, 1.25, 1.5] {
        let shape = raster
            .shape(
                text,
                FAMILIES,
                ShapeOptions {
                    font_size: 18.0,
                    scale,
                },
            )
            .unwrap();
        let wide = shape.measure(MeasureWidth::Definite(480.0)).unwrap();
        let narrow = shape.measure(MeasureWidth::Definite(120.0)).unwrap();
        assert!(narrow.lines > wide.lines && narrow.height > wide.height);
        assert_eq!(shape.measure(MeasureWidth::Definite(480.0)).unwrap(), wide);
        for width in [120.0, 480.0] {
            let measured = shape.measure(MeasureWidth::Definite(width)).unwrap();
            let paragraph = raster
                .paragraph(
                    text,
                    FAMILIES,
                    RasterOptions {
                        font_size: 18.0,
                        scale,
                        width,
                    },
                )
                .unwrap();
            assert_eq!(measured.lines, paragraph.bitmap().metrics.lines);
            assert_eq!(measured.height, paragraph.bitmap().metrics.height);
            assert!((measured.width - paragraph.layout.full_width() / scale).abs() < 1e-4);
        }
        assert_eq!(shape.text(), text);
    }
}

#[test]
fn intrinsic_widths_use_real_line_breaks_and_preserve_whitespace_and_empty_lines() {
    let mut raster = rasterizer();
    for text in ["", "one\n", "  one two  ", "one العربية e\u{301} 👩🏽‍💻 two"] {
        let shape = raster
            .shape(text, FAMILIES, ShapeOptions::default())
            .unwrap();
        let min = shape.measure(MeasureWidth::MinContent).unwrap();
        let max = shape.measure(MeasureWidth::MaxContent).unwrap();
        assert!(min.width <= max.width + 1e-4, "{text:?}, {min:?}, {max:?}");
        assert!(min.lines >= max.lines);
        assert_eq!(shape.measure(MeasureWidth::Definite(0.0)).unwrap(), min);
        assert!(max.lines >= if text.ends_with('\n') { 2 } else { 1 });
    }
}

#[test]
fn measurement_is_independent_of_bitmap_budgets_and_keeps_font_data_alive() {
    let mut raster = rasterizer();
    let text = "one\n".repeat(5000);
    let shape = raster
        .shape(&text, FAMILIES, ShapeOptions::default())
        .unwrap();
    assert!(
        raster
            .paragraph(&text, FAMILIES, RasterOptions::default())
            .is_err()
    );
    drop(raster);
    let measurement = shape.measure(MeasureWidth::Definite(200.0)).unwrap();
    assert_eq!(measurement.lines, 5001);
    assert!(measurement.height > 4096.0);
}

#[test]
fn invalid_inputs_do_not_poison_subsequent_shaping_or_measurement() {
    let mut raster = rasterizer();
    assert!(matches!(
        raster.shape("text", &["missing"], ShapeOptions::default()),
        Err(RasterError::UnknownFamily(_))
    ));
    assert!(raster.shape("text", &[], ShapeOptions::default()).is_err());
    assert!(
        raster
            .shape(
                &"x".repeat(MAX_TEXT_BYTES + 1),
                FAMILIES,
                ShapeOptions::default()
            )
            .is_err()
    );
    for options in [
        ShapeOptions {
            font_size: f32::NAN,
            scale: 1.0,
        },
        ShapeOptions {
            font_size: 0.0,
            scale: 1.0,
        },
        ShapeOptions {
            font_size: 18.0,
            scale: 0.0,
        },
    ] {
        assert!(raster.shape("text", FAMILIES, options).is_err());
    }
    let shape = raster
        .shape("text", FAMILIES, ShapeOptions::default())
        .unwrap();
    let valid = shape.measure(MeasureWidth::Definite(100.0)).unwrap();
    for width in [f32::NAN, -1.0, f32::INFINITY] {
        assert!(shape.measure(MeasureWidth::Definite(width)).is_err());
    }
    assert_eq!(shape.measure(MeasureWidth::Definite(100.0)).unwrap(), valid);
}

#[test]
fn measurement_slots_keep_intrinsic_widths_across_resizes_and_skip_failures() {
    use std::cell::Cell;
    let cache = Measurements::default();
    let computations = Cell::new(0);
    let measure = |width: Option<f32>| {
        cache.get_or_measure(width, || {
            computations.set(computations.get() + 1);
            Ok(TextMeasurement {
                width: width.unwrap_or(500.0),
                height: 20.0,
                lines: 1,
            })
        })
    };
    for key in [None, Some(0.0), Some(120.0)] {
        assert_eq!(
            cache.get_or_measure(key, || Err(RasterError::LayoutTooLarge)),
            Err(RasterError::LayoutTooLarge)
        );
    }
    let min = measure(Some(0.0)).unwrap();
    let max = measure(None).unwrap();
    let narrow = measure(Some(120.0)).unwrap();
    let wide = measure(Some(480.0)).unwrap();
    assert_eq!(measure(Some(-0.0)).unwrap(), min);
    assert_eq!(measure(Some(120.0)).unwrap(), narrow);
    assert_eq!(measure(Some(480.0)).unwrap(), wide);
    assert_eq!(computations.get(), 4);

    // The adjacent representable width must not alias the older entry.
    let other = measure(Some(120.0_f32.next_up())).unwrap();
    assert_ne!(other, narrow);
    assert_eq!(measure(None).unwrap(), max);
    assert_eq!(measure(Some(0.0)).unwrap(), min);
    assert_eq!(measure(Some(480.0)).unwrap(), wide);
    assert_eq!(computations.get(), 5);
    assert_eq!(measure(Some(120.0)).unwrap(), narrow);
    assert_eq!(computations.get(), 6);
}

#[test]
fn reflow_runs_outside_the_cache_lock_and_contention_can_bypass_storage() {
    let cache = Measurements::default();
    let width = Some(110.5);
    let expected = TextMeasurement {
        width: 107.0,
        height: 85.0,
        lines: 4,
    };
    let measure = || {
        assert!(cache.wrapped.try_lock().is_ok());
        Ok(expected)
    };
    assert_eq!(cache.get_or_measure(width, measure), Ok(expected));
    let held = cache.wrapped.try_lock().unwrap();
    assert_eq!(
        cache.get_or_measure(width, || Err(RasterError::LayoutTooLarge)),
        Err(RasterError::LayoutTooLarge)
    );
    drop(held);
    assert_eq!(
        cache.get_or_measure(width, || Err(RasterError::LayoutTooLarge)),
        Ok(expected)
    );
}

#[test]
#[cfg(target_pointer_width = "64")]
fn unrepresentable_line_counts_bypass_storage_without_truncating() {
    let cache = Measurements::default();
    let large = TextMeasurement {
        width: 10.0,
        height: 50.0,
        lines: usize::MAX,
    };
    for width in [None, Some(0.0), Some(24.5)] {
        assert_eq!(cache.get_or_measure(width, || Ok(large)), Ok(large));
        assert_eq!(
            cache.get_or_measure(width, || Err(RasterError::LayoutTooLarge)),
            Err(RasterError::LayoutTooLarge)
        );
    }
}

#[test]
fn cached_measurements_match_fresh_reflows_for_fractional_widths_and_dpi() {
    let mut raster = rasterizer();
    for scale in [1.0, 1.25, 2.0] {
        for text in [
            "",
            "  a  b\n",
            "Hello e\u{301} مرحبا Привет!\nSecond line   ",
        ] {
            let shape = raster
                .shape(
                    text,
                    FAMILIES,
                    ShapeOptions {
                        font_size: 17.5,
                        scale,
                    },
                )
                .unwrap();
            for width in [
                MeasureWidth::MinContent,
                MeasureWidth::MaxContent,
                MeasureWidth::Definite(-0.0),
                MeasureWidth::Definite(70.25),
                MeasureWidth::Definite(73.5),
                MeasureWidth::Definite(70.25),
                MeasureWidth::Definite(240.75),
                MeasureWidth::Definite(70.25),
                MeasureWidth::MaxContent,
            ] {
                let layout = shape.reflow(width).unwrap();
                let expected = TextMeasurement {
                    width: layout.layout.full_width() / scale,
                    height: layout.layout.height() / scale,
                    lines: layout.layout.len(),
                };
                assert_eq!(shape.measure(width).unwrap(), expected);
                assert_eq!(shape.measure(width).unwrap(), expected);
            }
        }
    }
}

#[test]
#[cfg(not(target_family = "wasm"))]
fn concurrent_readers_can_measure_the_same_shape_at_different_widths() {
    let shape = rasterizer()
        .shape(
            "One two three أربعة خمسة\nline two",
            FAMILIES,
            ShapeOptions::default(),
        )
        .unwrap();
    let cases = [
        MeasureWidth::MinContent,
        MeasureWidth::MaxContent,
        MeasureWidth::Definite(65.0),
        MeasureWidth::Definite(124.75),
        MeasureWidth::Definite(330.0),
    ]
    .map(|width| {
        (
            width,
            shape
                .measure_uncached(width.physical(shape.scale()).unwrap())
                .unwrap(),
        )
    });
    std::thread::scope(|scope| {
        for start in 0..4 {
            let shape = &shape;
            scope.spawn(move || {
                for i in start..start + 32 {
                    let (width, expected) = cases[i % cases.len()];
                    assert_eq!(shape.measure(width).unwrap(), expected);
                }
            });
        }
    });
}
