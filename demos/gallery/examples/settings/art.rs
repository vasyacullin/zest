//! Small vector illustrations drawn at the current display scale.
use zest::{prelude::*, widgets::Icon};

type Draw = Result<(), PaintError>;
type Bounds = Rect<Logical>;

fn rounded(p: &mut Painter<'_>, b: Bounds, radius: f32, color: Color) -> Draw {
    p.rounded_rect(RoundedRect::new(b, radius, color.linear()))
}

fn stroke(p: &mut Painter<'_>, b: Bounds, radius: f32, width: f32, color: Color) -> Draw {
    p.rounded_rect(RoundedRect::new(b, radius, [0.; 4]).border(width, color.linear()))
}

fn square(size: f32) -> Style {
    Style {
        width: Length::Px(size),
        height: Length::Px(size),
        shrink: 0.,
        ..Default::default()
    }
}

pub fn logo(ui: &mut Ui<'_>, size: f32) {
    ui.canvas("", square(size), false, |p, info| {
        let b = info.bounds;
        let s = b.size.width;
        let pt = |x: f64, y: f64| Point::new(b.origin.x + s * x, b.origin.y + s * y);
        p.gradient(
            LinearGradient::vertical(
                b,
                Color::rgb(0xffdb50).linear(),
                Color::rgb(0xff970e).linear(),
            )
            .radius((s * 0.24) as f32),
        )?;
        let white = Color::WHITE.linear();
        p.circle(pt(0.46, 0.56), (s * 0.315) as f32, white)?;
        p.circle(
            pt(0.46, 0.56),
            (s * 0.263) as f32,
            Color::rgb(0xffad17).linear(),
        )?;
        for i in 0..8 {
            let a = std::f64::consts::FRAC_PI_4 * f64::from(i);
            p.line(Line::new(
                pt(0.46, 0.56),
                pt(0.46 + 0.27 * a.cos(), 0.56 + 0.27 * a.sin()),
                (0.034 * s) as f32,
                white,
            ))?;
        }
        p.line(Line::new(
            pt(0.62, 0.28),
            pt(0.78, 0.16),
            (0.126 * s) as f32,
            Color::rgb(0x26854a).linear(),
        ))?;
        stroke(p, b, (s * 0.24) as f32, 0.7, Color::BLACK.alpha(35))
    });
}

pub const ICONS: [Icon; 5] = [icon::<0>, icon::<1>, icon::<2>, icon::<3>, icon::<4>];

pub fn clear(p: &mut Painter<'_>, b: Bounds, ink: Color) -> Draw {
    let center = Point::<Logical>::new(b.origin.x + 9., b.origin.y + 9.);
    for sign in [-1., 1.] {
        p.line(Line::new(
            Point::new(center.x - 4., center.y - sign * 4.),
            Point::new(center.x + 4., center.y + sign * 4.),
            1.6,
            ink.linear(),
        ))?;
    }
    Ok(())
}

fn icon<const I: usize>(p: &mut Painter<'_>, b: Bounds, _: Color) -> Draw {
    let base = Color::rgb([0x087aff, 0x65768b, 0x9d4bdd, 0x1483de, 0x7a7a84][I]);
    let pt = |x, y| Point::new(b.origin.x + x, b.origin.y + y);
    let line = |p: &mut Painter<'_>, x, y, u, v| {
        p.line(Line::new(pt(x, y), pt(u, v), 1.45, Color::WHITE.linear()))
    };
    p.gradient(
        LinearGradient::vertical(b, base.mix(Color::WHITE, 0.22).linear(), base.linear())
            .radius(4.5),
    )?;
    match I {
        0 => {
            p.circle(pt(9., 9.), 6., Color::WHITE.linear())?;
            p.with_clip(
                Bounds::from_xywh(b.origin.x + 9., b.origin.y, 8., 18.),
                |p| p.circle(pt(9., 9.), 4.7, Color::rgb(0x22438d).linear()),
            )?;
        }
        1 => {
            stroke(
                p,
                Bounds::from_xywh(b.origin.x + 2.5, b.origin.y + 3.6, 13., 10.8),
                2.,
                1.4,
                Color::WHITE,
            )?;
            line(p, 7., 4.5, 7., 13.5)?;
        }
        2 => {
            line(p, 3.7, 5., 14.3, 5.)?;
            line(p, 9., 5., 9., 13.)?;
            line(p, 6.8, 13., 11.2, 13.)?;
        }
        3 => {
            p.circle(pt(9., 4.2), 1.7, Color::WHITE.linear())?;
            line(p, 4., 6.4, 9., 7.6)?;
            line(p, 14., 6.4, 9., 7.6)?;
            line(p, 9., 7.6, 9., 10.)?;
            line(p, 9., 10., 6., 14.5)?;
            line(p, 9., 10., 12., 14.5)?;
        }
        _ => {
            p.circle(pt(9., 4.7), 1.1, Color::WHITE.linear())?;
            line(p, 7.5, 8., 9., 8.)?;
            line(p, 9., 8., 9., 13.)?;
            line(p, 7.5, 13., 10.5, 13.)?;
        }
    }
    Ok(())
}

