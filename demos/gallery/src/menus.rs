//! Three entry points to one set of actions, including nested submenus.
use crate::demo::{section, surface};
use std::f64::consts::TAU;
use zest::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct Rosette {
    petals: u8,
    ink: usize,
    rings: bool,
    grid: bool,
    star: bool,
}

impl Default for Rosette {
    fn default() -> Self {
        Self {
            petals: 12,
            ink: 0,
            rings: true,
            grid: false,
            star: false,
        }
    }
}

const INKS: [(&str, [u32; 4]); 6] = [
    ("Citrus", [0xffbe40, 0xff6042, 0xff3984, 0xfff4b0]),
    ("Papaya", [0xff7a23, 0xd43c54, 0xad2764, 0xffdf77]),
    ("Rose", [0xed3e78, 0xa739a5, 0x7036aa, 0xffb9cd]),
    ("Tide", [0x45ebcf, 0x14a8c9, 0x2165d1, 0xffefa0]),
    ("Glacier", [0x7993ff, 0x5157e9, 0x864cf1, 0xbffaff]),
    ("Forest", [0x98d64f, 0x0d9b85, 0x118270, 0xf8f197]),
];

#[derive(Clone, Copy)]
enum Action {
    Petals(u8),
    Ink(usize),
    Rings,
    Grid,
    Star,
    Reset,
    Copy,
}

type Item = MenuItem<Action>;

impl Rosette {
    fn petals(self) -> Item {
        Item::submenu(
            "Petals",
            [
                Item::submenu(
                    "Count",
                    [6, 8, 10, 12, 16, 20].map(|n| {
                        Item::new(format!("{n} petals"), Action::Petals(n))
                            .checked(self.petals == n)
                    }),
                ),
                Item::new("Pointed tips", Action::Star).checked(self.star),
            ],
        )
    }

    fn colors(self) -> [Item; 2] {
        let ink = |i: usize| Item::new(INKS[i].0, Action::Ink(i)).checked(i == self.ink);
        [
            Item::submenu("Warm", (0..3).map(ink)),
            Item::submenu("Cool", (3..6).map(ink)),
        ]
    }

    fn details(self) -> [Item; 2] {
        [
            Item::new("Outer ring", Action::Rings).checked(self.rings),
            Item::new("Grid lines", Action::Grid).checked(self.grid),
        ]
    }

    fn reset(self) -> Item {
        Item::new("Reset", Action::Reset).enabled(self != Self::default())
    }

    fn tools(self) -> [Item; 5] {
        [
            self.petals(),
            Item::submenu("Palette", self.colors()),
            Item::submenu("Details", self.details()),
            Item::separator(),
            self.reset(),
        ]
    }

    fn apply(&mut self, ui: &mut Ui<'_>, action: Option<Action>) {
        match action {
            Some(Action::Petals(n)) => self.petals = n,
            Some(Action::Ink(ink)) => self.ink = ink,
            Some(Action::Rings) => self.rings = !self.rings,
            Some(Action::Grid) => self.grid = !self.grid,
            Some(Action::Star) => self.star = !self.star,
            Some(Action::Reset) => *self = Self::default(),
            Some(Action::Copy) => ui.copy_text(self.recipe()),
            None => return,
        }
        ui.request_repaint();
    }

