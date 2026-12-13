use super::*;

#[test]
fn character_boxes_follow_logical_graphemes_and_visual_advances() {
    use unicode_segmentation::UnicodeSegmentation;
    let mut raster = rasterizer();
    for text in [
        "office Привет",
        "a\u{301}👩🏽‍💻🇷🇺",
        "abc مرحبا xyz",
        "مرحبا\r\nмир\n",
        "",
    ] {
        for scale in [1., 1.5] {
            let p = raster
                .shape(
                    text,
                    FAMILIES,
                    ShapeOptions {
                        font_size: 16.,
                        scale,
                    },
                )
                .unwrap()
                .reflow(MeasureWidth::Definite(124.))
                .unwrap();
            let boxes = p.grapheme_boxes();
            assert_eq!(
                boxes
                    .iter()
                    .map(|g| &text[g.bytes.clone()])
                    .collect::<Vec<_>>(),
                text.graphemes(true).collect::<Vec<_>>()
            );
            for b in &boxes {
                assert!(
                    b.bounds.width >= 0. && b.bounds.height > 0.,
                    "{text:?} {b:?}"
                );
                assert!(b.bounds.x.is_finite() && b.bounds.y.is_finite());
            }
            if text.starts_with("abc") {
                let arabic: Vec<_> = boxes.iter().filter(|b| b.rtl).collect();
                assert!(arabic.len() >= 5);
                assert!(arabic.windows(2).all(
                    |pair| pair[0].line != pair[1].line || pair[0].bounds.x >= pair[1].bounds.x
                ));
            }
            if text.starts_with("office") {
                let first = &boxes[0].bounds;
                let right = p.caret(1).unwrap().x;
                assert!((first.x + first.width - right).abs() < 0.01);
            }
        }
    }
}

#[test]
fn tiled_ink_matches_full_render_across_seams_and_preserves_selection_identity() {
    let mut r = rasterizer();
    let s = r
        .shape(
            "abc Привет\nمرحبا بالعالم\nWorld",
            FAMILIES,
            ShapeOptions {
                font_size: 19.0,
                scale: 1.25,
            },
        )
        .unwrap();
    let geometry = s.reflow(MeasureWidth::Definite(170.0)).unwrap();
    let selection = geometry.selection_at(44.0, 22.0).unwrap();
    let full = r.rasterize_layout(&geometry).unwrap();
    for y in (0..full.height).step_by(15) {
        for x in (0..full.width).step_by(43) {
            let w = 43.min(full.width - x);
            let h = 15.min(full.height - y);
            let tile = r
                .rasterize_region(
                    &geometry,
                    [full.origin_x + x as i32, full.origin_y + y as i32],
                    [w, h],
                )
                .unwrap();
            assert_eq!(tile.metrics, full.metrics);
            for row in 0..h {
                let start = (((y + row) * full.width + x) * 4) as usize;
                let i = (row * w * 4) as usize;
                assert_eq!(
                    &tile.rgba8[i..i + 4 * w as usize],
                    &full.rgba8[start..start + 4 * w as usize]
                );
            }
        }
    }
    assert!(geometry.selection_caret(&selection).is_ok());
    assert!(
        r.rasterize_region(&geometry, [i32::MAX, 0], [2, 2])
            .is_err()
    );
    assert!(r.rasterize_region(&geometry, [0, 0], [0, 32]).is_err());
    assert!(r.rasterize_region(&geometry, [0, 0], [4096, 4096]).is_err());
}

#[test]
fn one_long_line_can_be_edited_beyond_the_texture_limit() {
    let mut r = rasterizer();
    let s = r
        .shape(&"long text ".repeat(110), FAMILIES, ShapeOptions::default())
        .unwrap();
    let layout = s.reflow(MeasureWidth::MaxContent).unwrap();
    let end = layout.caret(s.text().len()).unwrap();
    assert!(end.x > 4096.0);
    assert!(matches!(
        r.rasterize_layout(&layout),
        Err(RasterError::LayoutTooLarge)
    ));
    let tile = r
        .rasterize_region(&layout, [end.x as i32 - 300, 0], [320, 50])
        .unwrap();
    assert_eq!(tile.metrics.lines, 1);
    assert!(tile.rgba8.iter().any(|v| *v > 0));
}

