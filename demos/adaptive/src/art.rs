//! The cover is drawn with Zest primitives. Only the cached path meshes
//! survive a frame. The same view box fits both narrow and wide canvases.
use std::rc::Rc;
use zest::{
    paint::path::{Path, point},
    prelude::*,
};
mod icons;
pub use icons::*;

type Ink = [f32; 4];
fn ink(rgb: u32) -> Ink {
    Color::rgb(rgb).linear()
}

#[derive(Clone, Copy)]
struct Palette {
    sky: u32,
    horizon: u32,
    sun: u32,
    far: u32,
    bank: u32,
    forest: u32,
    water: u32,
    near: u32,
}

fn palette(cover: usize) -> Palette {
    let [sky, horizon, sun, far, bank, forest, water, near] = match cover {
        1 => [
            0x99bcb7, 0xf7eec9, 0xfffbdd, 0x9eafa0, 0x628c80, 0x316359, 0x4e9382, 0x123d36,
        ],
        2 => [
            0x899ec2, 0xffdab2, 0xffefd3, 0xaf8d97, 0x6f7796, 0x3e5872, 0x4c789a, 0x1f344f,
        ],
        3 => [
            0x263754, 0xffada2, 0xffefc1, 0x8c7491, 0x525777, 0x243d5a, 0x2d5570, 0x0d233c,
        ],
        _ => [
            0xf39176, 0xffdda1, 0xffefbb, 0xd48067, 0x935a56, 0x315b55, 0x4e8b80, 0x143c39,
        ],
    };
    Palette {
        sky,
        horizon,
        sun,
        far,
        bank,
        forest,
        water,
        near,
    }
}

pub struct Art {
    hills: PathMesh,
    mountains: PathMesh,
    left: PathMesh,
    right: PathMesh,
    island: PathMesh,
    pine: PathMesh,
    bird: PathMesh,
    sail: PathMesh,
}

fn polygon(vertices: &[(f32, f32)]) -> Result<PathMesh, PaintError> {
    let mut b = Path::builder();
    b.begin(point(vertices[0].0, vertices[0].1));
    for &(x, y) in &vertices[1..] {
        b.line_to(point(x, y));
    }
    b.close();
    PathMesh::fill(&b.build(), 0.2)
}

impl Art {
    pub fn new() -> Result<Rc<Self>, PaintError> {
        let mut hills = Path::builder();
        hills.begin(point(0., 63.));
        hills.cubic_bezier_to(point(103., 45.), point(112., 123.), point(224., 105.));
        hills.cubic_bezier_to(point(268., 99.), point(345., 162.), point(415., 143.));
        hills.cubic_bezier_to(point(525., 116.), point(505., 167.), point(626., 119.));
        hills.quadratic_bezier_to(point(695., 84.), point(800., 82.));
        hills.line_to(point(800., 192.));
        hills.line_to(point(0., 192.));
        hills.close();

        let mut bird = Path::builder();
        bird.begin(point(-10., -4.));
        bird.quadratic_bezier_to(point(-3., -4.), point(0., 1.));
        bird.quadratic_bezier_to(point(2., -6.), point(10., -7.));
        bird.end(false);

        let mut sail = Path::builder();
        sail.begin(point(0., 0.));
        sail.line_to(point(0., -48.));
        sail.quadratic_bezier_to(point(-18., -29.), point(-21., -1.));
        sail.close();
        sail.begin(point(4., 0.));
        sail.line_to(point(4., -39.));
        sail.quadratic_bezier_to(point(9., -23.), point(24., 0.));
        sail.close();

        Ok(Rc::new(Self {
            hills: PathMesh::fill(&hills.build(), 0.15)?,
            mountains: polygon(&[
                (0., 32.),
                (52., 74.),
                (108., 37.),
                (200., 123.),
                (305., 55.),
                (344., 94.),
                (353., 84.),
                (428., 145.),
                (496., 112.),
                (570., 143.),
                (663., 68.),
                (694., 91.),
                (745., 49.),
                (800., 87.),
                (800., 192.),
                (0., 192.),
            ])?,
            left: polygon(&[
                (0., 98.),
                (73., 128.),
                (116., 118.),
                (148., 132.),
                (169., 126.),
                (214., 145.),
                (278., 139.),
                (365., 166.),
                (398., 169.),
                (487., 188.),
                (0., 194.),
            ])?,
            right: polygon(&[
                (392., 191.),
                (511., 170.),
                (532., 164.),
                (555., 166.),
                (623., 139.),
                (688., 134.),
                (705., 117.),
                (800., 93.),
                (800., 193.),
            ])?,
            island: polygon(&[
                (0., 0.),
                (33., -6.),
                (82., -9.),
                (129., -17.),
                (164., -12.),
                (185., -14.),
                (202., -9.),
                (248., -4.),
                (256., 0.),
            ])?,
            pine: polygon(&[
                (0., -100.),
                (-9., -72.),
                (-5., -73.),
                (-15., -53.),
                (-8., -56.),
                (-21., -32.),
                (-12., -35.),
                (-27., -11.),
                (-3., -14.),
                (-2., 0.),
                (2., 0.),
                (3., -14.),
                (25., -9.),
                (13., -36.),
                (20., -30.),
                (9., -57.),
                (15., -53.),
                (5., -75.),
                (9., -73.),
            ])?,
            bird: PathMesh::stroke(&bird.build(), 1.9, 0.1)?,
            sail: PathMesh::fill(&sail.build(), 0.15)?,
        }))
    }

