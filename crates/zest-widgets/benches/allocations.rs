//! Allocation traffic in warmed CPU declarations and whole widget frames.
//! Keep instrumentation separate from the timing benchmarks.
use stats_alloc::{INSTRUMENTED_SYSTEM, Region, Stats, StatsAlloc};
use std::{alloc::System, hint::black_box};
use zest_core::{Scene, UpdateStats};
use zest_widgets::prelude::*;

#[global_allocator]
static ALLOCATOR: &StatsAlloc<System> = &INSTRUMENTED_SYSTEM;

#[derive(Clone, Copy, Debug)]
enum Case {
    Labels,
    BorrowedLabels,
    DistinctLabels,
    Images,
    Buttons,
    BorrowedButtons,
    BorrowedCheckboxes,
    ClippedBorrowedButtons,
    Panels,
    AutoPanels,
    ClippedButtons,
}

fn report(name: &str, total: Stats, samples: usize) {
    let mean = |amount: usize| amount as f64 / samples as f64;
    println!(
        "{name}: allocations={:.1}, reallocations={:.1}, allocated_bytes={:.1}",
        mean(total.allocations),
        mean(total.reallocations),
        mean(total.bytes_allocated),
    );
}

fn declarations(keys: &[String], samples: usize) -> Result<(), zest_core::ReconcileError> {
    let mut scene = Scene::default();
    let declare = |ui: &mut zest_core::Ui, middle: &str| {
        ui.container_ref("list", |ui| {
            for (index, key) in keys.iter().enumerate() {
                let label = if index == keys.len() / 2 {
                    middle
                } else {
                    "Item"
                };
                black_box(ui.button_ref(key, label));
            }
        });
    };
    let stable = |ui: &mut zest_core::Ui| declare(ui, "Item");
    scene.update(stable)?;
    scene.update(stable)?;
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        assert_eq!(scene.update(stable)?, UpdateStats::default());
    }
    let total = region.change();
    report("Borrowed declarations", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));

    scene.clear_paint_invalidation();
    scene.update(|ui| declare(ui, "Changed"))?;
    scene.clear_paint_invalidation();
    let region = Region::new(ALLOCATOR);
    for n in 0..samples {
        let middle = if n % 2 == 0 { "Item" } else { "Changed" };
        assert_eq!(scene.update(|ui| declare(ui, middle))?.updated, 1);
        assert!(scene.needs_paint());
        scene.clear_paint_invalidation();
    }
    let total = region.change();
    report("Change one borrowed label", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));

    let id = scene.roots()[0].clone();
    assert!(scene.invalidate_paint(&id));
    scene.clear_paint_invalidation();
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        assert!(scene.invalidate_paint(&id));
        assert!(scene.needs_paint());
        scene.clear_paint_invalidation();
        assert!(scene.take_paint_invalidation().is_empty());
    }
    let total = region.change();
    report("Mark, check and clear one widget", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn shifted_rows(keys: &[String], samples: usize) -> Result<(), zest_core::ReconcileError> {
    let mut scene = Scene::default();
    let declare = |ui: &mut zest_core::Ui, offset: usize| {
        ui.container_ref("list", |ui| {
            for key in &keys[offset..offset + keys.len() - 1] {
                ui.container_ref(key, |ui| {
                    black_box(ui.button_ref("select", key));
                });
            }
        });
    };
    scene.update(|ui| declare(ui, 0))?;
    scene.update(|ui| declare(ui, 1))?;
    let mut total = Stats::default();
    let mut commits = Stats::default();
    for n in 0..samples {
        let region = Region::new(ALLOCATOR);
        let mut ui = scene.begin_update();
        declare(&mut ui, n % 2);
        let delta = region.change();
        // Only the incoming row and button need a key, path and identity.
        assert!(delta.allocations <= 6);
        assert_eq!(delta.reallocations, 0);
        total.allocations += delta.allocations;
        total.bytes_allocated += delta.bytes_allocated;
        let commit = Region::new(ALLOCATOR);
        let stats = scene.commit(ui)?;
        let delta = commit.change();
        commits.allocations += delta.allocations;
        commits.reallocations += delta.reallocations;
        commits.bytes_allocated += delta.bytes_allocated;
        assert_eq!((stats.created, stats.removed), (2, 2));
    }
    report("Declare rows shifted by one", total, samples);
    report("Commit rows shifted by one", commits, samples);
    // Validation, removals and the entering button label have fixed costs.
    // Allow occasional hash table growth without a vector per retained row.
    assert!(commits.allocations + commits.reallocations <= 6 * samples);
    Ok(())
}

fn projection(keys: &[String], samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    use zest_core::geometry::{Point, Size};
    use zest_layout::{LayoutTree, Length, Style};
    let mut scene = Scene::default();
    scene.update(|ui| {
        ui.container_ref("list", |ui| {
            for key in keys {
                ui.button_ref(key, "Row");
            }
        });
    })?;
    let root = &scene.roots()[0];
    let mut tree = LayoutTree::default();
    let mut previous = None;
    let mut pass = |step: usize| -> Result<(), zest_layout::LayoutError> {
        let offset = (step % 101) as f64 * 1.25;
        tree.sync(&scene, |id| {
            let list = id == root;
            Style {
                width: Length::Px(240.),
                height: Length::Px(if list { 120. } else { 24. }),
                shrink: 0.,
                clip_children: true,
                clip_radius: if list { 10. } else { 3. },
                scroll_offset: Point::new(0., if list { offset } else { 0. }),
                ..Style::default()
            }
        })?;
        let frame = tree.compute(Size::new(300., 200.))?;
        assert_eq!(frame.snapshot.boxes()[1].bounds.origin.y, -offset);
        assert_eq!(frame.snapshot.boxes()[1].rounded_clips.len(), 2);
        assert!(frame.snapshot.scrollable_boxes().map(|b| &b.id).eq([root]));
        assert_eq!(frame.stats.performed, step == 0);
        assert!(
            frame
                .snapshot
                .hit_test(Point::new(12., 12.), |id| id != root)
                .is_some()
        );
        black_box(previous.replace(frame.snapshot));
        Ok(())
    };
    for i in 0..8 {
        pass(i)?;
    }
    let region = Region::new(ALLOCATOR);
    for i in 8..8 + samples {
        pass(i)?;
    }
    let total = region.change();
    report("Scroll with rounded clips", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn pointer_motion(samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill();
    let frame = ctx.frame(FrameInput::new(380., 200.), |ui| {
        for i in 0..64 {
            ui.push_id(i, |ui| {
                let port = Panel::column()
                    .width(240.)
                    .height(140.)
                    .absolute(i as f64, 0.)
                    .scroll();
                ui.panel(port, |ui| {
                    ui.panel(Panel::column().width(500.).height(300.), |_| {});
                });
            });
        }
    })?;
    assert_eq!(frame.layout.scrollable_boxes().count(), 64);
    let mut motion = || {
        for p in [
            Point::new(160., 64.),
            Point::new(230., 64.),
            Point::new(300., 64.),
            Point::new(128., 131.),
            Point::new(370., 158.),
        ] {
            black_box(ctx.handle_event(Event::Move(p)));
        }
    };
    motion();
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        motion();
    }
    let total = region.change();
    report("Pointer over 64 overlapping scroll areas", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn virtual_rows(labels: &[String], samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut list =
        ListLayout::dynamic(std::iter::repeat_n(28., 100_000)).ok_or("invalid row heights")?;
    let mut ctx = Context::new();
    list.scroll_to(50_000);
    let mut previous = None;
    let mut draw = || -> Result<(), UiError> {
        for index in [2, 3, 94_000, 99_999] {
            list.pin(index);
        }
        let mut mounted = 0;
        let frame = ctx.frame(FrameInput::new(440., 760.), |ui| {
            let range = list.show_keyed_ref(
                ui,
                "records",
                644.,
                |index| index,
                |ui, _, key| {
                    mounted += 1;
                    ui.add_keyed_ref("title", Label::borrowed(&labels[key % labels.len()]));
                },
            );
            assert_eq!(range.rows, 49_998..50_025);
        })?;
        assert_eq!(mounted, 31);
        assert!(frame.layout.boxes().len() < 75);
        assert!(frame.stats.textures > 0);
        drop(black_box(previous.replace(frame)));
        Ok(())
    };
    for _ in 0..8 {
        draw()?;
    }
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        draw()?;
    }
    let total = region.change();
    report("Virtual list with pinned rows", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn text_measurements(samples: usize) -> Result<(), zest_text::raster::RasterError> {
    use zest_text::raster::{MeasureWidth, Rasterizer, ShapeOptions};

    let mut raster = Rasterizer::new();
    raster.register_font(include_bytes!("../../../assets/fonts/NotoSans.ttf").to_vec())?;
    let shape = raster.shape(
        &"Dashboard · Отчёт · 12345\n".repeat(256),
        &["Noto Sans"],
        ShapeOptions::default(),
    )?;
    let measure = || {
        for width in [
            MeasureWidth::MinContent,
            MeasureWidth::MaxContent,
            MeasureWidth::Definite(350.0),
            MeasureWidth::Definite(480.0),
        ] {
            black_box(shape.measure(black_box(width))?);
        }
        Ok::<_, zest_text::raster::RasterError>(())
    };
    measure()?;
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        measure()?;
    }
    let total = region.change();
    report("Repeated text measurements", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn row_heights(samples: usize) -> Result<(), &'static str> {
    let mut list =
        ListLayout::dynamic(std::iter::repeat_n(25., 100_000)).ok_or("invalid row heights")?;
    let region = Region::new(ALLOCATOR);
    for step in 0..samples {
        let row = (step * 1_537) % list.len();
        assert!(list.set_row_height(row, 72.));
        let y = list.position(row);
        assert_eq!(list.index_at(y), Some(row));
        assert!(list.range(y, 250.).rows.contains(&row));
        assert!(list.set_row_height(row, 25.));
    }
    let total = region.change();
    report("Resize and locate a virtual row", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn commands(samples: usize) -> Result<(), zest_paint::PaintError> {
    use zest_paint::{DisplayList, Painter, Quad};
    let draw = |p: &mut Painter<'_>| {
        for i in 0..10_000 {
            p.quad(Quad {
                bounds: Rect::from_xywh((i % 100) as f64, (i / 100) as f64, 1., 1.),
                color: [0.3, 0.5, 0.7, 1.],
            })?;
        }
        Ok(())
    };
    let mut list = DisplayList::build(draw)?;
    let region = Region::new(ALLOCATOR);
    for _ in 0..samples {
        list.rebuild(draw)?;
        assert_eq!(black_box(&list).len(), 10_000);
    }
    let total = region.change();
    report("Display list (10000 quads)", total, samples);
    assert_eq!((total.allocations, total.reallocations), (0, 0));
    Ok(())
}

fn frames(case: Case, keys: &[String], samples: usize) -> Result<(), Box<dyn std::error::Error>> {
    let mut ctx = Context::new();
    ctx.root = Panel::column().fill().gap(0.);
    let input = if matches!(case, Case::ClippedButtons | Case::ClippedBorrowedButtons) {
        ctx.root = ctx.root.scroll();
        FrameInput::new(430., 530.)
    } else {
        FrameInput::new(430., 16_384.)
    };
    let images = if matches!(case, Case::Images) {
        (0..keys.len())
            .map(|i| ImageData::from_rgba8(1, 1, [i as u8, 50, 70, 255]))
            .collect::<Result<Vec<_>, _>>()?
    } else {
        Vec::new()
    };
    let mut total = Stats::default();
    let mut previous = None;
    const WARMUP: usize = 8;
    for pass in 0..WARMUP + samples {
        let region = Region::new(ALLOCATOR);
        let frame = ctx.frame(input, |ui| {
            for (i, key) in keys.iter().enumerate() {
                match case {
                    Case::Labels => {
                        ui.add_keyed_ref(key, Label::new("Filtered records"));
                    }
                    Case::Buttons | Case::ClippedButtons => {
                        ui.add_keyed_ref(key, Button::new("Show details"));
                    }
                    Case::BorrowedLabels => {
                        ui.add_keyed_ref(key, Label::borrowed("Filtered records"));
                    }
                    Case::Images => {
                        ui.add_keyed_ref(key, Image::new(&images[i]).size(16., 16.));
                    }
                    Case::DistinctLabels => {
                        ui.add_keyed_ref(key, Label::borrowed(key));
                    }
                    Case::BorrowedButtons | Case::ClippedBorrowedButtons => {
                        ui.add_keyed_ref(key, Button::borrowed("Show details"));
                    }
                    Case::BorrowedCheckboxes => {
                        ui.push_id_ref(key, |ui| {
                            let mut state = CheckState::from_counts(i % 3, 2);
                            ui.checkbox_state(&mut state, "Include row");
                        });
                    }
                    Case::Panels | Case::AutoPanels => {
                        let panel = Panel::row()
                            .height(28.)
                            .background(ui.theme().colors.surface);
                        if matches!(case, Case::Panels) {
                            ui.panel_with_ref(key, panel, |_, _| {});
                        } else {
                            ui.push_id_ref(key, |ui| ui.panel(panel, |_| {}));
                        }
                    }
                }
            }
        })?;
        let delta = region.change();
        if pass >= WARMUP {
            total.allocations += delta.allocations;
            total.reallocations += delta.reallocations;
            total.bytes_allocated += delta.bytes_allocated;
            assert_eq!(frame.layout.boxes().len(), keys.len() + 1);
            assert_eq!(frame.stats.scene, UpdateStats::default());
            assert!(!frame.stats.layout.performed);
            assert_eq!((frame.stats.shaped, frame.stats.rasterized), (0, 0));
            if matches!(case, Case::DistinctLabels | Case::Images) {
                assert_eq!(frame.stats.textures, keys.len());
            }
            if matches!(case, Case::ClippedButtons | Case::ClippedBorrowedButtons) {
                assert!((1..keys.len()).contains(&frame.stats.primitives));
            }
        }
        // A renderer can still be presenting the previous frame while this
        // one is declared. Destroy the old frame outside the measured region.
        let release = Region::new(ALLOCATOR);
        drop(black_box(previous.replace(frame)));
        let released = release.change();
        assert_eq!((released.allocations, released.reallocations), (0, 0));
    }
    report(&format!("{case:?}"), total, samples);
    if matches!(
        case,
        Case::BorrowedLabels
            | Case::DistinctLabels
            | Case::Images
            | Case::BorrowedButtons
            | Case::ClippedBorrowedButtons
            | Case::Panels
    ) || (matches!(case, Case::AutoPanels | Case::BorrowedCheckboxes)
        && file!().len() + 22 <= 128)
    {
        assert_eq!((total.allocations, total.reallocations), (0, 0));
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let smoke = std::env::args().any(|arg| matches!(arg.as_str(), "--smoke" | "--test"));
    let samples = if smoke { 4 } else { 72 };
    let keys: Vec<_> = (0..256).map(|index| format!("slot-{index}")).collect();
    println!("Mean per pass, {} controls, {samples} samples", keys.len());
    declarations(&keys, samples)?;
    shifted_rows(&keys, samples)?;
    commands(samples)?;
    projection(&keys, samples)?;
    pointer_motion(samples)?;
    text_measurements(samples)?;
    row_heights(samples)?;
    virtual_rows(&keys, samples)?;
    for case in [
        Case::Labels,
        Case::BorrowedLabels,
        Case::DistinctLabels,
        Case::Images,
        Case::Buttons,
        Case::BorrowedButtons,
        Case::BorrowedCheckboxes,
        Case::ClippedBorrowedButtons,
        Case::Panels,
        Case::AutoPanels,
        Case::ClippedButtons,
    ] {
        frames(case, &keys, samples)?;
    }
    Ok(())
}