#[test]
fn scrolling_extents_include_trailing_whitespace_and_final_empty_line_caret() {
    let mut raster = rasterizer();
    for sample in [
        "",
        "one\n",
        "one             ",
        "                    ",
        "العربية",
    ] {
        let paragraph = raster
            .paragraph(sample, FAMILIES, RasterOptions::default())
            .unwrap();
        let caret = paragraph.caret(sample.len()).unwrap();
        let (width, height) = paragraph.content_size();
        assert!(width >= caret.x + caret.width);
        assert!(height >= caret.y + caret.height);
        assert!(width >= f64::from(paragraph.bitmap().metrics.width));
        let start = paragraph.caret(0).unwrap();
        assert!(
            width >= start.x + start.width,
            "{sample:?}: extent {width}, start {start:?}"
        );
    }
}

#[test]
fn snapshot_geometry_uses_logical_coordinates_for_wrapped_and_rtl_text() {
    let mut raster = rasterizer();
    let sample = "Привет office\nالعربية e\u{301}";
    let one = raster
        .paragraph(
            sample,
            FAMILIES,
            RasterOptions {
                width: 110.0,
                ..Default::default()
            },
        )
        .unwrap();
    let dpi = raster
        .paragraph(
            sample,
            FAMILIES,
            RasterOptions {
                width: 110.0,
                scale: 1.5,
                ..Default::default()
            },
        )
        .unwrap();
    let a = one.caret(sample.len()).unwrap();
    let b = dpi.caret(sample.len()).unwrap();
    assert!((a.x - b.x).abs() < 1.0 && (a.y - b.y).abs() < 1.0);
    assert!(a.height > 0.0 && a.width > 0.0);
    let rects = one
        .selection_rects(crate::Selection::new(sample.len(), 0))
        .unwrap();
    assert!(rects.len() >= one.bitmap().metrics.lines);
    assert!(rects.iter().all(|r| r.width > 0.0 && r.height > 0.0));
    for (i, _) in sample.char_indices().filter(|(_, c)| !c.is_whitespace()) {
        assert!(one.caret(i).is_ok());
    }
    assert!(one.caret(1).is_err());
    assert!(one.caret(usize::MAX).is_err());
    assert!(one.selection_rects(crate::Selection::new(0, 1)).is_err());
    assert!(one.hit_test(f64::NAN, 0.0).is_err());
    for y in [-20.0, 0.0, 20.0, 10000.0] {
        for x in [-20.0, 0.0, 20.0, 10000.0] {
            let offset = one.hit_test(x, y).unwrap();
            assert!(crate::boundary(sample, offset));
        }
    }
}

#[test]
fn empty_paragraph_has_a_caret_and_hit_tests_ligatures_to_grapheme_boundaries() {
    let mut raster = rasterizer();
    let blank = raster
        .paragraph("", FAMILIES, RasterOptions::default())
        .unwrap();
    assert!(blank.caret(0).unwrap().height > 0.0);
    assert_eq!(blank.hit_test(10.0, 10.0).unwrap(), 0);
    let sample = "fi e\u{301} العربية";
    let paragraph = raster
        .paragraph(sample, FAMILIES, RasterOptions::default())
        .unwrap();
    for x in 0..200 {
        assert!(crate::boundary(
            sample,
            paragraph.hit_test(f64::from(x), 10.0).unwrap()
        ));
    }
}

const SANS: &[u8] = include_bytes!("../../../../assets/fonts/NotoSans.ttf");
const ARABIC: &[u8] = include_bytes!("../../../../assets/fonts/NotoSansArabic.ttf");
const FAMILIES: &[&str] = &["Noto Sans", "Noto Sans Arabic"];

fn rasterizer() -> Rasterizer {
    let mut raster = Rasterizer::new();
    assert_eq!(raster.register_font(SANS.to_vec()).unwrap(), ["Noto Sans"]);
    assert_eq!(
        raster.register_font(ARABIC.to_vec()).unwrap(),
        ["Noto Sans Arabic"]
    );
    raster
}

