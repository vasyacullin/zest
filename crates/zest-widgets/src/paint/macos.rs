//! macOS control surfaces. Geometry, focus and input stay in Zest.
use super::*;
use zest_paint::{LinearGradient, Shadow};

// Use a slightly deeper tint behind white labels when the system accent is
// too light. Keep bright accents (e.g. yellow) paired with dark text.
fn tinted(color: Color, ink: Color) -> (Color, Color) {
    if ink == Color::BLACK && color.contrasting_text() == Color::BLACK {
        let shade = color.mix(Color::BLACK, 0.16);
        if shade.contrasting_text() == Color::WHITE {
            return (shade, Color::WHITE);
        }
    }
    (color, ink)
}

pub(super) fn face(theme: Theme) -> Color {
    if theme.is_dark() {
        theme.colors.raised
    } else {
        theme.colors.surface
    }
}

fn surface(p: &mut Painter<'_>, b: Bounds, radius: f32, color: Color, edge: Color) -> Result<()> {
    p.gradient(
        LinearGradient::vertical(
            b,
            color.mix(Color::WHITE, 0.045).linear(),
            color.mix(Color::BLACK, 0.035).linear(),
        )
        .radius(radius),
    )?;
    rect(p, b, Color::TRANSPARENT, radius, 0.8, edge)
}

pub(super) fn button(
    p: &mut Painter<'_>,
    info: CanvasInfo,
    kind: ButtonStyle,
    selected: bool,
    hover: f32,
) -> Result<Color> {
    let CanvasInfo {
        theme,
        state,
        bounds,
        ..
    } = info;
    let c = theme.colors;
    let (base, ink) = match kind {
        ButtonStyle::Primary => tinted(c.accent, c.on_accent),
        ButtonStyle::Danger => tinted(c.danger, c.danger.contrasting_text()),
        ButtonStyle::Secondary => (face(theme), c.text),
        ButtonStyle::Selectable if selected => tinted(c.accent, c.on_accent),
        ButtonStyle::Selectable | ButtonStyle::Quiet => (Color::TRANSPARENT, c.text),
    };
    let ink = if state.enabled() {
        theme.components.button_text.unwrap_or(ink)
    } else {
        c.muted
    };
    let base = theme.components.button_background.unwrap_or(base);
    let amount = if state.pressed() { 0.14 } else { 0.055 * hover };
    let bg = if base == Color::TRANSPARENT {
        c.text.alpha((amount * 255.) as u8)
    } else if !state.enabled() {
        c.raised
    } else if kind == ButtonStyle::Secondary || theme.components.button_background.is_some() {
        base.mix(c.text, amount)
    } else {
        let towards = if ink == Color::WHITE {
            Color::BLACK
        } else {
            Color::WHITE
        };
        base.mix(towards, amount)
    };
    if kind == ButtonStyle::Secondary && theme.components.button_background.is_none() {
        surface(p, bounds, theme.radius, bg, c.border)?;
    } else {
        fill(p, bounds, bg, theme.radius)?;
    }
    Ok(ink)
}

pub(super) fn toggle(
    p: &mut Painter<'_>,
    info: CanvasInfo,
    role: Role,
    value: CheckState,
    t: f32,
) -> Result<()> {
    let b = info.bounds;
    let c = info.theme.colors;
    let y = b.origin.y + b.size.height * 0.5;
    let accent = if info.state.enabled() {
        c.accent
    } else {
        c.control
    };
    let pressed = info.state.pressed();
    if role == Role::Switch {
        let x = b.origin.x + b.size.width - 33.;
        let track = Bounds::from_xywh(x, y - 10., 32., 20.);
        let off = c.surface.mix(c.text, if pressed { 0.32 } else { 0.21 });
        rect(p, track, off.mix(accent, t), 10., 0.7, c.border)?;
        let extra = if pressed { 2. } else { 0. };
        let thumb = Bounds::from_xywh(
            x + 1.5 + (12. - extra) * f64::from(t),
            y - 8.5,
            17. + extra,
            17.,
        );
        return knob(p, thumb, info.state.enabled());
    }
    let x = b.origin.x + 3.;
    let radio = role == Role::Radio;
    let (accent, mark) = tinted(accent, c.on_accent);
    let edge = c.control.mix(accent, t);
    let base = if pressed { c.control } else { face(info.theme) };
    surface(
        p,
        Bounds::from_xywh(x, y - 7.5, 15., 15.),
        if radio { 7.5 } else { 4. },
        base.mix(accent, t),
        edge,
    )?;
    if t > 0. {
        let mark = mark.alpha((255. * t) as u8).linear();
        if radio {
            p.circle(Point::new(x + 7.5, y), 3.1 * t, mark)?;
        } else if value == CheckState::Mixed {
            p.line(Line::new(
                Point::new(x + 3.5, y),
                Point::new(x + 11.5, y),
                1.9,
                mark,
            ))?;
        } else {
            let middle = Point::new(x + 6.1, y + 2.9);
            p.line(Line::new(Point::new(x + 3.5, y - 0.1), middle, 1.9, mark))?;
            p.line(Line::new(middle, Point::new(x + 11.6, y - 3.3), 1.9, mark))?;
        }
    }
    Ok(())
}

