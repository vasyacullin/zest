use crate::{
    input::{Input, scrollbar},
    motion::Motion,
    text::Positioned,
    ui::{Build, Node, Visual},
    *,
};
use std::{collections::HashMap, time::Duration};
use zest_core::{Scene, semantics::SemanticRole as Role};
use zest_layout::{LayoutBox, LayoutSnapshot};
use zest_paint::{DisplayList, Line, PaintError, Painter, Quad, RoundedRect};

type Bounds = Rect<Logical>;
type Result<T> = std::result::Result<T, PaintError>;

fn inset(rect: Bounds, amount: f64) -> Bounds {
    Bounds::from_xywh(
        rect.origin.x + amount,
        rect.origin.y + amount,
        rect.size.width - 2.0 * amount,
        rect.size.height - 2.0 * amount,
    )
}

fn rect(
    p: &mut Painter<'_>,
    bounds: Bounds,
    color: Color,
    radius: f32,
    stroke: f32,
    border: Color,
) -> Result<()> {
    if bounds.is_empty() {
        return Ok(());
    }
    if radius == 0.0 && stroke == 0.0 {
        p.quad(Quad {
            bounds,
            color: color.linear(),
        })
    } else {
        p.rounded_rect(
            RoundedRect::new(bounds, radius, color.linear()).border(stroke, border.linear()),
        )
    }
}
fn fill(p: &mut Painter<'_>, bounds: Bounds, color: Color, radius: f32) -> Result<()> {
    rect(p, bounds, color, radius, 0.0, Color::TRANSPARENT)
}

fn toggle(
    p: &mut Painter<'_>,
    role: Role,
    b: Bounds,
    colors: Palette,
    t: f32,
    enabled: bool,
) -> Result<()> {
    let x = b.origin.x + 4.0;
    let y = b.origin.y + b.size.height * 0.5;
    let accent = if enabled {
        colors.accent
    } else {
        colors.control
    };
    let border = colors.control.mix(accent, t);
    let line = |p: &mut Painter<'_>, a: (f64, f64), b: (f64, f64), color: Color| {
        p.line(Line::new(
            Point::new(x + a.0, y + a.1),
            Point::new(x + b.0, y + b.1),
            2.0,
            color.linear(),
        ))
    };
    match role {
        Role::Switch => {
            let track = Bounds::from_xywh(x, y - 11.0, 38.0, 22.0);
            fill(p, track, border, 11.0)?;
            p.circle(
                Point::new(x + 11.0 + 16.0 * f64::from(t), y),
                8.0,
                colors.on_accent.linear(),
            )
        }
        Role::Radio => {
            rect(
                p,
                Bounds::from_xywh(x, y - 9.5, 19.0, 19.0),
                colors.surface,
                10.0,
                1.8,
                border,
            )?;
            if t > 0.0 {
                p.circle(Point::new(x + 9.5, y), 5.5 * t, accent.linear())?;
            }
            Ok(())
        }
        Role::Disclosure => {
            let t = f64::from(t);
            let tip = (12.0 - 3.0 * t, 3.0 * t);
            line(p, (7.0 - 3.0 * t, -5.0 + 3.0 * t), tip, colors.muted)?;
            line(p, tip, (7.0 + 7.0 * t, 5.0 - 7.0 * t), colors.muted)
        }
        _ => {
            rect(
                p,
                Bounds::from_xywh(x, y - 9.5, 19.0, 19.0),
                colors.surface.mix(accent, t),
                5.0,
                1.5,
                border,
            )?;
            if t > 0.0 {
                let mark = colors.on_accent.alpha((255.0 * t) as u8);
                line(p, (4.7, 0.0), (8.0, 3.2), mark)?;
                line(p, (8.0, 3.2), (14.3, -3.7), mark)?;
            }
            Ok(())
        }
    }
}

