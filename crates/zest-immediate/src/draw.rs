use super::*;
use zest_paint::{
    Line, RoundedRect, SrgbGradient, Triangle,
    path::{Path, PathMesh},
};

/// Доступ к списку команд одного слоя. Позиции задаются в логических пикселях
/// относительно экрана. Команды рисования не перемещают курсор компоновки.
#[derive(Clone, Copy)]
pub struct DrawListMut<'a> {
    pub(crate) ui: &'a Ui,
    pub(crate) layer: usize,
}

impl Ui {
    /// Применяет эффект к командам текущего окна как к одной группе.
    /// Фоновый и передний списки рисования остаются независимыми.
    pub fn with_layer<R>(&self, layer: Layer, f: impl FnOnce() -> R) -> Result<R, PaintError> {
        self.get_window_draw_list().with_layer(layer, f)
    }

    /// Задаёт общую непрозрачность группе виджетов текущего окна.
    pub fn with_opacity<R>(&self, opacity: f32, f: impl FnOnce() -> R) -> Result<R, PaintError> {
        self.with_layer(Layer::opacity(opacity), f)
    }

    /// Возвращает список команд слоя текущего окна.
    pub fn get_window_draw_list(&self) -> DrawListMut<'_> {
        DrawListMut {
            ui: self,
            layer: self.state.borrow().window().layer,
        }
    }
    /// Возвращает список фона, который рисуется перед окнами.
    pub fn get_background_draw_list(&self) -> DrawListMut<'_> {
        DrawListMut { ui: self, layer: 0 }
    }
    /// Возвращает передний список поверх окон и всплывающих меню.
    pub fn get_foreground_draw_list(&self) -> DrawListMut<'_> {
        DrawListMut { ui: self, layer: 3 }
    }
    /// Ограничивает рисование и наведение в замыкании прямоугольником от `a` до `b`.
    /// При `intersect = true` пересекает его с текущей областью, иначе заменяет её.
    pub fn with_clip_rect<R>(&self, a: V, b: V, intersect: bool, f: impl FnOnce() -> R) -> R {
        let dl = self.get_window_draw_list();
        dl.push_clip_rect(a, b, intersect);
        let v = f();
        dl.pop_clip_rect();
        v
    }
}

struct GroupScope<'a> {
    list: DrawListMut<'a>,
    start: usize,
    committed: bool,
}

impl Drop for GroupScope<'_> {
    fn drop(&mut self) {
        if !self.committed {
            self.list.ui.draw.borrow_mut().layers[self.list.layer].truncate(self.start);
        }
    }
}

impl<'a> DrawListMut<'a> {
    /// Собирает команды этого списка в один слой. Функция выполняется и
    /// при нулевой непрозрачности, чтобы сохранить ввод и раскладку.
    pub fn with_layer<R>(&self, layer: Layer, f: impl FnOnce() -> R) -> Result<R, PaintError> {
        layer.validate()?;
        let clip = self.clip();
        let mut scope = GroupScope {
            list: *self,
            start: self.ui.draw.borrow().layers[self.layer].len(),
            committed: false,
        };
        let result = f();
        if layer.opacity > 0. {
            let mut data = self.ui.draw.borrow_mut();
            let list = &mut data.layers[self.layer];
            if layer != Layer::IDENTITY && list.len() > scope.start {
                let children = list.split_off(scope.start);
                list.push((clip, Paint::Layer(layer, children)));
            }
            scope.committed = true;
        }
        Ok(result)
    }

    /// Смешивает перекрывающиеся фигуры до применения непрозрачности.
    pub fn with_opacity<R>(&self, opacity: f32, f: impl FnOnce() -> R) -> Result<R, PaintError> {
        self.with_layer(Layer::opacity(opacity), f)
    }