fn knob(p: &mut Painter<'_>, b: Bounds, enabled: bool) -> Result<()> {
    let radius = b.size.height as f32 * 0.5;
    p.shadow(
        b,
        radius,
        Shadow::new(2., [0., 0., 0., 0.21]).offset(0., 1.),
    )?;
    rect(
        p,
        b,
        Color::WHITE.alpha(if enabled { 255 } else { 185 }),
        radius,
        0.6,
        Color::BLACK.alpha(28),
    )
}

pub(super) fn slider(p: &mut Painter<'_>, slider: SliderInfo, hover: f32) -> Result<()> {
    let c = slider.canvas.theme.colors;
    let state = slider.canvas.state;
    let mut track = slider.track(4.);
    fill(p, track, c.surface.mix(c.text, 0.18), 2.)?;
    track.size.width *= f64::from(slider.fraction);
    fill(
        p,
        track,
        if state.enabled() { c.accent } else { c.control },
        2.,
    )?;
    let center = slider.thumb();
    let r = if state.pressed() {
        9.
    } else {
        8. + f64::from(hover) * 0.5
    };
    knob(
        p,
        Bounds::from_xywh(center.x - r, center.y - r, 2. * r, 2. * r),
        state.enabled(),
    )
}

pub(super) fn combo(p: &mut Painter<'_>, info: CanvasInfo, open: bool) -> Result<()> {
    let b = info.bounds;
    let c = info.theme.colors;
    let enabled = info.state.enabled();
    let bg = if enabled { face(info.theme) } else { c.raised };
    surface(
        p,
        b,
        info.theme.radius,
        bg,
        if open { c.accent } else { c.border },
    )?;
    let x = b.origin.x + b.size.width - 13.;
    let y = b.origin.y + b.size.height * 0.5;
    let (accent, ink) = if enabled {
        tinted(c.accent, c.on_accent)
    } else {
        (c.control, c.surface)
    };
    fill(p, Bounds::from_xywh(x - 9., y - 9., 18., 18.), accent, 5.)?;
    for dir in [-1., 1.] {
        for sign in [-1., 1.] {
            p.line(Line::new(
                Point::new(x + sign * 3., y + dir * 1.6),
                Point::new(x, y + dir * 4.5),
                1.45,
                ink.linear(),
            ))?;
        }
    }
    Ok(())
}

pub(super) fn editor(
    p: &mut Painter<'_>,
    info: CanvasInfo,
    search: bool,
    hover: f32,
) -> Result<()> {
    let c = info.theme.colors;
    let bg = if search {
        c.background.mix(c.text, 0.065)
    } else if info.state.enabled() && info.theme.is_dark() {
        c.background.mix(Color::BLACK, 0.25)
    } else if info.state.enabled() {
        c.surface
    } else {
        c.raised
    };
    let radius = if search { 7. } else { info.theme.radius };
    rect(
        p,
        info.bounds,
        bg,
        radius,
        1.,
        c.border.mix(c.control, hover),
    )?;
    if info.state.focused() {
        focus(p, info.bounds, radius, c.focus)?;
    }
    Ok(())
}

pub(super) fn focus(p: &mut Painter<'_>, bounds: Bounds, radius: f32, color: Color) -> Result<()> {
    rect(p, bounds, Color::TRANSPARENT, radius, 3., color.alpha(104))?;
    rect(
        p,
        inset(bounds, 2.),
        Color::TRANSPARENT,
        (radius - 2.).max(0.),
        1.,
        color,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tinted_labels_preserve_contrast_and_hue() {
        for color in [
            0x007aff, 0x0a84ff, 0x0069da, 0xff453a, 0xffc100, 0xffffff, 0,
        ] {
            let accent = Color::rgb(color);
            let (bg, fg) = tinted(accent, accent.contrasting_text());
            assert_eq!(bg.contrasting_text(), fg);
            match color {
                0x007aff | 0x0a84ff => assert_eq!(fg, Color::WHITE),
                0xffc100 | 0xffffff => assert_eq!((bg, fg), (accent, Color::BLACK)),
                _ => (),
            }
        }
    }
}