fn control(
    p: &mut Painter<'_>,
    info: CanvasInfo,
    id: &WidgetId,
    node: &Node,
    t: f32,
) -> Result<Color> {
    let CanvasInfo {
        state,
        bounds: b,
        theme,
        ..
    } = info;
    let c = theme.colors;
    let enabled = state.enabled();
    let accent = if enabled { c.accent } else { c.control };
    let active = state.pressed();
    let mut ink = if enabled { c.text } else { c.muted };
    let intensity = if active { 0.18 } else { 0.08 * t };
    match &node.visual {
        Visual::Panel {
            blur,
            gradient,
            background,
            border,
            width,
            radius,
            ..
        } => {
            let color =
                if id.role() == Role::MenuItem && enabled && (state.focused() || state.hovered()) {
                    c.selection
                } else {
                    *background
                };
            if *blur != 0. {
                p.backdrop_blur(b, *radius, *blur)?;
            }
            if let Some((top, bottom)) = gradient {
                p.gradient(
                    zest_paint::LinearGradient::vertical(b, top.linear(), bottom.linear())
                        .radius(*radius),
                )?;
                rect(p, b, Color::TRANSPARENT, *radius, *width, *border)?;
            } else {
                rect(p, b, color, *radius, *width, *border)?;
            }
            if enabled && id.role().focusable() && intensity > 0.0 {
                fill(p, b, c.accent.alpha((255.0 * intensity) as u8), *radius)?;
            }
        }
        Visual::Label => {}
        Visual::ComboBox(open) => {
            let border = if *open {
                c.accent
            } else {
                c.control.mix(c.accent, t)
            };
            rect(
                p,
                b,
                if enabled { c.surface } else { c.raised },
                theme.radius,
                1.0,
                border,
            )?;
            let x = b.origin.x + b.size.width - 19.0;
            let y = b.origin.y + b.size.height * 0.5;
            let d = if *open { -2.2 } else { 2.2 };
            for sign in [-1.0, 1.0] {
                p.line(Line::new(
                    Point::new(x + sign * 4.5, y - d),
                    Point::new(x, y + d),
                    1.8,
                    ink.linear(),
                ))?;
            }
        }
        Visual::Separator(color) => fill(p, b, *color, 0.0)?,
        Visual::Button(kind, selected, icon, _) => {
            let (fill, edge, foreground) = match kind {
                ButtonStyle::Primary => (c.accent, Color::TRANSPARENT, c.on_accent),
                ButtonStyle::Secondary => (c.surface, c.border, c.text),
                ButtonStyle::Danger => (c.danger, Color::TRANSPARENT, c.surface),
                ButtonStyle::Quiet => (Color::TRANSPARENT, Color::TRANSPARENT, c.text),
                ButtonStyle::Selectable if *selected => (c.selection, Color::TRANSPARENT, c.accent),
                ButtonStyle::Selectable => (Color::TRANSPARENT, Color::TRANSPARENT, c.muted),
            };
            let fill = theme.components.button_background.unwrap_or(fill);
            let foreground = theme.components.button_text.unwrap_or(foreground);
            let (bg, border) = if enabled {
                ink = foreground;
                let bg = if fill == Color::TRANSPARENT {
                    c.accent.alpha((255.0 * intensity) as u8)
                } else {
                    fill.mix(foreground, intensity)
                };
                (bg, edge)
            } else {
                (c.raised, c.border)
            };
            rect(
                p,
                b,
                bg,
                theme.radius,
                if border == Color::TRANSPARENT {
                    0.0
                } else {
                    1.0
                },
                border,
            )?;
            if let Some(icon) = icon {
                icon(
                    p,
                    Bounds::from_xywh(
                        b.origin.x
                            + if node.text.is_none() {
                                (b.size.width - 18.) * 0.5
                            } else {
                                13.
                            },
                        b.origin.y + b.size.height * 0.5 - 9.0,
                        18.0,
                        18.0,
                    ),
                    ink,
                )?;
            }
        }
        Visual::Toggle(_) => {
            if state.hovered() || active {
                fill(
                    p,
                    b,
                    c.accent.alpha(if active { 34 } else { 16 }),
                    theme.radius,
                )?;
            }
            toggle(p, id.role(), b, c, t, enabled)?;
        }
        Visual::Progress(fraction) => {
            let r = b.size.height as f32 * 0.5;
            fill(p, b, c.raised, r)?;
            fill(
                p,
                Bounds::from_xywh(
                    b.origin.x,
                    b.origin.y,
                    b.size.width * f64::from(*fraction),
                    b.size.height,
                ),
                accent,
                r,
            )?;
        }
        Visual::Slider {
            fraction,
            value,
            paint,
        } => {
            let slider = SliderInfo {
                canvas: info,
                value: *value,
                fraction: *fraction,
            };
            if let Some(draw) = paint {
                draw(p, slider)?;
            } else {
                let mut track = slider.track(5.);
                fill(p, track, c.border, 2.5)?;
                track.size.width *= f64::from(*fraction);
                fill(p, track, accent, 2.5)?;
                let r = if active { 9.0 } else { 7.5 + t };
                let center = slider.thumb();
                p.circle(center, r + 1.0, c.surface.linear())?;
                p.circle(center, r, accent.linear())?;
                p.circle(center, 3.0, c.on_accent.linear())?;
            }
        }
        Visual::Editor(_) => {
            let (line, width) = if state.focused() {
                (c.focus, 2.0)
            } else {
                (c.control.mix(c.accent, t), 1.0)
            };
            rect(
                p,
                b,
                if enabled { c.surface } else { c.raised },
                theme.radius,
                width,
                line,
            )?;
        }
        Visual::Image(picture) => picture.paint(p, b)?,
        Visual::Canvas(draw) => draw(p, info)?,
    }
    Ok(ink)
}