#[test]
fn cached_glyphs_match_uncached_masks_across_scripts_weights_dpi_and_subpixel_positions() {
    let mut raster = rasterizer();
    // Layouts retain the registered faces. Use the very same layouts in a
    // separate rasterizer with no fonts or cache entries of its own.
    let mut reference = Rasterizer::new();
    reference.set_glyph_cache_budget(0);
    for (size, scale) in [(15., 1.), (15., 1.25), (18.5, 1.5), (18.5, 2.)] {
        for weight in [400, 700, 410] {
            let shaped = raster
                .shape_weighted(
                    "ffix x  x\nПриве́т, مرحبا\n👩 Zest 123",
                    FAMILIES,
                    ShapeOptions {
                        font_size: size,
                        scale,
                    },
                    weight,
                )
                .unwrap();
            let p = shaped.reflow(MeasureWidth::Definite(130.)).unwrap();
            let expected = reference.rasterize_layout(&p).unwrap();
            let actual = raster.rasterize_layout(&p).unwrap();
            assert!(
                actual == expected,
                "size={size}, scale={scale}, weight={weight}"
            );
            let first = raster.glyph_cache_stats();
            assert!(first.entries > 0 && first.bytes > 0 && first.bytes <= first.budget);
            assert!(raster.rasterize_layout(&p).unwrap() == expected);
            let second = raster.glyph_cache_stats();
            assert_eq!(second.hits - first.hits, expected.metrics.glyphs as u64);
            assert_eq!(second.misses, first.misses);
        }
    }
    let stats = reference.glyph_cache_stats();
    assert_eq!((stats.hits, stats.entries, stats.bytes), (0, 0, 0));
    assert!(stats.misses > 0);
}

#[test]
fn tiny_mask_budget_survives_eviction_trimming_and_oversize_glyphs() {
    let mut raster = rasterizer();
    let sample = "ABCDEFGHIJKLM abcdefghijk АБВ 0123456 مرحبا";
    let options = RasterOptions::default();
    let expected = raster.rasterize(sample, FAMILIES, options).unwrap();
    for budget in [0, 1, 256, 8192, 64, 1024 * 1024] {
        raster.set_glyph_cache_budget(budget);
        for _ in 0..3 {
            assert!(raster.rasterize(sample, FAMILIES, options).unwrap() == expected);
            let stats = raster.glyph_cache_stats();
            assert_eq!(stats.budget, budget);
            assert!(stats.bytes <= budget);
            assert!(stats.entries <= 4096);
        }
        raster.trim_memory();
        let stats = raster.glyph_cache_stats();
        assert_eq!((stats.budget, stats.bytes, stats.entries), (budget, 0, 0));
    }
}

#[test]
fn mixed_scripts_use_explicit_fallback_and_rtl_shaping() {
    let mut raster = rasterizer();
    let text = raster
        .rasterize(
            "Zest office\nПривет, мир!\nالعربية",
            FAMILIES,
            RasterOptions::default(),
        )
        .unwrap();
    assert_eq!(text.metrics.lines, 3);
    assert_eq!(text.metrics.fonts, 2);
    assert_eq!(text.metrics.missing_glyphs, 0);
    assert!(text.metrics.rtl_runs > 0);
    assert!(text.metrics.glyphs > 16);
    assert!(
        text.rgba8
            .as_chunks::<4>()
            .0
            .iter()
            .any(|p| p[3] > 0 && p[3] < 255)
    );
    assert!(
        text.rgba8
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[3] > 0)
            .all(|p| p[..3] == [255; 3])
    );
    let ligature = raster
        .rasterize("fi", FAMILIES, RasterOptions::default())
        .unwrap();
    assert!(
        ligature.metrics.glyphs < 2,
        "the fixture's Latin fi ligature must be shaped"
    );
    assert_eq!(ligature.metrics.missing_glyphs, 0);
    // This Noto Arabic face joins lam/alef using contextual forms, retaining
    // two glyphs. A zero-width non-joiner must change the resulting ink.
    let joined = raster
        .rasterize("لا", FAMILIES, RasterOptions::default())
        .unwrap();
    let separated = raster
        .rasterize("ل\u{200c}ا", FAMILIES, RasterOptions::default())
        .unwrap();
    assert_ne!(joined.rgba8, separated.rgba8);
}

