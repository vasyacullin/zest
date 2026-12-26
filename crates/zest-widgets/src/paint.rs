mod macos;

use crate::{
    input::{Input, scrollbar},
    motion::Motion,
    text::Positioned,
    ui::{Build, Node, PanelFill, Visual},
    *,
};
use smallvec::SmallVec;
use std::{collections::HashMap, sync::Arc, time::Duration};
use zest_core::{Scene, semantics::SemanticRole as Role};
use zest_layout::{LayoutBox, LayoutSnapshot};
use zest_paint::{DisplayList, Line, PaintError, Painter, Quad, RoundedClip, RoundedRect};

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
    info: CanvasInfo,
    role: Role,
    value: CheckState,
    t: f32,
) -> Result<()> {
    let b = info.bounds;
    let colors = info.theme.colors;
    let enabled = info.state.enabled();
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
                if value == CheckState::Mixed {
                    return line(p, (4.7, 0.0), (14.3, 0.0), mark);
                }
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
            fill: background,
            border,
            width,
            radius,
            ..
        } => {
            if *blur != 0. {
                p.backdrop_blur(b, *radius, *blur)?;
            }
            let color = match background {
                PanelFill::Solid(color) => {
                    if id.role() == Role::MenuItem
                        && enabled
                        && (state.focused() || state.hovered())
                    {
                        c.selection
                    } else {
                        *color
                    }
                }
                PanelFill::Vertical(top, bottom) => {
                    p.gradient(
                        zest_paint::LinearGradient::vertical(b, top.linear(), bottom.linear())
                            .radius(*radius),
                    )?;
                    Color::TRANSPARENT
                }
                PanelFill::Gradient(gradient) => {
                    p.fill_gradient(b, *radius, gradient)?;
                    Color::TRANSPARENT
                }
            };
            rect(p, b, color, *radius, *width, *border)?;
            if enabled && id.role().focusable() && intensity > 0.0 {
                fill(p, b, c.accent.alpha((255.0 * intensity) as u8), *radius)?;
            }
        }
        Visual::Label => {}
        Visual::ComboBox(open) if theme.is_macos() => macos::combo(p, info, *open)?,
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
            if theme.is_macos() {
                ink = macos::button(p, info, *kind, *selected, t)?;
            } else {
                let (fill, edge, foreground) = match kind {
                    ButtonStyle::Primary => (c.accent, Color::TRANSPARENT, c.on_accent),
                    ButtonStyle::Secondary => (c.surface, c.border, c.text),
                    ButtonStyle::Danger => (c.danger, Color::TRANSPARENT, c.surface),
                    ButtonStyle::Quiet => (Color::TRANSPARENT, Color::TRANSPARENT, c.text),
                    ButtonStyle::Selectable if *selected => {
                        (c.selection, Color::TRANSPARENT, c.accent)
                    }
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
            }
            if let Some(icon) = icon {
                icon(
                    p,
                    Bounds::from_xywh(
                        b.origin.x
                            + if node.text.is_none() {
                                (b.size.width - 18.) * 0.5
                            } else if theme.is_macos() {
                                9.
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
        Visual::Segment(selected) => {
            let radius = (theme.radius - 1.).max(0.);
            if *selected {
                let bg = if theme.is_macos() {
                    macos::face(theme).mix(c.text, intensity)
                } else if active || !enabled {
                    c.raised
                } else {
                    c.surface
                };
                rect(p, b, bg, radius, 0.7, c.border)?;
            } else {
                fill(p, b, c.text.alpha((intensity * 255.) as u8), radius)?;
            }
        }
        Visual::Toggle(value) if theme.is_macos() && id.role() != Role::Disclosure => {
            macos::toggle(p, info, id.role(), *value, t)?;
        }
        Visual::Toggle(value) => {
            if state.hovered() || active {
                fill(
                    p,
                    b,
                    c.accent.alpha(if active { 34 } else { 16 }),
                    theme.radius,
                )?;
            }
            toggle(p, info, id.role(), *value, t)?;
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
            } else if theme.is_macos() {
                macos::slider(p, slider, t)?;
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
        Visual::Editor(editor) => {
            if theme.is_macos() {
                macos::editor(p, info, editor.search, t)?;
            } else {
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
            if editor.search {
                let x = b.origin.x + 12.;
                let y = b.origin.y + b.size.height * 0.5 - 1.;
                rect(
                    p,
                    Bounds::from_xywh(x - 5., y - 5., 10., 10.),
                    Color::TRANSPARENT,
                    5.,
                    1.5,
                    c.muted,
                )?;
                p.line(Line::new(
                    Point::new(x + 3.3, y + 3.3),
                    Point::new(x + 6.8, y + 6.8),
                    1.6,
                    c.muted.linear(),
                ))?;
            }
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

// Rotate through two snapshots. The host or the damage inspector may keep
// the last frame alive while we record the next one. Never clone a busy
// command stream or overwrite a snapshot someone can still observe.
#[derive(Default)]
pub(crate) struct DisplayLists([Option<Arc<DisplayList>>; 2]);

impl DisplayLists {
    fn record(
        &mut self,
        draw: impl FnOnce(&mut Painter<'_>) -> Result<()>,
    ) -> Result<Arc<DisplayList>> {
        self.0.swap(0, 1);
        let slot = &mut self.0[0];
        if let Some(cached) = slot
            && let Some(list) = Arc::get_mut(cached)
        {
            list.rebuild(draw)?;
            return Ok(Arc::clone(cached));
        }
        let list = Arc::new(DisplayList::build(draw)?);
        *slot = Some(Arc::clone(&list));
        Ok(list)
    }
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
        trace: Option<&mut devtools::PaintRanges>,
        lists: &mut DisplayLists,
    ) -> Result<Arc<DisplayList>> {
        self.motion.retain(|id, _| build.nodes.contains_key(id));
        let layout = self.layout;
        let theme = self.theme;
        let mut tree = PaintTree {
            paint: self,
            build,
            trace,
            animating: false,
        };
        let list = lists.record(|p| {
            let size = layout.viewport();
            fill(
                p,
                Bounds::from_xywh(0.0, 0.0, size.width, size.height),
                theme.colors.background,
                0.0,
            )?;
            tree.nodes(p, layout.boxes(), &[])?;
            for &(b, color) in &build.highlights {
                if !b.is_empty() {
                    rect(p, b, color.alpha(24), 0., 2., color)?;
                }
            }
            if let Some(id) = &build.outline
                && let Some(node) = layout.path_to_root(id).next()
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
        if tree.animating {
            build.request(Duration::from_millis(8));
        }
        Ok(list)
    }
}

// The layout is already in depth-first order. Ordinary widgets keep the flat
// walk. Enter a painter scope only at a nonidentity layer, including the
// subtree's closing scrollbar draws before the composite is resolved.
struct PaintTree<'frame, 'run> {
    paint: Paint<'frame>,
    build: &'run Build,
    trace: Option<&'run mut devtools::PaintRanges>,
    animating: bool,
}

fn remaining<'a>(masks: &'a [RoundedClip], inherited: &[RoundedClip]) -> &'a [RoundedClip] {
    masks.strip_prefix(inherited).unwrap_or(masks)
}

impl PaintTree<'_, '_> {
    fn nodes(
        &mut self,
        p: &mut Painter<'_>,
        mut boxes: &[LayoutBox],
        inherited: &[RoundedClip],
    ) -> Result<()> {
        let mut scrolls = SmallVec::<[&LayoutBox; 4]>::new();
        while let Some((layout, rest)) = boxes.split_first() {
            while let Some(&parent) = scrolls.last() {
                if layout.id.is_descendant_of(&parent.id) {
                    break;
                }
                scrolls.pop();
                self.finish(p, parent, inherited)?;
            }
            let start = p.primitive_count();
            let all = layout.ancestor_clips();
            let masks = remaining(all, inherited);
            if let Some(&effect) = self.build.layers.get(&layout.id) {
                let count = rest.partition_point(|child| child.id.is_descendant_of(&layout.id));
                let (children, after) = rest.split_at(count);
                let mut layer = |p: &mut Painter<'_>| {
                    p.with_layer(effect, |p| {
                        let scrolls = self.node(p, layout, &[], start)?;
                        self.nodes(p, children, all)?;
                        if scrolls {
                            self.finish(p, layout, all)?;
                        }
                        Ok(())
                    })
                };
                if masks.is_empty() {
                    layer(p)?;
                } else {
                    p.with_screen_masks(masks, layer)?;
                }
                if start == p.primitive_count()
                    && let Some(trace) = self.trace.as_deref_mut()
                {
                    // A transform-only layer was elided. Discard its provisional
                    // indices before a later sibling reuses those slots.
                    for node in &boxes[..=count] {
                        trace.insert(node.id.clone(), [start..start, 0..0]);
                    }
                }
                boxes = after;
            } else {
                if self.node(p, layout, masks, start)? {
                    scrolls.push(layout);
                }
                boxes = rest;
            }
        }
        for node in scrolls.into_iter().rev() {
            self.finish(p, node, inherited)?;
        }
        Ok(())
    }

    fn remember(&mut self, id: &WidgetId, start: usize, p: &Painter<'_>) {
        if let Some(ranges) = self.trace.as_deref_mut() {
            ranges.insert(id.clone(), [start..p.primitive_count(), 0..0]);
        }
    }

    fn node(
        &mut self,
        p: &mut Painter<'_>,
        layout: &LayoutBox,
        masks: &[RoundedClip],
        start: usize,
    ) -> Result<bool> {
        let id = &layout.id;
        let node = &self.build.nodes[id];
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
            Visual::Segment(true) if node.theme.is_macos() => Some((
                (node.theme.radius - 1.).max(0.),
                zest_paint::Shadow::new(1.5, [0., 0., 0., 0.16]).offset(0., 1.),
            )),
            Visual::Button(
                ButtonStyle::Secondary | ButtonStyle::Primary | ButtonStyle::Danger,
                _,
                _,
                None,
            ) if node.theme.is_macos() && node.theme.components.button_background.is_none() => {
                Some((
                    node.theme.radius,
                    zest_paint::Shadow::new(2., [0., 0., 0., 0.13]).offset(0., 1.),
                ))
            }
            _ => None,
        };
        if let Some((radius, shadow)) = shadow
            && !layout.bounds.is_empty()
        {
            p.with_screen_clips(layout.local_clip(), layout.clip, masks, |p| {
                p.shadow(layout.bounds, radius, shadow)
            })?;
        }
        let Some(clip) = layout.local_visible_bounds() else {
            if transformed {
                p.set_transform(Affine::IDENTITY)?;
            }
            self.remember(id, start, p);
            return Ok(false);
        };
        let state = self.paint.scene.state(id).expect("current scene");
        let t = if id.role().focusable() {
            let target = match node.visual {
                Visual::Toggle(value) => value != CheckState::Unchecked,
                _ => state.hovered(),
            };
            let target = if target { 1.0 } else { 0.0 };
            let (progress, pending) = self
                .paint
                .motion
                .entry(id.clone())
                .or_insert_with(|| Motion::at(target))
                .update(
                    self.paint.frame.time,
                    target,
                    Transition::smooth(node.theme.transition),
                );
            self.animating |= pending;
            progress
        } else {
            0.0
        };
        let info = CanvasInfo {
            bounds: layout.bounds,
            clip,
            state,
            theme: node.theme,
            scale: self.paint.frame.scale,
        };
        p.with_screen_clips(clip, layout.clip, masks, |p| {
            let color = control(p, info, id, node, t)?;
            if let Some(run) = self.paint.paragraphs.get(id) {
                if let Visual::Editor(e) = &node.visual
                    && let Some(syntax) = &e.syntax
                {
                    syntax.gutter(p, run, layout.bounds, node.theme.colors.muted)?;
                }
                text(p, run, node, color, state.focused())?;
            }
            if self.paint.input.keyboard_focus && state.focused() && id.role() != Role::TextField {
                let c = node.theme.colors;
                if node.theme.is_macos() {
                    return macos::focus(p, layout.bounds, node.theme.radius, c.focus);
                }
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

        self.remember(id, start, p);
        Ok(layout.scroll.max_offset.x > 0. || layout.scroll.max_offset.y > 0.)
    }

    fn finish(
        &mut self,
        p: &mut Painter<'_>,
        node: &LayoutBox,
        inherited: &[RoundedClip],
    ) -> Result<()> {
        let start = p.primitive_count();
        let Some(clip) = node.local_visible_bounds() else {
            return Ok(());
        };
        p.set_transform(node.transform)?;
        for axis in [Axis::Row, Axis::Column] {
            if let Some(bar) = scrollbar(node, axis) {
                p.with_screen_clips(
                    clip,
                    node.clip,
                    remaining(&node.rounded_clips, inherited),
                    |p| {
                        draw_scrollbar(
                            p,
                            node,
                            bar,
                            self.paint.input,
                            self.build.nodes[&node.id].theme,
                        )
                    },
                )?;
            }
        }
        p.set_transform(Affine::IDENTITY)?;
        if let Some(ranges) = self.trace.as_deref_mut()
            && let Some(pair) = ranges.get_mut(&node.id)
        {
            pair[1] = start..p.primitive_count();
        }
        Ok(())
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