fn text(
    p: &mut Painter<'_>,
    text: &Positioned,
    node: &Node,
    ink: Color,
    focused: bool,
) -> Result<()> {
    let origin = text.origin;
    let scale = f64::from(text.paragraph.scale());
    let colors = node.theme.colors;
    let edit = text.editor.as_ref().filter(|_| focused);
    let color = node.text.as_ref().and_then(|r| r.color).unwrap_or(ink);
    p.with_clip(text.clip, |p| {
        if let Some(e) = edit {
            for r in &e.highlights {
                fill(
                    p,
                    Bounds::from_xywh(origin.x + r.x, origin.y + r.y, r.width, r.height),
                    colors.accent.alpha(62),
                    0.0,
                )?;
            }
        }
        crate::text::paint_tiles(p, &text.tiles, origin, scale, color)?;
        if let Visual::Editor(e) = &node.visual
            && let Some(syntax) = &e.syntax
        {
            for (r, tint) in &syntax.ranges {
                let sel = zest_text::Selection {
                    anchor: r.start,
                    head: r.end,
                };
                if let Ok(rects) = text.paragraph.selection_rects(sel) {
                    for r in rects {
                        let rect =
                            Bounds::from_xywh(origin.x + r.x, origin.y + r.y, r.width, r.height);
                        if let Some(clip) = rect.intersection(&text.clip) {
                            p.with_clip(clip, |p| {
                                crate::text::paint_tiles(p, &text.tiles, origin, scale, *tint)
                            })?;
                        }
                    }
                }
            }
        }
        if let Some(e) = edit {
            for r in &e.underlines {
                fill(
                    p,
                    Bounds::from_xywh(
                        origin.x + r.x,
                        origin.y + r.y + r.height - 1.5,
                        r.width,
                        1.5,
                    ),
                    colors.accent,
                    0.0,
                )?;
            }
            if let Some(r) = e.caret {
                fill(
                    p,
                    Bounds::from_xywh(origin.x + r.x, origin.y + r.y, r.width.max(1.0), r.height),
                    colors.text,
                    0.0,
                )?;
            }
        }
        Ok(())
    })
}

pub(crate) struct Paint<'a> {
    pub scene: &'a Scene,
    pub layout: &'a LayoutSnapshot,
    pub paragraphs: &'a HashMap<WidgetId, Positioned>,
    pub motion: &'a mut HashMap<WidgetId, Motion>,
    pub input: &'a Input,
    pub frame: FrameInput,
    pub theme: Theme,
}