#[test]
fn wrapping_and_fractional_dpi_preserve_logical_metrics() {
    let mut raster = rasterizer();
    let sample = "Привет office e\u{301} العربية";
    let wide = raster
        .rasterize(sample, FAMILIES, RasterOptions::default())
        .unwrap();
    let dpi = raster
        .rasterize(
            sample,
            FAMILIES,
            RasterOptions {
                scale: 1.5,
                ..Default::default()
            },
        )
        .unwrap();
    assert!((wide.metrics.width - dpi.metrics.width).abs() < 1.0);
    assert!((wide.metrics.height - dpi.metrics.height).abs() < 1.0);
    assert_eq!(wide.metrics.lines, dpi.metrics.lines);
    assert_eq!(wide.metrics.glyphs, dpi.metrics.glyphs);
    assert!(dpi.width > wide.width && dpi.height > wide.height);
    let narrow = raster
        .rasterize(
            sample,
            FAMILIES,
            RasterOptions {
                width: 95.0,
                ..Default::default()
            },
        )
        .unwrap();
    assert!(narrow.metrics.lines > wide.metrics.lines);
    assert!(narrow.height > wide.height);
}

#[test]
fn negative_overhangs_are_included_and_repeated_calls_reproduce_pixels() {
    let mut raster = rasterizer();
    let options = RasterOptions {
        font_size: 32.0,
        scale: 1.25,
        ..Default::default()
    };
    let before = raster.rasterize("j\u{301}", FAMILIES, options).unwrap();
    assert!(
        before.origin_x < 0,
        "fixture must exercise a left glyph overhang"
    );
    raster
        .rasterize("عربي", FAMILIES, RasterOptions::default())
        .unwrap();
    let after = raster.rasterize("j\u{301}", FAMILIES, options).unwrap();
    assert_eq!(before, after);
    assert_eq!(
        before.rgba8.len(),
        before.width as usize * before.height as usize * 4
    );
    assert!(before.rgba8.as_chunks::<4>().0.iter().any(|p| p[3] != 0));
}

#[test]
fn missing_characters_are_reported_and_whitespace_is_transparent() {
    let mut raster = rasterizer();
    let missing = raster
        .rasterize("日本👩", FAMILIES, RasterOptions::default())
        .unwrap();
    assert!(missing.metrics.missing_glyphs >= 3);
    for sample in ["", "  ", "\n"] {
        let blank = raster
            .rasterize(sample, FAMILIES, RasterOptions::default())
            .unwrap();
        assert!(blank.rgba8.as_chunks::<4>().0.iter().all(|p| p[3] == 0));
        assert!(blank.width >= 1 && blank.height >= 1);
    }
}

#[test]
fn invalid_inputs_and_budgets_fail_without_poisoning_later_work() {
    let mut raster = Rasterizer::new();
    assert_eq!(
        raster.register_font(vec![0; 100]),
        Err(RasterError::InvalidFont)
    );
    assert_eq!(
        raster.register_font(vec![0; MAX_FONT_BYTES + 1]),
        Err(RasterError::FontBudgetExceeded)
    );
    assert!(matches!(
        raster.rasterize("x", &["Noto Sans"], RasterOptions::default()),
        Err(RasterError::UnknownFamily(_))
    ));
    raster.register_font(SANS.to_vec()).unwrap();
    for options in [
        RasterOptions {
            font_size: f32::NAN,
            ..Default::default()
        },
        RasterOptions {
            font_size: 0.0,
            ..Default::default()
        },
        RasterOptions {
            font_size: 257.0,
            ..Default::default()
        },
        RasterOptions {
            scale: f32::INFINITY,
            ..Default::default()
        },
        RasterOptions {
            scale: -1.0,
            ..Default::default()
        },
        RasterOptions {
            scale: 0.0,
            ..Default::default()
        },
        RasterOptions {
            width: f32::NAN,
            ..Default::default()
        },
        RasterOptions {
            width: 4097.0,
            ..Default::default()
        },
    ] {
        assert_eq!(
            raster.rasterize("x", &["Noto Sans"], options).unwrap_err(),
            RasterError::InvalidOptions
        );
    }
    assert_eq!(
        raster
            .rasterize("x", &[], RasterOptions::default())
            .unwrap_err(),
        RasterError::InvalidOptions
    );
    assert_eq!(
        raster
            .rasterize(
                &"x".repeat(MAX_TEXT_BYTES + 1),
                &["Noto Sans"],
                RasterOptions::default()
            )
            .unwrap_err(),
        RasterError::InputTooLarge
    );
    assert_eq!(
        raster
            .rasterize(&"\n".repeat(5000), &["Noto Sans"], RasterOptions::default())
            .unwrap_err(),
        RasterError::LayoutTooLarge
    );
    assert!(
        raster
            .rasterize("still works", &["Noto Sans"], RasterOptions::default())
            .is_ok()
    );
}