    fn clip(&self) -> Bounds {
        let state = self.ui.state.borrow();
        if let Some(&clip) = state.clips.last() {
            return clip;
        }
        if self.layer == 0 || self.layer == 3 {
            return rect([0.; 2], self.ui.io.display_size());
        }
        state.window().clip
    }
    /// Добавляет прямоугольник в стек отсечения интерфейса. При `intersect`
    /// использует пересечение с текущей областью. Завершите вызовом [Self::pop_clip_rect].
    pub fn push_clip_rect(&self, a: V, b: V, intersect: bool) {
        let mut clip = rect(a, b);
        if intersect {
            clip = self
                .clip()
                .intersection(&clip)
                .unwrap_or_else(|| rect(a, a));
        }
        self.ui.state.borrow_mut().clips.push(clip);
    }
    /// Снимает последнее явное ограничение рисования. Пустой стек остаётся без изменений.
    pub fn pop_clip_rect(&self) {
        self.ui.state.borrow_mut().clips.pop();
    }
    /// На время вызова пересекает отсечение текущего окна с прямоугольником от `a` до `b`.
    pub fn with_clip_rect<R>(&self, a: V, b: V, f: impl FnOnce() -> R) -> R {
        self.ui.with_clip_rect(a, b, true, f)
    }
    fn send(&self, paint: Paint) {
        let clip = self.clip();
        if !clip.is_empty() {
            self.ui.draw.borrow_mut().layers[self.layer].push((clip, paint));
        }
    }
    fn tint(&self, value: impl IntoColor) -> Color {
        let mut color = value.rgba();
        color[3] *= self.ui.style.borrow().alpha;
        if self.ui.state.borrow().disabled > 0 {
            color[3] *= self.ui.style.borrow().disabled_alpha;
        }
        color.map(|c| c.clamp(0., 1.))
    }
    /// Выбирает ближайший тексель для следующих изображений интерфейса.
    /// Значение `false` возвращает линейную фильтрацию.
    pub fn set_nearest(&self, v: bool) {
        self.ui.nearest.set(v);
    }
    /// Выводит часть текстуры между нормализованными координатами `lo` и `hi`
    /// в прямоугольник от `a` до `b`. Цвет `tint` умножается на цвет текстуры.
    pub fn add_image(&self, id: TextureId, a: V, b: V, lo: V, hi: V, tint: Color) {
        let uv = Rect::from_xywh(
            lo[0].into(),
            lo[1].into(),
            (hi[0] - lo[0]).into(),
            (hi[1] - lo[1]).into(),
        );
        self.send(Paint::Image {
            bounds: rect(a, b),
            uv,
            id,
            nearest: self.ui.nearest.get(),
            tint: self.tint(tint),
        });
    }
    /// Рисует текст текущим шрифтом от позиции `p` без автоматического переноса.
    pub fn add_text(&self, p: V, c: impl IntoColor, t: impl AsRef<str>) {
        self.text(
            self.ui.current_font(),
            self.ui.current_font_size(),
            p,
            c.rgba(),
            t.as_ref(),
            0.,
        );
    }
    /// Связывает список с гарнитурой и размером текста в логических пикселях.
    pub fn font<'f>(&self, font: &'f Font, size: f32) -> TextRun<'a, 'f> {
        TextRun {
            dl: *self,
            font,
            size,
        }
    }
    pub(crate) fn text(&self, font: &Font, size: f32, p: V, color: Color, text: &str, wrap: f32) {
        let clip = self.clip();
        let mut data = self.ui.draw.borrow_mut();
        let scale = data.scale;
        if clip.is_empty() || size <= 0. || scale <= 0. {
            return;
        }
        let px = (size * scale).round().clamp(1., 256.) as u32;
        let tint = self.tint(color);
        font.layout(text, size, wrap, |c, offset| {
            let pos = add(p, offset);
            if rect(sub(pos, [size; 2]), add(pos, [size * 2.; 2]))
                .intersection(&clip)
                .is_none()
            {
                return;
            }
            let Some(g) = data.atlas.glyph(font, c, px) else {
                return;
            };
            let origin = add(pos.map(|x| (x * scale).round()), g.offset).map(|x| x / scale);
            let bounds = rect(origin, add(origin, g.size.map(|x| x / scale)));
            let [w, h] = sub(g.uv1, g.uv0);
            let uv = Rect::from_xywh(g.uv0[0].into(), g.uv0[1].into(), w.into(), h.into());
            data.layers[self.layer].push((
                clip,
                Paint::Image {
                    bounds,
                    uv,
                    id: TextureId::default(),
                    nearest: true,
                    tint,
                },
            ));
        });
    }
    /// Настраивает прямоугольник по верхнему левому и нижнему правому углам.
    pub fn add_rect(&self, a: V, b: V, c: impl IntoColor) -> Shape<'a> {
        self.shape(Form::Box(a, b, 0.), c)
    }
    /// Настраивает отрезок между двумя экранными точками.
    pub fn add_line(&self, a: V, b: V, c: impl IntoColor) -> Shape<'a> {
        self.shape(Form::Line(a, b), c)
    }
    /// Настраивает окружность с центром `p` и радиусом `r`.
    pub fn add_circle(&self, p: V, r: f32, c: impl IntoColor) -> Shape<'a> {
        self.shape(Form::Box(sub(p, [r; 2]), add(p, [r; 2]), r), c)
    }
    /// Настраивает треугольник по трём вершинам.
    pub fn add_triangle(&self, a: V, b: V, c: V, col: impl IntoColor) -> Shape<'a> {
        self.shape(Form::Triangle([a, b, c]), col)
    }
    /// Принимает точки открытой ломаной. Для замыкания повторите первую точку в конце.
    pub fn add_polyline(&self, points: Vec<V>, c: impl IntoColor) -> Shape<'a> {
        self.shape(Form::Polyline(points), c)
    }
    /// Настраивает кубическую кривую Безье между `a` и `d` с управляющими точками `b` и `c`.
    pub fn add_bezier_curve(&self, a: V, b: V, c: V, d: V, col: impl IntoColor) -> Shape<'a> {
        let mut path = Path::builder();
        path.begin(pt(a));
        path.cubic_bezier_to(pt(b), pt(c), pt(d));
        path.end(false);
        self.shape(Form::Curve(path.build()), col)
    }
    /// Замыкает контур и заполняет многоугольник, в том числе невыпуклый.
    /// Пустой контур или ошибка триангуляции не добавляют команд.
    pub fn add_concave_poly_filled(&self, points: &[V], c: impl IntoColor) {
        let Some((a, rest)) = points.split_first() else {
            return;
        };
        let mut path = Path::builder();
        path.begin(pt(*a));
        for &p in rest {
            path.line_to(pt(p));
        }
        path.end(true);
        if let Ok(mesh) = PathMesh::fill(&path.build(), 0.1) {
            self.send(Paint::Path(mesh, self.tint(c)));
        }
    }
    /// Заполняет прямоугольник градиентом в sRGB. Цвета следуют по часовой стрелке
    /// от верхнего левого угла.
    pub fn add_rect_filled_multicolor(
        &self,
        a: V,
        b: V,
        tl: Color,
        tr: Color,
        br: Color,
        bl: Color,
    ) {
        let corners = [tl, tr, bl, br].map(|c| self.tint(c).map(|x| (x * 255.).round() as u8));
        self.send(Paint::Gradient(SrgbGradient::new(rect(a, b), corners)));
    }
    fn shape(&self, form: Form, c: impl IntoColor) -> Shape<'a> {
        Shape {
            dl: *self,
            form,
            color: self.tint(c),
            width: 1.,
            filled: false,
        }
    }
}
fn pt(p: V) -> lyon_tessellation::math::Point {
    zest_paint::path::point(p[0], p[1])
}