    pub fn cover(self: &Rc<Self>, ui: &mut Ui<'_>, cover: usize, height: f32) {
        let art = self.clone();
        ui.canvas(
            "Пейзаж",
            Style {
                height: Length::Px(height),
                shrink: 0.,
                ..Default::default()
            },
            false,
            move |p, info| art.paint(p, info.bounds, cover),
        );
    }

    fn paint(&self, p: &mut Painter<'_>, b: Rect<Logical>, cover: usize) -> Result<(), PaintError> {
        let Some(view) = CanvasTransform::fit(Rect::from_xywh(0., 0., 800., 300.), b) else {
            return Ok(());
        };
        let map = |x, y| view.map(Point::new(x, y));
        let at = |x, y, sx, sy| {
            Affine::scale(sx, sy)
                .then(Affine::translation(x, y))
                .then(view)
        };
        let rectangle = |x, y, w, h| {
            Rect::new(
                map(x, y),
                Size::new(w * b.size.width / 800., h * b.size.height / 300.),
            )
        };
        let unit = (b.size.width / 800.).min(b.size.height / 300.);
        let colors = palette(cover);
        let glow = Color::rgb(colors.sun);
        let waterline = 188.;
        let sun_x = if cover == 1 { 364. } else { 540. };
        let sun_y = if cover == 3 { 72. } else { 100. };
        p.gradient(LinearGradient::vertical(
            rectangle(0., 0., 800., waterline),
            ink(colors.sky),
            ink(colors.horizon),
        ))?;
        if cover == 3 {
            for i in 1..53 {
                let x = (i * 131 % 800) as f64;
                let y = (i * 173 % 101) as f64;
                p.circle(
                    map(x, y),
                    (unit * (0.5 + f64::from(i % 4) * 0.24)) as f32,
                    glow.alpha(184).linear(),
                )?;
            }
        }
        for (r, alpha) in [(93., 20), (73., 30), (54., 255)] {
            p.circle(
                map(sun_x, sun_y),
                (r * unit) as f32,
                glow.alpha(alpha).linear(),
            )?;
        }
        for (x, y, w, alpha) in [
            (28., 47., 155., 85),
            (90., 53., 146., 92),
            (211., 77., 132., 98),
            (185., 82., 112., 65),
            (448., 118., 196., 106),
            (600., 47., 131., 94),
            (640., 54., 159., 92),
        ] {
            p.gradient(
                LinearGradient::horizontal(
                    rectangle(x, y, w, 2.6),
                    glow.alpha(0).linear(),
                    glow.alpha(alpha).linear(),
                )
                .radius(2.),
            )?;
        }
        p.mesh(
            if cover == 2 {
                &self.mountains
            } else {
                &self.hills
            },
            view,
            ink(colors.far),
        )?;
        p.mesh(&self.left, view, ink(colors.bank))?;
        p.mesh(&self.right, view, ink(colors.bank))?;
        for (x, y, sz) in [(291., 67., 1.), (319., 46., 0.68), (339., 69., 0.46)] {
            p.mesh(&self.bird, at(x, y, sz, sz), ink(colors.near))?;
        }
        let water = rectangle(0., waterline, 800., 300. - waterline);
        p.gradient(LinearGradient::vertical(
            water,
            ink(colors.horizon),
            ink(colors.water),
        ))?;
        self.shore(p, view, cover)?;
        // Short glints leave the water visible through the sun's reflection.
        for i in 0..84 {
            let y = 190. + f64::from(i * 17 % 106);
            let x = sun_x + f64::from(i * 43 % 91) - 46.;
            let w = f64::from(9 + i * 13 % 42);
            let alpha = (210. - (y - 190.) * 1.28) as u8;
            p.rounded_rect(RoundedRect::new(
                rectangle(x - w * 0.5, y, w, 1.6),
                1.,
                glow.alpha(alpha).linear(),
            ))?;
        }
        for i in 0..32 {
            let x = f64::from(i * 157 % 750);
            let y = 195. + f64::from(i * 19 % 100);
            p.quad(Quad {
                bounds: rectangle(x, y, f64::from(10 + i * 29 % 92), 1.4),
                color: Color::rgb(colors.forest).alpha(78).linear(),
            })?;
        }
        if cover == 0 || cover == 3 {
            p.mesh(
                &self.sail,
                at(392., 233., 0.84, -0.44),
                glow.alpha(70).linear(),
            )?;
            p.mesh(&self.sail, at(392., 224., 0.84, 0.84), ink(0xfff9df))?;
            p.line(Line::new(
                map(392., 181.),
                map(392., 227.),
                (1.65 * unit) as f32,
                ink(colors.near),
            ))?;
            p.line(Line::new(
                map(375., 229.),
                map(411., 229.),
                (5. * unit) as f32,
                ink(colors.near),
            ))?;
            p.line(Line::new(
                map(371., 227.),
                map(415., 227.),
                (2. * unit) as f32,
                ink(colors.near),
            ))?;
            p.line(Line::new(
                map(360., 236.),
                map(419., 236.),
                (1.5 * unit) as f32,
                glow.linear(),
            ))?;
        }
        let near = ink(colors.near);
        p.mesh(&self.island, at(-321., 335., 2.45, 5.1), near)?;
        p.mesh(&self.island, at(608., 324., 2.45, 4.2), near)?;
        for (x, y, s) in [
            (3., 307., 1.75),
            (40., 290., 1.34),
            (76., 286., 1.03),
            (118., 283., 0.77),
            (154., 287., 0.56),
            (185., 292., 0.42),
            (210., 301., 0.29),
            (714., 304., 0.62),
            (742., 298., 1.09),
            (773., 290., 0.72),
            (800., 289., 1.7),
        ] {
            let height = if cover == 1 { s * 1.37 } else { s };
            p.mesh(&self.pine, at(x, y, s * 0.93, height), near)?;
        }
        Ok(())
    }

    fn shore(
        &self,
        p: &mut Painter<'_>,
        view: CanvasTransform,
        cover: usize,
    ) -> Result<(), PaintError> {
        let forest = ink(palette(cover).forest);
        for (x, y, sx, sy) in [(-174., 194., 1.85, 2.6), (500., 197., 1.48, 1.35)] {
            let at = |u, v, s, t| {
                Affine::scale(s, t)
                    .then(Affine::translation(u, v))
                    .then(view)
            };
            p.mesh(&self.island, at(x, y, sx, sy), forest)?;
            for i in 1..72 {
                let u = f64::from(i * 351 % 252);
                let center = 1. - ((u - 128.) / 128.).abs();
                let h = f64::from(i * 17 % 27 + 10) * center * sy * 0.74;
                let size = if cover == 1 { h / 60. } else { h / 100. };
                if size > 0.03 {
                    p.mesh(
                        &self.pine,
                        at(x + u * sx, y - 2. * center * sy, size, size),
                        forest,
                    )?;
                }
            }
        }
        Ok(())
    }
}
