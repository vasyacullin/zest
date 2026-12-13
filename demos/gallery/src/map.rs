//! A million blocks share one interactive canvas. Only intersecting cells
//! generate geometry. Route coordinates stay in document units.
use crate::demo::{section, surface};
use zest::prelude::*;

const CITY: usize = 1024;
const BLOCK: Size<Canvas> = Size::new(56., 42.);
const ORIGIN: Point<Canvas> = Point::new(-28_672., -21_504.);
const INK: u32 = 0x172547;
const BLUE: u32 = 0x345bdc;
const PINK: u32 = 0xd33168;
const GOLD: u32 = 0xe78818;
const GREEN: u32 = 0x008371;

type Stop = (f64, f64);
const STATIONS: [(&str, Stop); 5] = [
    ("Central", (0., 0.)),
    ("West End", (-160., 0.)),
    ("Museum", (-80., -80.)),
    ("Harbor", (212., 80.)),
    ("Gardens", (0., 96.)),
];

const LINES: &[(u32, &[Stop])] = &[
    (
        BLUE,
        &[
            (-430., -96.),
            (-340., -96.),
            (-256., -96.),
            (-208., -48.),
            (-160., 0.),
            (-80., 0.),
            (0., 0.),
            (70., 0.),
            (132., 0.),
            (212., 80.),
            (277., 80.),
            (338., 80.),
            (418., 160.),
        ],
    ),
    (
        GOLD,
        &[
            (-430., 144.),
            (-310., 144.),
            (-240., 144.),
            (-160., 64.),
            (-160., 0.),
            (-80., -80.),
            (0., -80.),
            (65., -80.),
            (145., -160.),
            (204., -160.),
            (295., -251.),
        ],
    ),
    (
        GREEN,
        &[
            (-330., 275.),
            (-220., 165.),
            (-120., 165.),
            (-51., 96.),
            (0., 96.),
            (60., 96.),
            (120., 156.),
            (212., 156.),
            (212., 80.),
            (212., 8.),
            (212., -54.),
            (272., -114.),
            (348., -114.),
            (428., -194.),
        ],
    ),
    (
        PINK,
        &[
            (-80., -256.),
            (-80., -147.),
            (-80., -80.),
            (-40., -40.),
            (0., 0.),
            (0., 48.),
            (0., 96.),
            (0., 160.),
            (88., 248.),
        ],
    ),
];

pub struct Metro {
    camera: CanvasView,
    station: usize,
    pressed: Option<Point<Logical>>,
}
impl Default for Metro {
    fn default() -> Self {
        let mut camera = CanvasView::default();
        camera.set_zoom_range(0.5, 4.);
        Self {
            camera,
            station: 0,
            pressed: None,
        }
    }
}