enum Form {
    Box(V, V, f32),
    Line(V, V),
    Triangle([V; 3]),
    Polyline(Vec<V>),
    Curve(Path),
}
/// Незавершённая команда фигуры. Вызовите [Self::build], чтобы записать её в слой.
#[must_use]
pub struct Shape<'a> {
    dl: DrawListMut<'a>,
    form: Form,
    color: Color,
    width: f32,
    filled: bool,
}
impl Shape<'_> {
    /// Включает заливку прямоугольника, круга или треугольника. По умолчанию рисуется контур.
    pub fn filled(mut self, value: bool) -> Self {
        self.filled = value;
        self
    }
    /// Задаёт неотрицательный радиус скругления прямоугольника в логических пикселях.
    pub fn rounding(mut self, r: f32) -> Self {
        if let Form::Box(_, _, ref mut radius) = self.form {
            *radius = r.max(0.);
        }
        self
    }
    /// Задаёт толщину штриха в логических пикселях. По умолчанию она равна единице.
    pub fn thickness(mut self, w: f32) -> Self {
        self.width = w;
        self
    }
    /// Добавляет фигуру в текущий слой с учётом действующего отсечения.
    pub fn build(self) {
        let Self {
            dl,
            form,
            color,
            width,
            filled,
        } = self;
        let stroke = |a, b| dl.send(Paint::Line(Line::new(point(a), point(b), width, color)));
        match form {
            Form::Box(a, b, r) => {
                let bounds = rect(a, b);
                if bounds.is_empty() {
                    return;
                }
                let shape = if filled {
                    RoundedRect::new(bounds, r, color)
                } else {
                    RoundedRect::new(bounds, r, [0.; 4]).border(width, color)
                };
                dl.send(Paint::Rect(shape));
            }
            Form::Line(a, b) => stroke(a, b),
            Form::Triangle(p) if filled => {
                dl.send(Paint::Triangle(Triangle::new(p.map(point), color)))
            }
            Form::Triangle([a, b, c]) => {
                stroke(a, b);
                stroke(b, c);
                stroke(c, a);
            }
            Form::Polyline(points) => {
                for edge in points.windows(2) {
                    stroke(edge[0], edge[1]);
                }
            }
            Form::Curve(p) => {
                if let Ok(mesh) = PathMesh::stroke(&p, width, 0.1) {
                    dl.send(Paint::Path(mesh, color));
                }
            }
        }
    }
}