pub fn swatch(ui: &mut Ui<'_>, rgb: u32, selected: bool) {
    ui.canvas("", square(27.), false, move |p, info| {
        let b = info.bounds;
        let circle = Bounds::from_xywh(b.origin.x + 3.5, b.origin.y + 3.5, 20., 20.);
        if rgb == 0 {
            let colors = [
                0xff444a, 0xffc528, 0x6fd838, 0x10d5cc, 0x1889ff, 0x974fe7, 0xff444a,
            ];
            let stops = colors
                .into_iter()
                .enumerate()
                .map(|(i, c)| (i as f32 / 6., Color::rgb(c)));
            p.fill_gradient(circle, 10., &Gradient::conic([0.5, 0.5], 0., stops))?;
        } else {
            rounded(p, circle, 10., Color::rgb(rgb))?;
        }
        stroke(p, circle, 10., 0.7, Color::BLACK.alpha(32))?;
        if selected {
            stroke(p, b, 13.5, 2., info.theme.colors.accent)?;
        }
        Ok(())
    });
}

pub fn thumbnail(ui: &mut Ui<'_>, mode: usize, selected: bool) {
    let style = Style {
        height: Length::Px(91.),
        shrink: 0.,
        ..Default::default()
    };
    ui.canvas("", style, false, move |p, info| {
        let b = info.bounds;
        if b.size.width <= 10. {
            return Ok(());
        }
        let inner = Bounds::from_xywh(
            b.origin.x + 4.,
            b.origin.y + 4.,
            b.size.width - 8.,
            b.size.height - 8.,
        );
        p.with_rounded_clip(inner, 6., |p| {
            if mode == 2 {
                let half = inner.size.width * 0.5;
                for side in [0., 1.] {
                    let clip = Bounds::from_xywh(
                        inner.origin.x + half * side,
                        inner.origin.y,
                        half,
                        inner.size.height,
                    );
                    p.with_clip(clip, |p| scene(p, inner, side == 1.))?;
                }
            } else {
                scene(p, inner, mode == 1)?;
            }
            Ok(())
        })?;
        stroke(p, inner, 6., 0.8, Color::BLACK.alpha(34))?;
        if selected {
            stroke(p, b, 9., 2.5, info.theme.colors.accent)?;
        }
        Ok(())
    });
}

fn scene(p: &mut Painter<'_>, b: Bounds, dark: bool) -> Draw {
    let point = |x: f64, y: f64| {
        Point::new(
            b.origin.x + x * b.size.width,
            b.origin.y + y * b.size.height,
        )
    };
    let area = |x, y, w, h| {
        let o = point(x, y);
        Bounds::from_xywh(o.x, o.y, w * b.size.width, h * b.size.height)
    };
    let color = |day, night| Color::rgb(if dark { night } else { day });
    p.gradient(LinearGradient::vertical(
        b,
        color(0x67b6ff, 0x19275f).linear(),
        color(0xffddd2, 0x8d73df).linear(),
    ))?;
    if dark {
        for (x, y) in [
            (0.08, 0.22),
            (0.23, 0.14),
            (0.66, 0.09),
            (0.86, 0.27),
            (0.46, 0.08),
        ] {
            p.circle(point(x, y), 0.85, Color::WHITE.alpha(217).linear())?;
        }
    }
    p.circle(point(0.81, 0.24), 8., color(0xffedaa, 0xe5ecff).linear())?;
    for (i, tint) in [
        color(0x9091dd, 0x5541ae),
        color(0x5863c8, 0x31378d),
        color(0x2448a8, 0x182456),
    ]
    .into_iter()
    .enumerate()
    {
        let wave = |x: f64| {
            point(
                x,
                0.52 + 0.14 * i as f64 + (x * 5. + i as f64 * 1.8).sin() * 0.18,
            )
        };
        for k in 0..16 {
            let x = f64::from(k) / 16.;
            let next = x + 1. / 16.;
            p.fill_triangles(
                [
                    [wave(x), wave(next), point(x, 1.)],
                    [point(x, 1.), wave(next), point(next, 1.)],
                ],
                tint.linear(),
            )?;
        }
    }
    let window = area(0.16, 0.19, 0.58, 0.62);
    p.shadow(
        window,
        4.,
        Shadow::new(6., Color::BLACK.alpha(94).linear()).offset(0., 3.),
    )?;
    rounded(p, window, 4., color(0xfefeff, 0x32323a))?;
    p.with_rounded_clip(window, 4., |p| {
        rounded(
            p,
            area(0.16, 0.19, 0.17, 0.62),
            0.,
            color(0xe6e8f3, 0x252632),
        )?;
        rounded(p, area(0.18, 0.36, 0.13, 0.07), 1.5, Color::rgb(0x2487fc))?;
        for (i, c) in [0xff6059, 0xffbc31, 0x2ec84c].into_iter().enumerate() {
            p.circle(
                point(0.195 + 0.038 * i as f64, 0.267),
                1.65,
                Color::rgb(c).linear(),
            )?;
        }
        for (y, w) in [(0.30, 0.18), (0.43, 0.31), (0.54, 0.25)] {
            rounded(p, area(0.38, y, w, 0.044), 1.8, color(0xc7c9d6, 0x777985))?;
        }
        rounded(p, area(0.54, 0.665, 0.15, 0.075), 2., Color::rgb(0x2487fc))
    })
}