impl Paint<'_> {
    pub fn draw(
        self,
        build: &mut Build,
        mut trace: Option<&mut devtools::PaintRanges>,
    ) -> Result<DisplayList> {
        let mut animating = false;
        self.motion.retain(|id, _| build.nodes.contains_key(id));
        let list = DisplayList::build(|p| {
            let size = self.layout.viewport();
            fill(
                p,
                Bounds::from_xywh(0.0, 0.0, size.width, size.height),
                self.theme.colors.background,
                0.0,
            )?;
            // Paint thumbs over their children and underneath later overlays.
            let mut scrolls: Vec<&LayoutBox> = Vec::new();
            let finish = |p: &mut Painter<'_>,
                          node: &LayoutBox,
                          trace: Option<&mut devtools::PaintRanges>|
             -> Result<()> {
                let start = p.primitive_count();
                let Some(clip) = node.local_visible_bounds() else {
                    return Ok(());
                };
                p.set_transform(node.transform)?;
                for axis in [Axis::Row, Axis::Column] {
                    if let Some(bar) = scrollbar(node, axis) {
                        p.with_screen_clips(clip, node.clip, &node.rounded_clips, |p| {
                            draw_scrollbar(p, node, bar, self.input, build.nodes[&node.id].theme)
                        })?;
                    }
                }
                p.set_transform(Affine::IDENTITY)?;
                if let Some(ranges) = trace
                    && let Some(pair) = ranges.get_mut(&node.id)
                {
                    pair[1] = start..p.primitive_count();
                }
                Ok(())
            };
            for layout in self.layout.boxes() {
                while let Some(&parent) = scrolls.last() {
                    if layout.id.is_descendant_of(&parent.id) {
                        break;
                    }
                    scrolls.pop();
                    finish(p, parent, trace.as_deref_mut())?;
                }
                let start = p.primitive_count();
                let id = &layout.id;
                let node = &build.nodes[id];
                let transformed = layout.transform != Affine::IDENTITY;
                if transformed {
                    p.set_transform(layout.transform)?;
                }
                // The shadow can still be visible after its panel scrolled
                // out. Only ancestors clip it, never the panel's own border.
                let shadow = match &node.visual {
                    Visual::Panel {
                        shadow: Some(s),
                        radius,
                        ..
                    } => Some((*radius, *s)),
                    Visual::Button(_, _, _, Some(s)) => Some((node.theme.radius, *s)),
                    _ => None,
                };
                if let Some((radius, shadow)) = shadow
                    && !layout.bounds.is_empty()
                {
                    p.with_screen_clips(
                        layout.local_clip(),
                        layout.clip,
                        layout.ancestor_clips(),
                        |p| p.shadow(layout.bounds, radius, shadow),
                    )?;
                }
                let Some(clip) = layout.local_visible_bounds() else {
                    if transformed {
                        p.set_transform(Affine::IDENTITY)?;
                    }
                    continue;
                };
                if layout.scroll.max_offset.x > 0.0 || layout.scroll.max_offset.y > 0.0 {
                    scrolls.push(layout);
                }
                let state = self.scene.state(id).expect("current scene");
                let t = if id.role().focusable() {
                    let target = match node.visual {
                        Visual::Toggle(on) => on,
                        _ => state.hovered(),
                    };
                    let target = if target { 1.0 } else { 0.0 };
                    let (progress, pending) = self
                        .motion
                        .entry(id.clone())
                        .or_insert_with(|| Motion::at(target))
                        .update(
                            self.frame.time,
                            target,
                            Transition::smooth(node.theme.transition),
                        );
                    animating |= pending;
                    progress
                } else {
                    0.0
                };
                let info = CanvasInfo {
                    bounds: layout.bounds,
                    clip,
                    state,
                    theme: node.theme,
                    scale: self.frame.scale,
                };
                p.with_screen_clips(clip, layout.clip, layout.ancestor_clips(), |p| {
                    let color = control(p, info, id, node, t)?;
                    if let Some(run) = self.paragraphs.get(id) {
                        if let Visual::Editor(e) = &node.visual
                            && let Some(syntax) = &e.syntax
                        {
                            syntax.gutter(p, run, layout.bounds, node.theme.colors.muted)?;
                        }
                        text(p, run, node, color, state.focused())?;
                    }
                    if self.input.keyboard_focus && state.focused() && id.role() != Role::TextField
                    {
                        let c = node.theme.colors;
                        rect(
                            p,
                            inset(layout.bounds, 1.0),
                            Color::TRANSPARENT,
                            node.theme.radius,
                            3.5,
                            c.surface,
                        )?;
                        rect(
                            p,
                            inset(layout.bounds, 1.5),
                            Color::TRANSPARENT,
                            node.theme.radius,
                            2.0,
                            c.focus,
                        )?;
                    }
                    Ok(())
                })?;
                if transformed {
                    p.set_transform(Affine::IDENTITY)?;
                }
                if let Some(ranges) = trace.as_deref_mut() {
                    ranges.insert(id.clone(), [start..p.primitive_count(), 0..0]);
                }
            }
            for node in scrolls.into_iter().rev() {
                finish(p, node, trace.as_deref_mut())?;
            }
            for &(b, color) in &build.highlights {
                if !b.is_empty() {
                    rect(p, b, color.alpha(24), 0., 2., color)?;
                }
            }
            if let Some(id) = &build.outline
                && let Some(node) = self.layout.path_to_root(id).next()
                && let Some(clip) = node.local_visible_bounds()
            {
                let color = Color::rgb(0x00a1ff);
                p.set_transform(node.transform)?;
                p.with_screen_clips(clip, node.clip, &node.rounded_clips, |p| {
                    rect(p, node.bounds, color.alpha(24), 0., 2., color)
                })?;
                p.set_transform(Affine::IDENTITY)?;
            }
            Ok(())
        })?;
        if animating {
            build.request(Duration::from_millis(8));
        }
        Ok(list)
    }
}

fn draw_scrollbar(
    p: &mut Painter<'_>,
    node: &LayoutBox,
    bar: zest_layout::ScrollbarGeometry,
    input: &Input,
    theme: Theme,
) -> Result<()> {
    let hovered = input
        .bar
        .as_ref()
        .is_some_and(|(id, axis)| id == &node.id && *axis == bar.axis());
    let thumb = bar.thumb();
    let x = if hovered { 2.0 } else { 3.5 };
    fill(
        p,
        match bar.axis() {
            Axis::Column => Bounds::from_xywh(
                thumb.origin.x + x,
                thumb.origin.y,
                thumb.size.width - 2.0 * x,
                thumb.size.height,
            ),
            Axis::Row => Bounds::from_xywh(
                thumb.origin.x,
                thumb.origin.y + x,
                thumb.size.width,
                thumb.size.height - 2.0 * x,
            ),
        },
        if hovered {
            theme.colors.accent
        } else {
            theme.colors.control.alpha(170)
        },
        5.0,
    )
}