/// Рисование текста конкретным шрифтом и размером без изменения темы.
pub struct TextRun<'a, 'f> {
    dl: DrawListMut<'a>,
    font: &'f Font,
    size: f32,
}
impl TextRun<'_, '_> {
    /// Рисует текст с заданной шириной переноса. При `wrap <= 0` автоматического переноса нет.
    /// Необязательное отсечение задаётся границами `[left, top, right, bottom]`.
    pub fn draw(
        &self,
        p: V,
        color: impl IntoColor,
        text: impl AsRef<str>,
        wrap: f32,
        clip: Option<[f32; 4]>,
    ) {
        let draw = || {
            self.dl
                .text(self.font, self.size, p, color.rgba(), text.as_ref(), wrap)
        };
        if let Some([x, y, r, b]) = clip {
            self.dl.with_clip_rect([x, y], [r, b], draw);
        } else {
            draw();
        }
    }
}

/// Цвет в виде четырёх компонент или упакованного числа `0xAABBGGRR`.
///
/// ```
/// use zest_immediate::IntoColor;
///
/// let red = 0xff00_00ff_u32;
/// assert_eq!(red.rgba(), [1., 0., 0., 1.]);
/// ```
pub trait IntoColor {
    /// Возвращает компоненты в порядке RGBA. Для байтовых каналов делит каждое значение на 255.
    fn rgba(self) -> [f32; 4];
}
impl IntoColor for [f32; 4] {
    fn rgba(self) -> Color {
        self
    }
}
impl IntoColor for u32 {
    fn rgba(self) -> Color {
        self.to_le_bytes().map(|v| f32::from(v) / 255.)
    }
}
