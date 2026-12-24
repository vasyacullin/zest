use super::*;

type Result = std::result::Result<(), PaintError>;

pub(super) fn field_rect(b: Rect<Logical>) -> Rect<Logical> {
    Rect::from_xywh(
        b.origin.x + 10.,
        b.origin.y + 10.,
        b.size.width - 20.,
        b.size.height - 20.,
    )
}

fn marker(p: &mut Painter<'_>, point: Point<Logical>, color: Color) -> Result {
    p.circle(point, 9., Color::BLACK.alpha(178).linear())?;
    p.circle(point, 8., Color::WHITE.linear())?;
    p.circle(point, 6., color.linear())
}

fn disabled(p: &mut Painter<'_>, info: CanvasInfo) -> Result {
    if !info.state.enabled() {
        p.quad(Quad {
            bounds: info.bounds,
            color: info.theme.colors.surface.alpha(160).linear(),
        })?;
    }
    Ok(())
}

pub(super) fn field(p: &mut Painter<'_>, info: CanvasInfo, hsv: Hsv) -> Result {
    let b = field_rect(info.bounds);
    if b.is_empty() {
        return Ok(());
    }
    let radius = info.theme.radius.min(8.);
    let corners = [Color::WHITE, Hsv::pure(hsv.hue), Color::BLACK, Color::BLACK];
    p.srgb_gradient(SrgbGradient::new(b, corners.map(|color| color.0)).radius(radius))?;
    p.rounded_rect(
        RoundedRect::new(b, radius, [0.; 4]).border(1., info.theme.colors.text.alpha(56).linear()),
    )?;
    let point = Point::new(
        b.origin.x + b.size.width * f64::from(hsv.saturation),
        b.origin.y + b.size.height * (1. - f64::from(hsv.value)),
    );
    marker(p, point, hsv.color(255))?;
    disabled(p, info)
}

pub(super) fn hue(p: &mut Painter<'_>, slider: SliderInfo) -> Result {
    let b = slider.track(14.);
    if b.is_empty() {
        return Ok(());
    }
    p.with_rounded_clip(b, 7., |p| {
        for index in 0..6 {
            let t = f64::from(index);
            let start = t * b.size.width / 6.;
            let end = (t + 1.) * b.size.width / 6.;
            let bounds =
                Rect::from_xywh(b.origin.x + start, b.origin.y, end - start, b.size.height);
            let hue = index as f32 * 60.;
            p.srgb_gradient(SrgbGradient::horizontal(
                bounds,
                Hsv::pure(hue).0,
                Hsv::pure(hue + 60.).0,
            ))?;
        }
        Ok(())
    })?;
    marker(p, slider.thumb(), Hsv::pure(slider.value))?;
    disabled(p, slider.canvas)
}

pub(crate) fn checker(p: &mut Painter<'_>, b: Rect<Logical>) -> Result {
    // Bound the work even if a host supplies an enormous logical viewport.
    let edge = (b.size.height / 4.).max(7.).max(b.size.width / 256.);
    p.quad(Quad {
        bounds: b,
        color: Color::rgb(0xe7ebf1).linear(),
    })?;
    let cols = (b.size.width / edge).ceil() as usize;
    let rows = (b.size.height / edge).ceil() as usize;
    for row in 0..rows {
        for col in (row % 2..cols).step_by(2) {
            p.quad(Quad {
                bounds: Rect::from_xywh(
                    b.origin.x + col as f64 * edge,
                    b.origin.y + row as f64 * edge,
                    edge,
                    edge,
                ),
                color: Color::rgb(0xa1a7b3).linear(),
            })?;
        }
    }
    Ok(())
}

pub(super) fn opacity(p: &mut Painter<'_>, slider: SliderInfo, rgb: Color) -> Result {
    let b = slider.track(14.);
    if b.is_empty() {
        return Ok(());
    }
    p.with_rounded_clip(b, 7., |p| {
        checker(p, b)?;
        p.gradient(LinearGradient::horizontal(b, [0.; 4], rgb.linear()))
    })?;
    marker(p, slider.thumb(), rgb)?;
    disabled(p, slider.canvas)
}

pub(super) fn preview(p: &mut Painter<'_>, info: CanvasInfo, color: Color) -> Result {
    let radius = info.theme.radius;
    if color.0[3] < 255 {
        p.with_rounded_clip(info.bounds, radius, |p| {
            checker(p, info.bounds)?;
            p.quad(Quad {
                bounds: info.bounds,
                color: color.linear(),
            })
        })?;
    } else {
        p.rounded_rect(RoundedRect::new(info.bounds, radius, color.linear()))?;
    }
    p.rounded_rect(
        RoundedRect::new(info.bounds, radius, [0.; 4])
            .border(1., info.theme.colors.control.linear()),
    )?;
    disabled(p, info)
}
