use super::*;

type Bounds = Rect<Logical>;
fn points(b: Bounds) -> impl Fn(f64, f64) -> Point<Logical> {
    move |x, y| {
        Point::new(
            b.origin.x + b.size.width * x / 20.,
            b.origin.y + b.size.height * y / 20.,
        )
    }
}

fn strokes(p: &mut Painter<'_>, b: Bounds, c: Color, lines: &[[f64; 4]]) -> Result<(), PaintError> {
    let at = points(b);
    for &[x, y, u, v] in lines {
        p.line(Line::new(at(x, y), at(u, v), 1.9, c.linear()))?;
    }
    Ok(())
}

pub fn plus(p: &mut Painter<'_>, b: Bounds, c: Color) -> Result<(), PaintError> {
    strokes(p, b, c, &[[10., 2., 10., 18.], [2., 10., 18., 10.]])
}
pub fn back(p: &mut Painter<'_>, b: Bounds, c: Color) -> Result<(), PaintError> {
    strokes(
        p,
        b,
        c,
        &[[3., 10., 18., 10.], [10., 3., 3., 10.], [3., 10., 10., 17.]],
    )
}
pub fn pencil(p: &mut Painter<'_>, b: Bounds, c: Color) -> Result<(), PaintError> {
    strokes(
        p,
        b,
        c,
        &[
            [2., 18., 3., 13.],
            [3., 13., 14., 2.],
            [14., 2., 18., 6.],
            [18., 6., 7., 17.],
            [7., 17., 2., 18.],
            [11., 5., 15., 9.],
        ],
    )
}
pub fn copy(p: &mut Painter<'_>, b: Bounds, c: Color) -> Result<(), PaintError> {
    let at = points(b);
    p.rounded_rect(
        RoundedRect::new(
            Rect::new(
                at(7., 7.),
                Size::new(b.size.width * 0.55, b.size.height * 0.55),
            ),
            2.,
            [0.; 4],
        )
        .border(1.8, c.linear()),
    )?;
    strokes(
        p,
        b,
        c,
        &[
            [4., 13., 2., 13.],
            [2., 13., 2., 2.],
            [2., 2., 13., 2.],
            [13., 2., 13., 4.],
        ],
    )
}
pub fn outline(p: &mut Painter<'_>, b: Bounds, c: Color) -> Result<(), PaintError> {
    strokes(
        p,
        b,
        c,
        &[
            [4., 2., 16., 2.],
            [16., 2., 16., 18.],
            [16., 18., 10., 13.],
            [10., 13., 4., 18.],
            [4., 18., 4., 2.],
        ],
    )
}
pub fn bookmark(p: &mut Painter<'_>, b: Bounds, foreground: Color) -> Result<(), PaintError> {
    let at = points(b);
    let [r, g, blue, _] = foreground.linear();
    let gold = ink(if 0.2126 * r + 0.7152 * g + 0.0722 * blue > 0.5 {
        0xffbb73
    } else {
        0xad551f
    });
    p.quad(Quad {
        bounds: Rect::new(
            at(3., 1.),
            Size::new(b.size.width * 0.7, b.size.height * 0.61),
        ),
        color: gold,
    })?;
    for x in [3., 17.] {
        p.triangle(Triangle::new([at(x, 12.), at(x, 19.), at(10., 13.)], gold))?;
    }
    Ok(())
}
pub fn marker(ui: &mut Ui<'_>) {
    let palette = ui.theme().colors;
    icon(ui, 18., move |p, b| {
        let at = points(b);
        let color = palette.accent.linear();
        p.circle(at(10., 7.), 6.2, color)?;
        p.triangle(Triangle::new(
            [at(3.7, 9.5), at(10., 19.5), at(16.3, 9.5)],
            color,
        ))?;
        p.circle(at(10., 7.), 2.5, palette.on_accent.linear())
    });
}
pub fn brand(ui: &mut Ui<'_>) {
    icon(ui, 40., |p, b| {
        let at = points(b);
        p.circle(at(10., 10.), 20., ink(0x174b3d))?;
        p.circle(at(13., 6.), 5., ink(0xffbc6f))?;
        p.triangle(Triangle::new(
            [at(2.4, 13.), at(7., 5.), at(12.2, 13.)],
            ink(0xf7f3df),
        ))?;
        p.triangle(Triangle::new(
            [at(8., 13.), at(13.4, 8.), at(17.7, 13.)],
            ink(0xa4cab0),
        ))?;
        p.line(Line::new(at(6., 15.), at(14., 15.), 1.5, ink(0xf7f3df)))
    });
}
#[track_caller]
pub fn icon(
    ui: &mut Ui<'_>,
    size: f32,
    paint: impl Fn(&mut Painter<'_>, Bounds) -> Result<(), PaintError> + 'static,
) {
    ui.canvas(
        "",
        Style {
            width: Length::Px(size),
            height: Length::Px(size),
            shrink: 0.,
            ..Default::default()
        },
        false,
        move |p, i| paint(p, i.bounds),
    );
}
pub fn thumb(ui: &mut Ui<'_>, cover: usize) {
    icon(ui, 52., move |p, b| {
        p.with_rounded_clip(b, 10., |p| mini_landscape(p, b, cover))
    });
}

fn mini_landscape(p: &mut Painter<'_>, b: Bounds, cover: usize) -> Result<(), PaintError> {
    let c = palette(cover);
    let at = points(b);
    let tri = |p: &mut Painter<'_>, color, ps: [(f64, f64); 3]| {
        p.triangle(Triangle::new(ps.map(|(x, y)| at(x, y)), ink(color)))
    };
    p.gradient(LinearGradient::vertical(b, ink(c.sky), ink(c.horizon)))?;
    let (sun, height, radius) = match cover {
        1 => (11., 8., 8.),
        2 => (5., 6., 6.),
        3 => (14., 5., 5.4),
        _ => (13.8, 7.2, 8.5),
    };
    if cover == 3 {
        for (x, y) in [(3., 3.), (4., 7.), (6., 5.), (9., 2.), (17., 8.)] {
            p.circle(at(x, y), 0.87, ink(c.sun))?;
        }
    }
    p.circle(at(sun, height), radius, ink(c.sun))?;
    if cover == 2 {
        tri(p, c.far, [(-4., 13.), (7., 7.), (19., 13.)])?;
        tri(p, c.bank, [(2., 13.), (12., 3.5), (23., 13.)])?;
        tri(p, 0xfff9e8, [(8.5, 6.9), (12., 3.5), (15.9, 6.9)])?;
        tri(p, c.forest, [(10., 13.), (18., 7.), (24., 13.)])?;
    } else {
        tri(p, c.far, [(-4., 13.), (6., 8.), (21., 13.)])?;
        tri(p, c.bank, [(6., 13.), (22., 9.), (21., 13.)])?;
        tri(p, c.forest, [(-3., 8.), (-1., 13.), (10., 13.)])?;
    }
    let water = Rect::new(at(0., 13.), Size::new(b.size.width, b.size.height * 0.35));
    p.gradient(LinearGradient::vertical(
        water,
        ink(c.horizon),
        ink(c.water),
    ))?;
    for (y, w) in [(14., 2.5), (15.4, 1.6), (16.8, 0.65)] {
        p.line(Line::new(at(sun - w, y), at(sun + w, y), 1.4, ink(c.sun)))?;
    }
    if cover == 1 || cover == 3 {
        for (x, base, h) in [
            (0.6, 16., 11.),
            (4.2, 15., 12.),
            (7., 14., 7.),
            (19., 15., 10.),
        ] {
            let h = if cover == 3 { h * 0.59 } else { h };
            tri(
                p,
                c.near,
                [(x - h * 0.22, base), (x, base - h), (x + h * 0.22, base)],
            )?;
        }
        tri(p, c.near, [(-1., 14.), (-1., 18.), (10., 14.)])?;
    } else if cover == 0 {
        tri(p, 0xfffbe5, [(5., 15.), (8., 10.), (8., 15.)])?;
        p.line(Line::new(at(4.8, 15.2), at(8.8, 15.2), 1.8, ink(c.near)))?;
    }
    Ok(())
}