impl Metro {
    pub fn ui(&mut self, ui: &mut Ui<'_>) {
        let narrow = ui.viewport().width < 660.;
        ui.panel(surface(ui), |ui| {
            ui.panel(Panel::row().wrap().gap(8.), |ui| {
                if !narrow {
                    section(ui, "Transit map");
                    ui.spacer();
                }
                if ui
                    .add(Button::new("−").named("Zoom out").width(38.))
                    .clicked()
                {
                    self.camera.set_zoom(self.camera.zoom() / 1.25);
                }
                ui.add(Label::new(format!("{:.0}%", self.camera.zoom() * 100.)).single_line());
                if ui
                    .add(Button::new("+").named("Zoom in").width(38.))
                    .clicked()
                {
                    self.camera.set_zoom(self.camera.zoom() * 1.25);
                }
                if ui
                    .add(Button::new("Reset").style(ButtonStyle::Quiet))
                    .clicked()
                {
                    *self = Self::default();
                }
            });

            let height = if narrow { 294. } else { 352. };
            let station = self.station;
            let labels = STATIONS.map(|(name, _)| {
                ui.canvas_text(name, Font::new(12., 700))
                    .expect("station label")
            });
            let sizes = labels.each_ref().map(CanvasText::size);
            let response = ui.panel(Panel::column().height(height).clip_rounded(12.), |ui| {
                ui.canvas_view(
                    "Transit network",
                    Style {
                        height: Length::Px(height),
                        shrink: 0.,
                        ..Style::default()
                    },
                    &mut self.camera,
                    move |p, info, map| {
                        paint_city(p, info, map)?;
                        draw_routes(p, map, station)?;
                        for (index, label) in labels.iter().enumerate() {
                            let Some(b) = label_box(map, index, station, label.size()) else {
                                continue;
                            };
                            let (bg, fg) = if index == station {
                                (Color::rgb(INK), Color::WHITE)
                            } else {
                                (Color::WHITE.alpha(240), Color::rgb(INK))
                            };
                            p.rounded_rect(RoundedRect::new(b, 5., bg.linear()))?;
                            label.paint(p, Point::new(b.origin.x + 7., b.origin.y + 4.), fg)?;
                        }
                        Ok(())
                    },
                )
            });
            if let Some(point) = response.press_position() {
                self.pressed = Some(point);
            }
            if let Some(point) = response.pointer_position()
                && let Some(start) = self.pressed
            {
                if (point.x - start.x).hypot(point.y - start.y) > 6. {
                    self.pressed = None;
                } else if response.clicked()
                    && let Some(b) = response.rect
                    && let Some(map) = self.camera.project(b, b)
                {
                    let picked = map.inverse.map(point);
                    if let Some(index) = (0..STATIONS.len()).find(|&i| {
                        let (x, y) = STATIONS[i].1;
                        (x - picked.x).hypot(y - picked.y) * map.zoom <= 16.
                            || label_box(map, i, station, sizes[i])
                                .is_some_and(|b| b.contains(point))
                    }) {
                        self.station = index;
                        ui.request_repaint();
                    }
                }
            }
            if !response.captured() {
                self.pressed = None;
            }

            ui.panel(Panel::row().wrap().gap(6.), |ui| {
                for (i, &(name, (x, y))) in STATIONS.iter().enumerate() {
                    let tab = Button::new(name).selected(self.station == i);
                    if ui.add_keyed(name, tab).clicked() {
                        self.station = i;
                        self.camera.set_center(Point::new(x, y));
                        ui.request_repaint();
                    }
                }
            });
        });
        let modifier = if cfg!(target_os = "macos") {
            "Command"
        } else {
            "Ctrl"
        };
        ui.caption(format!("Drag to pan. Pinch or hold {modifier} while scrolling to zoom. With the map focused, use the arrow keys and Page Up or Page Down."));
        ui.caption("1,048,576 city blocks  ·  One canvas  ·  Only visible blocks are drawn");
    }
}

type Draw = Result<(), PaintError>;

fn label_box(
    map: CanvasProjection,
    i: usize,
    selected: usize,
    size: Size<Logical>,
) -> Option<Rect<Logical>> {
    if map.zoom < 0.8 && i != selected {
        return None;
    }
    let (x, y) = STATIONS[i].1;
    let point = map.transform.map(Point::new(x, y));
    let (width, height) = (size.width + 14., size.height + 8.);
    let (dx, dy) = if i == selected {
        (17., -31. - height * 0.5)
    } else {
        match i {
            1 | 4 => (-width - 12., 12.),
            _ => (12., -height - 12.),
        }
    };
    Some(Rect::from_xywh(point.x + dx, point.y + dy, width, height))
}