    fn recipe(self) -> String {
        format!(
            "{}   /   {} petals   /   {}",
            INKS[self.ink].0,
            self.petals,
            if self.star { "Pointed" } else { "Round" }
        )
    }

    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let small = ui.viewport().width < 540.;
        let mut theme = ui.theme();
        theme.control_height = 44.;
        let colors = theme.colors;
        let card = surface(ui)
            .padding(if small { 12. } else { 18. })
            .gap(if small { 8. } else { 12. });
        ui.with_theme(theme, |ui| {
            ui.panel(card, |ui| {
                let picked = ui.menu_bar([
                    Item::submenu(
                        "File",
                        [
                            Item::new("Copy recipe", Action::Copy),
                            Item::separator(),
                            self.reset(),
                        ],
                    ),
                    Item::submenu(
                        "Design",
                        [self.petals(), Item::submenu("Ink", self.colors())],
                    ),
                    Item::submenu("View", self.details()),
                ]);
                self.apply(ui, picked);
                ui.separator();

                let tools = |ui: &mut Ui<'_>, editor: &mut Self| {
                    ui.panel(Panel::column().padding_xy(12., 0.), |ui| {
                        section(ui, "Tools")
                    });
                    let picked = ui.vertical_menu(editor.tools());
                    editor.apply(ui, picked);
                };
                let preview = |ui: &mut Ui<'_>, editor: &mut Self| {
                    let settings = *editor;
                    let canvas = ui.canvas(
                        "Rosette",
                        Style {
                            height: Length::Percent(1.),
                            ..Default::default()
                        },
                        false,
                        move |p, info| settings.paint(p, info.bounds),
                    );
                    let picked = ui.context_menu(&canvas, editor.tools());
                    editor.apply(ui, picked);
                };
                if small {
                    ui.panel(Panel::column().height(184.).clip_rounded(10.), |ui| {
                        preview(ui, self)
                    });
                    ui.panel(Panel::column().gap(6.), |ui| tools(ui, self));
                } else {
                    let height = if ui.viewport().width >= 960. {
                        354.
                    } else {
                        300.
                    };
                    ui.panel(
                        Panel::row().height(height).align(Align::Stretch).gap(14.),
                        |ui| {
                            ui.panel(
                                Panel::column().width(164.).padding_xy(0., 12.).gap(14.),
                                |ui| tools(ui, self),
                            );
                            ui.panel(Panel::column().width(0.).grow().clip_rounded(10.), |ui| {
                                preview(ui, self)
                            });
                        },
                    );
                }
                ui.separator();
                ui.panel(Panel::row().gap(12.).padding_xy(6., 2.), |ui| {
                    let ink = INKS[self.ink].1;
                    ui.canvas(
                        "Current palette",
                        Style {
                            width: Length::Px(52.),
                            height: Length::Px(22.),
                            shrink: 0.,
                            ..Default::default()
                        },
                        false,
                        move |p, info| {
                            for (i, c) in ink.into_iter().enumerate() {
                                let center = Point::new(
                                    info.bounds.origin.x + 9. + 11. * i as f64,
                                    info.bounds.origin.y + 11.,
                                );
                                p.circle(center, 9., colors.surface.linear())?;
                                p.circle(center, 7.5, Color::rgb(c).linear())?;
                            }
                            Ok(())
                        },
                    );
                    ui.add(
                        Label::new(self.recipe())
                            .font(theme.caption)
                            .ellipsize()
                            .grow(),
                    );
                });
            })
        });
        if !small {
            ui.caption(
                "Right-click the rosette for the same tools. Use the arrow keys to explore a menu.",
            );
        }
    }

    fn paint(self, p: &mut Painter<'_>, bounds: Rect<Logical>) -> Result<(), PaintError> {
        let w = bounds.size.width;
        let h = bounds.size.height;
        let r = w.min(h) * 0.40;
        if r <= 0. {
            return Ok(());
        }
        let center = Point::new(bounds.origin.x + w * 0.5, bounds.origin.y + h * 0.5);
        let polar =
            |a: f64, d: f64| Point::new(center.x + a.sin() * d * r, center.y - a.cos() * d * r);
        let [gold, red, pink, ivory] = INKS[self.ink].1.map(Color::rgb);
        let dark = Color::rgb(0x10162f);
        p.fill_gradient(
            bounds,
            0.,
            &Gradient::radial(
                [0.5, 0.5],
                [0.64, 0.74],
                [
                    (0., Color::rgb(0x303868)),
                    (0.78, Color::rgb(0x192040)),
                    (1., dark),
                ],
            ),
        )?;
        if self.grid {
            let s = (r / 5.).max(10.);
            for i in 0..=(w.max(h) / s) as usize {
                let v = i as f64 * s;
                for sign in [-1., 1.] {
                    let x = center.x + sign * v;
                    let y = center.y + sign * v;
                    let ink = Color::WHITE.alpha(24).linear();
                    p.line(Line::new(
                        Point::new(x, bounds.origin.y),
                        Point::new(x, bounds.origin.y + h),
                        1.,
                        ink,
                    ))?;
                    p.line(Line::new(
                        Point::new(bounds.origin.x, y),
                        Point::new(bounds.origin.x + w, y),
                        1.,
                        ink,
                    ))?;
                }
            }
        }
        if self.rings {
            for i in 0..96 {
                let angle = f64::from(i) * TAU / 96.;
                if i % 8 == 0 {
                    p.line(Line::new(
                        polar(angle, 1.06),
                        polar(angle, 1.13),
                        1.7,
                        ivory.linear(),
                    ))?;
                } else {
                    p.circle(polar(angle, 1.09), 1.1, ivory.alpha(145).linear())?;
                }
            }
        }
        let n = f64::from(self.petals);
        // Three interleaved whorls of curved petals.
        for (layer, (size, outer, inner)) in
            [(1., red, pink), (0.80, gold, red), (0.52, ivory, gold)]
                .into_iter()
                .enumerate()
        {
            let mut triangles = Vec::with_capacity(48 * self.petals as usize);
            for i in 0..self.petals {
                let a = (f64::from(i) + 0.5 * (layer % 2) as f64) * TAU / n;
                let mut last = [center; 2];
                for j in 1..=24 {
                    // Sample the curved tip more densely than the middle.
                    let t = 0.5 - 0.5 * (std::f64::consts::PI * f64::from(j) / 24.).cos();
                    let width = (std::f64::consts::PI * t).sin().max(0.).powf(if self.star {
                        1.1
                    } else {
                        0.48
                    }) * 2.55
                        / n;
                    let a = a + (t - 0.5) * 1.05 / n;
                    let next = [polar(a - width, t * size), polar(a + width, t * size)];
                    triangles.extend([[last[0], next[0], next[1]], [last[0], next[1], last[1]]]);
                    last = next;
                }
            }
            let d = r * size;
            let area = Rect::from_xywh(center.x - d, center.y - d, d * 2., d * 2.);
            let fill = Gradient::radial(
                [0.5, 0.5],
                [0.5, 0.5],
                [(0., dark), (0.48, inner), (1., outer)],
            );
            p.fill_triangles_gradient(triangles, area, &fill)?;
        }
        p.circle(center, (r * 0.16) as f32, dark.linear())?;
        for i in 0..12 {
            p.circle(
                polar(f64::from(i) * TAU / 12., 0.115),
                (r * 0.018) as f32,
                ivory.linear(),
            )?;
        }
        p.circle(center, (r * 0.065) as f32, gold.linear())
    }
}
