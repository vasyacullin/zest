use zest::prelude::*;
type Bounds = Rect<Logical>;
type Draw = Result<(), PaintError>;

pub fn mark(ui: &mut Ui<'_>) {
    ui.canvas(
        "Zest citrus mark",
        Style {
            width: Length::Px(39.0),
            height: Length::Px(40.0),
            shrink: 0.0,
            ..Default::default()
        },
        false,
        |p, info| {
            let b = info.bounds;
            let center = Point::new(b.origin.x + 18.0, b.origin.y + 22.0);
            let rind = Color::rgb(0xffd44e);
            p.circle(center, 16.0, rind.linear())?;
            p.circle(center, 13.0, Color::rgb(0xffed85).linear())?;
            let core = Color::rgb(0x162444).linear();
            for i in 0..6 {
                let angle = (f64::from(i) + 0.5) * std::f64::consts::TAU / 6.0;
                p.line(Line::new(
                    center,
                    Point::new(center.x + angle.cos() * 12.0, center.y + angle.sin() * 12.0),
                    1.8,
                    core,
                ))?;
            }
            p.circle(center, 2.8, rind.linear())?;
            p.line(Line::new(
                Point::new(center.x + 7.0, center.y - 16.5),
                Point::new(center.x + 14.0, center.y - 19.0),
                5.0,
                Color::rgb(0x80dfbd).linear(),
            ))
        },
    );
}

fn lines(p: &mut Painter<'_>, b: Bounds, color: Color, pairs: &[[f64; 4]]) -> Draw {
    let point = |x, y| Point::new(b.origin.x + x, b.origin.y + y);
    for [x, y, l, t] in pairs {
        p.line(Line::new(
            point(*x, *y),
            point(*l, *t),
            1.65,
            color.linear(),
        ))?;
    }
    Ok(())
}

pub fn controls(p: &mut Painter<'_>, b: Bounds, color: Color) -> Draw {
    lines(
        p,
        b,
        color,
        &[[1.0, 4.0, 17.0, 4.0], [1.0, 13.0, 17.0, 13.0]],
    )?;
    for (x, y) in [(6.0, 4.0), (12.0, 13.0)] {
        p.circle(
            Point::new(b.origin.x + x, b.origin.y + y),
            2.9,
            color.linear(),
        )?;
    }
    Ok(())
}
pub fn search(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    p.rounded_rect(
        RoundedRect::new(
            Rect::from_xywh(b.origin.x + 1.0, b.origin.y + 1.0, 12.5, 12.5),
            6.25,
            [0.0; 4],
        )
        .border(1.7, c.linear()),
    )?;
    lines(p, b, c, &[[11.8, 11.8, 17.0, 17.0]])
}
pub fn text(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    lines(
        p,
        b,
        c,
        &[
            [2.0, 5.0, 2.0, 2.0],
            [2.0, 2.0, 16.0, 2.0],
            [16.0, 2.0, 16.0, 5.0],
            [9.0, 2.0, 9.0, 16.0],
            [6.0, 16.0, 12.0, 16.0],
        ],
    )
}
pub fn list(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    for y in [3.0, 9.0, 15.0] {
        lines(p, b, c, &[[6.0, y, 16.5, y]])?;
        p.circle(
            Point::new(b.origin.x + 1.6, b.origin.y + y),
            1.2,
            c.linear(),
        )?;
    }
    Ok(())
}
pub fn canvas(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    lines(
        p,
        b,
        c,
        &[
            [2.0, 15.0, 6.0, 4.0],
            [6.0, 4.0, 12.0, 12.0],
            [12.0, 12.0, 16.5, 2.5],
        ],
    )?;
    for (x, y) in [(2.0, 15.0), (6.0, 4.0), (12.0, 12.0), (16.5, 2.5)] {
        p.circle(Point::new(b.origin.x + x, b.origin.y + y), 2.0, c.linear())?;
    }
    Ok(())
}
pub fn map(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    lines(
        p,
        b,
        c,
        &[
            [1., 4., 6.5, 2.],
            [6.5, 2., 12., 4.5],
            [12., 4.5, 17., 2.5],
            [1., 4., 1., 15.5],
            [6.5, 2., 6.5, 13.5],
            [12., 4.5, 12., 16.],
            [17., 2.5, 17., 14.],
            [1., 15.5, 6.5, 13.5],
            [6.5, 13.5, 12., 16.],
            [12., 16., 17., 14.],
        ],
    )
}

pub fn colors(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    for (x, y) in [(0.9, 0.9), (9.9, 0.9), (0.9, 9.9), (9.9, 9.9)] {
        p.rounded_rect(
            RoundedRect::new(
                Rect::from_xywh(b.origin.x + x, b.origin.y + y, 6.5, 6.5),
                2.,
                [0.; 4],
            )
            .border(1.5, c.linear()),
        )?;
    }
    Ok(())
}

pub fn gradients(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    for i in 0..5 {
        let x = b.origin.x + 1. + f64::from(i) * 4.;
        p.line(Line::new(
            Point::new(x, b.origin.y + 2.),
            Point::new(x, b.origin.y + 16.),
            1.6,
            c.alpha(255 - i * 44).linear(),
        ))?;
    }
    Ok(())
}

pub fn layers(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    lines(
        p,
        b,
        c,
        &[
            [1., 5.5, 9., 1.5],
            [9., 1.5, 17., 5.5],
            [17., 5.5, 9., 9.5],
            [9., 9.5, 1., 5.5],
            [1., 9., 9., 13.],
            [9., 13., 17., 9.],
            [1., 12.5, 9., 16.5],
            [9., 16.5, 17., 12.5],
        ],
    )
}

pub fn dialog(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    p.rounded_rect(
        RoundedRect::new(
            Rect::from_xywh(b.origin.x + 0.8, b.origin.y + 2.0, 16.4, 14.0),
            3.0,
            [0.0; 4],
        )
        .border(1.5, c.linear()),
    )?;
    lines(p, b, c, &[[1.0, 6.0, 17.0, 6.0], [11.0, 12.0, 14.0, 12.0]])
}

pub fn images(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    p.rounded_rect(
        RoundedRect::new(
            Rect::from_xywh(b.origin.x + 0.9, b.origin.y + 1.5, 16.2, 15.0),
            2.6,
            [0.0; 4],
        )
        .border(1.6, c.linear()),
    )?;
    p.circle(
        Point::new(b.origin.x + 5.8, b.origin.y + 6.0),
        1.9,
        c.linear(),
    )?;
    lines(
        p,
        b,
        c,
        &[
            [2.0, 13.5, 6.0, 10.0],
            [6.0, 10.0, 9.0, 13.0],
            [9.0, 13.0, 13.0, 8.0],
            [13.0, 8.0, 16.0, 11.0],
        ],
    )
}

pub fn menus(p: &mut Painter<'_>, b: Bounds, c: Color) -> Draw {
    lines(
        p,
        b,
        c,
        &[
            [1., 2., 13., 2.],
            [1., 7., 8., 7.],
            [1., 12., 7., 12.],
            [11., 5., 13., 7.],
            [13., 7., 11., 9.],
            [10., 12., 18., 12.],
            [10., 16., 16., 16.],
        ],
    )
}