fn paint_city(p: &mut Painter<'_>, info: CanvasInfo, map: CanvasProjection) -> Draw {
    p.quad(Quad {
        bounds: info.bounds,
        color: Color::rgb(0xfcfbf4).linear(),
    })?;
    let (xs, ys) = map.visible_cells(ORIGIN, BLOCK, CITY, CITY);
    for row in ys {
        for col in xs.clone() {
            let x = ORIGIN.x + col as f64 * BLOCK.width;
            let y = ORIGIN.y + row as f64 * BLOCK.height;
            let hash = (col * 2347 + row * 4211 + row * col * 179) % 941;
            let park = hash % 8 == 0;
            let tile = |dx, dy, w, h| map.screen_rect(Rect::from_xywh(x + dx, y + dy, w, h));
            let fill = if park {
                0xb3dabd
            } else {
                [0xe4e8eb, 0xdee5eb, 0xe9e9e6][hash % 3]
            };
            p.rounded_rect(RoundedRect::new(
                tile(2., 2., 52., 38.),
                4. * map.zoom as f32,
                Color::rgb(fill).linear(),
            ))?;
            if park {
                for (dx, dy) in [(14., 16.), (33., 20.), (23., 27.)] {
                    let center = map.transform.map(Point::new(x + dx, y + dy));
                    p.circle(center, 5. * map.zoom as f32, Color::rgb(0x95cca7).linear())?;
                }
            } else if map.zoom >= 0.8 {
                let site = match hash % 3 {
                    0 => tile(9., 9., 23., 24.),
                    1 => tile(26., 9., 21., 12.),
                    _ => tile(9., 18., 38., 14.),
                };
                p.rounded_rect(RoundedRect::new(
                    site,
                    2. * map.zoom as f32,
                    Color::rgb(0xd2dae2).linear(),
                ))?;
            }
        }
    }
    draw_river(p, map)
}

fn draw_river(p: &mut Painter<'_>, map: CanvasProjection) -> Draw {
    // Sample only the stretch near this view, with space for the banks.
    let top = map.visible.origin.y;
    let first = ((top - 36.) / 12.).floor() as i32;
    let last = ((top + map.visible.size.height + 36.) / 12.).ceil() as i32;
    let point = |i: i32| {
        let y = f64::from(i) * 12.;
        let x = 124. + (y / 59.).sin() * 39. + (y / 28.).sin() * 12.;
        map.transform.map(Point::new(x, y))
    };
    for (width, color) in [(47., 0xfcfbf4), (38., 0x91c9e9), (30., 0xa5d7f2)] {
        for i in first..last {
            p.line(Line::new(
                point(i),
                point(i + 1),
                width * map.zoom as f32,
                Color::rgb(color).linear(),
            ))?;
        }
    }
    Ok(())
}

fn draw_routes(p: &mut Painter<'_>, map: CanvasProjection, selected: usize) -> Draw {
    let point = |(x, y): Stop| map.transform.map(Point::new(x, y));
    let scale = (map.zoom as f32).sqrt().clamp(0.75, 1.6);
    let ink = Color::rgb(INK).linear();
    for &(color, stops) in LINES {
        for (width, stroke) in [(10., Color::WHITE), (6., Color::rgb(color))] {
            for edge in stops.windows(2) {
                p.line(Line::new(
                    point(edge[0]),
                    point(edge[1]),
                    width * scale,
                    stroke.linear(),
                ))?;
            }
        }
    }
    for &(color, stops) in LINES {
        for &at in stops {
            let station = STATIONS.iter().any(|&(_, s)| s == at);
            let (outer, inner, ring) = if station {
                (9., 6.2, ink)
            } else {
                (6., 3., Color::rgb(color).linear())
            };
            p.circle(point(at), outer * scale, ring)?;
            p.circle(point(at), inner * scale, Color::WHITE.linear())?;
        }
    }
    let stop = point(STATIONS[selected].1);
    let pin = |x, y| Point::new(stop.x + x, stop.y + y);
    p.circle(stop, 19. * scale, Color::rgb(INK).alpha(30).linear())?;
    p.triangle(Triangle::new(
        [pin(-10., -28.), pin(10., -28.), pin(0., -9.)],
        ink,
    ))?;
    p.circle(pin(0., -31.), 13., ink)?;
    p.circle(pin(0., -31.), 5., Color::rgb(0xffd34f).linear())
}
