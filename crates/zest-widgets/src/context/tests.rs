use super::*;
use std::{cell::Cell, rc::Rc};
use zest_paint::Layer;

fn render(
    ctx: &mut Context,
    label: &str,
    calls: Rc<Cell<usize>>,
    fail: bool,
) -> Result<Frame, UiError> {
    ctx.frame(FrameInput::new(420., 240.), |ui| {
        let caption = ui.add_keyed_ref("caption", Label::new(label));
        ui.set_layer(&caption.id, Layer::opacity(0.7));
        let style = Style {
            width: Length::Px(100.),
            height: Length::Px(40.),
            ..Default::default()
        };
        ui.canvas("one-shot callback", style, false, move |_, _| {
            calls.set(calls.get() + 1);
            if fail {
                Err(PaintError::InvalidLayer)
            } else {
                Ok(())
            }
        });
    })
}

#[test]
fn recycled_frame_maps_are_empty_and_do_not_extend_callbacks_or_mutate_frames() {
    let calls = Rc::new(Cell::new(0));
    let mut ctx = Context::new();
    let first = render(&mut ctx, "First", calls.clone(), false).unwrap();
    let display = first.display_list.as_ref().clone();
    let image = first.display_list.images()[0].id;
    let pixels = first.texture(image).unwrap().rgba8().to_vec();
    assert_eq!(Rc::strong_count(&calls), 1);
    let nodes = ctx.buffers.as_ref().unwrap().nodes.capacity();
    let layers = ctx.buffers.as_ref().unwrap().layers.capacity();
    assert!(nodes >= 3 && layers > 0);
    for label in ["Second", "Third", "Fourth"] {
        let frame = render(&mut ctx, label, calls.clone(), false).unwrap();
        assert_eq!(frame.stats.textures, 1);
        assert_eq!(Rc::strong_count(&calls), 1);
        let scratch = ctx.buffers.as_ref().unwrap();
        assert!(scratch.nodes.is_empty() && scratch.layers.is_empty());
        assert!(scratch.images.is_empty() && scratch.animations.is_empty());
        assert!(scratch.paragraphs.is_empty() && scratch.paragraphs.capacity() > 0);
        assert_eq!(scratch.nodes.capacity(), nodes);
        assert_eq!(scratch.layers.capacity(), layers);
    }
    assert_eq!(calls.get(), 4);
    let empty = ctx.frame(FrameInput::new(420., 240.), |_| {}).unwrap();
    assert_eq!(empty.stats.textures, 0);
    assert!(ctx.paragraphs.is_empty());
    ctx.trim_memory();
    assert!(ctx.buffers.is_none());
    assert_eq!(ctx.paragraphs.capacity(), 0);
    assert_eq!(first.display_list.as_ref(), &display);
    assert_eq!(first.texture(image).unwrap().rgba8(), pixels);
}

#[test]
fn failed_paint_drops_captures_and_keeps_the_last_successful_paragraph() {
    let calls = Rc::new(Cell::new(0));
    let mut ctx = Context::new();
    let frame = render(&mut ctx, "Original", calls.clone(), false).unwrap();
    let id = &frame.layout.boxes()[1].id;
    assert_eq!(ctx.displayed_label(id), Some("Original"));
    assert!(matches!(
        render(&mut ctx, "Not painted", calls.clone(), true),
        Err(UiError::Paint(PaintError::InvalidLayer))
    ));
    assert_eq!(Rc::strong_count(&calls), 1);
    assert_eq!(ctx.displayed_label(id), Some("Original"));
    render(&mut ctx, "Recovered", calls.clone(), false).unwrap();
    assert_eq!(ctx.displayed_label(id), Some("Recovered"));
    assert_eq!(calls.get(), 3);
    assert_eq!(Rc::strong_count(&calls), 1);
}
