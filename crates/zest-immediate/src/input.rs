use super::*;
use std::{cell::Cell, collections::HashSet};
use web_time::{Duration, Instant};
pub use winit::event::MouseButton;
use winit::{
    event::{Ime, MouseScrollDelta, WindowEvent},
    keyboard::{KeyCode, ModifiersState, PhysicalKey},
    window::{CursorIcon, Window},
};

/// Форма системного указателя для текущего кадра.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MouseCursor {
    /// Указатель над ссылкой или кнопкой.
    Hand,
    /// Перемещение во всех направлениях.
    ResizeAll,
    /// Изменение ширины.
    ResizeEW,
    /// Изменение высоты.
    ResizeNS,
    /// Текстовый курсор для выбора позиции ввода.
    TextInput,
}
/// Физические клавиши для команд независимо от языка ввода.
/// Символы текста читайте через [Io::input_chars].
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Key {
    /// Буквенная клавиша A в раскладке QWERTY.
    A,
    /// Буквенная клавиша B в раскладке QWERTY.
    B,
    /// Удаление символа слева.
    Backspace,
    /// Буквенная клавиша C в раскладке QWERTY.
    C,
    /// Буквенная клавиша D в раскладке QWERTY.
    D,
    /// Удаление символа справа.
    Delete,
    /// Стрелка вниз.
    DownArrow,
    /// Буквенная клавиша E в раскладке QWERTY.
    E,
    /// Переход к концу строки.
    End,
    /// Основная клавиша ввода.
    Enter,
    /// Клавиша знака равенства.
    Equal,
    /// Клавиша отмены.
    Escape,
    /// Буквенная клавиша F в раскладке QWERTY.
    F,
    /// Функциональная клавиша F1.
    F1,
    /// Функциональная клавиша F10.
    F10,
    /// Функциональная клавиша F11.
    F11,
    /// Функциональная клавиша F12.
    F12,
    /// Функциональная клавиша F2.
    F2,
    /// Функциональная клавиша F3.
    F3,
    /// Функциональная клавиша F4.
    F4,
    /// Функциональная клавиша F5.
    F5,
    /// Функциональная клавиша F6.
    F6,
    /// Функциональная клавиша F7.
    F7,
    /// Функциональная клавиша F8.
    F8,
    /// Функциональная клавиша F9.
    F9,
    /// Буквенная клавиша G в раскладке QWERTY.
    G,
    /// Буквенная клавиша H в раскладке QWERTY.
    H,
    /// Переход к началу строки.
    Home,
    /// Буквенная клавиша I в раскладке QWERTY.
    I,
    /// Клавиша вставки.
    Insert,
    /// Буквенная клавиша J в раскладке QWERTY.
    J,
    /// Буквенная клавиша K в раскладке QWERTY.
    K,
    /// Цифра 0 в основном ряду клавиш.
    Key0,
    /// Цифра 1 в основном ряду клавиш.
    Key1,
    /// Цифра 2 в основном ряду клавиш.
    Key2,
    /// Цифра 3 в основном ряду клавиш.
    Key3,
    /// Цифра 4 в основном ряду клавиш.
    Key4,
    /// Цифра 5 в основном ряду клавиш.
    Key5,
    /// Цифра 6 в основном ряду клавиш.
    Key6,
    /// Цифра 7 в основном ряду клавиш.
    Key7,
    /// Цифра 8 в основном ряду клавиш.
    Key8,
    /// Цифра 9 в основном ряду клавиш.
    Key9,
    /// Цифра 0 на цифровой панели.
    Keypad0,
    /// Цифра 1 на цифровой панели.
    Keypad1,
    /// Цифра 2 на цифровой панели.
    Keypad2,
    /// Цифра 3 на цифровой панели.
    Keypad3,
    /// Цифра 4 на цифровой панели.
    Keypad4,
    /// Цифра 5 на цифровой панели.
    Keypad5,
    /// Цифра 6 на цифровой панели.
    Keypad6,
    /// Цифра 7 на цифровой панели.
    Keypad7,
    /// Цифра 8 на цифровой панели.
    Keypad8,
    /// Цифра 9 на цифровой панели.
    Keypad9,
    /// Плюс на цифровой панели.
    KeypadAdd,
    /// Ввод на цифровой панели.
    KeypadEnter,
    /// Минус на цифровой панели.
    KeypadSubtract,
    /// Буквенная клавиша L в раскладке QWERTY.
    L,
    /// Левая клавиша Alt.
    LeftAlt,
    /// Стрелка влево.
    LeftArrow,
    /// Левая клавиша Ctrl.
    LeftCtrl,
    /// Левая клавиша Shift.
    LeftShift,
    /// Буквенная клавиша M в раскладке QWERTY.
    M,
    /// Минус в основном ряду цифр.
    Minus,
    /// Буквенная клавиша N в раскладке QWERTY.
    N,
    /// Буквенная клавиша O в раскладке QWERTY.
    O,
    /// Буквенная клавиша P в раскладке QWERTY.
    P,
    /// На страницу вниз.
    PageDown,
    /// На страницу вверх.
    PageUp,
    /// Клавиша точки.
    Period,
    /// Буквенная клавиша Q в раскладке QWERTY.
    Q,
    /// Буквенная клавиша R в раскладке QWERTY.
    R,
    /// Правая клавиша Alt.
    RightAlt,
    /// Стрелка вправо.
    RightArrow,
    /// Правая клавиша Ctrl.
    RightCtrl,
    /// Правая клавиша Shift.
    RightShift,
    /// Буквенная клавиша S в раскладке QWERTY.
    S,
    /// Клавиша косой черты.
    Slash,
    /// Пробел.
    Space,
    /// Буквенная клавиша T в раскладке QWERTY.
    T,
    /// Табуляция и переход между полями.
    Tab,
    /// Буквенная клавиша U в раскладке QWERTY.
    U,
    /// Стрелка вверх.
    UpArrow,
    /// Буквенная клавиша V в раскладке QWERTY.
    V,
    /// Буквенная клавиша W в раскладке QWERTY.
    W,
    /// Буквенная клавиша X в раскладке QWERTY.
    X,
    /// Буквенная клавиша Y в раскладке QWERTY.
    Y,
    /// Буквенная клавиша Z в раскладке QWERTY.
    Z,
}
impl Key {
    fn code(self) -> KeyCode {
        match self {
            Self::A => KeyCode::KeyA,
            Self::B => KeyCode::KeyB,
            Self::Backspace => KeyCode::Backspace,
            Self::C => KeyCode::KeyC,
            Self::D => KeyCode::KeyD,
            Self::Delete => KeyCode::Delete,
            Self::DownArrow => KeyCode::ArrowDown,
            Self::E => KeyCode::KeyE,
            Self::End => KeyCode::End,
            Self::Enter => KeyCode::Enter,
            Self::Equal => KeyCode::Equal,
            Self::Escape => KeyCode::Escape,
            Self::F => KeyCode::KeyF,
            Self::F1 => KeyCode::F1,
            Self::F10 => KeyCode::F10,
            Self::F11 => KeyCode::F11,
            Self::F12 => KeyCode::F12,
            Self::F2 => KeyCode::F2,
            Self::F3 => KeyCode::F3,
            Self::F4 => KeyCode::F4,
            Self::F5 => KeyCode::F5,
            Self::F6 => KeyCode::F6,
            Self::F7 => KeyCode::F7,
            Self::F8 => KeyCode::F8,
            Self::F9 => KeyCode::F9,
            Self::G => KeyCode::KeyG,
            Self::H => KeyCode::KeyH,
            Self::Home => KeyCode::Home,
            Self::I => KeyCode::KeyI,
            Self::Insert => KeyCode::Insert,
            Self::J => KeyCode::KeyJ,
            Self::K => KeyCode::KeyK,
            Self::Key0 => KeyCode::Digit0,
            Self::Key1 => KeyCode::Digit1,
            Self::Key2 => KeyCode::Digit2,
            Self::Key3 => KeyCode::Digit3,
            Self::Key4 => KeyCode::Digit4,
            Self::Key5 => KeyCode::Digit5,
            Self::Key6 => KeyCode::Digit6,
            Self::Key7 => KeyCode::Digit7,
            Self::Key8 => KeyCode::Digit8,
            Self::Key9 => KeyCode::Digit9,
            Self::Keypad0 => KeyCode::Numpad0,
            Self::Keypad1 => KeyCode::Numpad1,
            Self::Keypad2 => KeyCode::Numpad2,
            Self::Keypad3 => KeyCode::Numpad3,
            Self::Keypad4 => KeyCode::Numpad4,
            Self::Keypad5 => KeyCode::Numpad5,
            Self::Keypad6 => KeyCode::Numpad6,
            Self::Keypad7 => KeyCode::Numpad7,
            Self::Keypad8 => KeyCode::Numpad8,
            Self::Keypad9 => KeyCode::Numpad9,
            Self::KeypadAdd => KeyCode::NumpadAdd,
            Self::KeypadEnter => KeyCode::NumpadEnter,
            Self::KeypadSubtract => KeyCode::NumpadSubtract,
            Self::L => KeyCode::KeyL,
            Self::LeftAlt => KeyCode::AltLeft,
            Self::LeftArrow => KeyCode::ArrowLeft,
            Self::LeftCtrl => KeyCode::ControlLeft,
            Self::LeftShift => KeyCode::ShiftLeft,
            Self::M => KeyCode::KeyM,
            Self::Minus => KeyCode::Minus,
            Self::N => KeyCode::KeyN,
            Self::O => KeyCode::KeyO,
            Self::P => KeyCode::KeyP,
            Self::PageDown => KeyCode::PageDown,
            Self::PageUp => KeyCode::PageUp,
            Self::Period => KeyCode::Period,
            Self::Q => KeyCode::KeyQ,
            Self::R => KeyCode::KeyR,
            Self::RightAlt => KeyCode::AltRight,
            Self::RightArrow => KeyCode::ArrowRight,
            Self::RightCtrl => KeyCode::ControlRight,
            Self::RightShift => KeyCode::ShiftRight,
            Self::S => KeyCode::KeyS,
            Self::Slash => KeyCode::Slash,
            Self::Space => KeyCode::Space,
            Self::T => KeyCode::KeyT,
            Self::Tab => KeyCode::Tab,
            Self::U => KeyCode::KeyU,
            Self::UpArrow => KeyCode::ArrowUp,
            Self::V => KeyCode::KeyV,
            Self::W => KeyCode::KeyW,
            Self::X => KeyCode::KeyX,
            Self::Y => KeyCode::KeyY,
            Self::Z => KeyCode::KeyZ,
        }
    }
}

/// Ввод и параметры области рисования. Передайте события до вызова [Context::frame].
/// После [Context::render] одноразовые события, повторы и введённый текст очищаются.
#[derive(Default)]
pub struct Io {
    pub(crate) display: V,
    pub(crate) scale: f32,
    pub(crate) dt: f32,
    pub(crate) mouse: V,
    previous: Option<V>,
    delta: V,
    wheel: V,
    drag: Cell<V>,
    pub(crate) buttons: HashSet<MouseButton>,
    pressed: HashSet<MouseButton>,
    pub(crate) released: HashSet<MouseButton>,
    double: Option<MouseButton>,
    last: Option<(MouseButton, Instant, V)>,
    keys: HashSet<KeyCode>,
    typed: HashSet<KeyCode>,
    repeated: HashSet<KeyCode>,
    mods: ModifiersState,
    pub(crate) chars: String,
    pub(crate) text: Cell<bool>,
    editing: bool,
    pub(crate) capture: Cell<bool>,
    pub(crate) focused: bool,
}
impl Io {
    pub(crate) fn initial() -> Self {
        Self {
            scale: 1.,
            focused: true,
            ..Self::default()
        }
    }
    /// Размер области интерфейса в логических пикселях для встраивания без окна.
    pub fn set_display_size(&mut self, size: V) {
        self.display = size.map(|value| value.max(0.));
    }
    /// Ширина и высота области интерфейса в логических пикселях.
    pub fn display_size(&self) -> V {
        self.display
    }
    /// Сохраняет координаты указателя при снижении разрешения большой поверхности.
    pub fn fit_framebuffer(&mut self, width: u32, height: u32) {
        let [w, h] = self.display;
        if (w * self.scale).round() > width as f32 || (h * self.scale).round() > height as f32 {
            self.scale = (width as f32 / w.max(1.)).min(height as f32 / h.max(1.));
        }
    }
    /// Коэффициенты перевода логических координат в пиксели поверхности по обеим осям.
    pub fn display_framebuffer_scale(&self) -> V {
        [self.scale; 2]
    }
    pub(crate) fn tab_pressed(&self) -> bool {
        !self.key_ctrl() && !self.key_super() && self.typed.contains(&KeyCode::Tab)
    }
    /// Время между началами двух кадров в секундах.
    pub fn delta_time(&self) -> f32 {
        self.dt
    }
    /// Мгновенная частота кадров, обратная [Self::delta_time].
    pub fn framerate(&self) -> f32 {
        self.dt.recip()
    }
    /// Смещение указателя с начала предыдущего кадра в логических пикселях.
    pub fn mouse_delta(&self) -> V {
        self.delta
    }
    /// Последнее положение указателя относительно окна в логических пикселях.
    pub fn mouse_pos(&self) -> V {
        self.mouse
    }
    /// Накопленная вертикальная прокрутка в строках.
    pub fn mouse_wheel(&self) -> f32 {
        self.wheel[1]
    }
    /// Накопленная горизонтальная прокрутка в строках.
    pub fn mouse_wheel_h(&self) -> f32 {
        self.wheel[0]
    }
    /// Получил ли контекст признак удержания Ctrl.
    pub fn key_ctrl(&self) -> bool {
        self.mods.control_key()
    }
    /// Получил ли контекст признак удержания Shift.
    pub fn key_shift(&self) -> bool {
        self.mods.shift_key()
    }
    /// Получил ли контекст признак удержания Alt.
    pub fn key_alt(&self) -> bool {
        self.mods.alt_key()
    }
    /// Получил ли контекст признак удержания Super или Command.
    pub fn key_super(&self) -> bool {
        self.mods.super_key()
    }
    /// Запрошен ли текстовый ввод для активного редактора, включая ввод через IME.
    pub fn want_text_input(&self) -> bool {
        self.editing || self.text.get()
    }
    /// Редактор с собственным курсором запрашивает ввод на каждом кадре в фокусе.
    /// Запрос включает IME и виден обработчикам сочетаний клавиш до следующего кадра.
    pub fn request_text_input(&self) {
        self.text.set(true);
    }
    /// Учитывает повторы клавиш и текст, поступивший от IME без нажатия.
    pub fn has_keyboard_input(&self) -> bool {
        !self.repeated.is_empty() || !self.chars.is_empty()
    }
    /// Просит ли интерфейс направлять ему события мыши в текущем кадре.
    pub fn want_capture_mouse(&self) -> bool {
        self.capture.get()
    }
    /// Передаёт положение указателя в логических пикселях относительно окна.
    pub fn add_mouse_pos_event(&mut self, p: V) {
        self.mouse = p;
    }
    /// Перебирает введённые символы текущего кадра, сохраняя порядок событий.
    pub fn input_chars(&self) -> impl Iterator<Item = char> + '_ {
        self.chars.chars()
    }
    pub(crate) fn left_pressed(&self) -> bool {
        self.pressed.contains(&MouseButton::Left)
    }
    pub(crate) fn consume_click(&mut self) {
        self.pressed.remove(&MouseButton::Left);
        self.double = None;
        self.capture.set(true);
    }
    pub(crate) fn begin(&mut self) {
        self.delta = self.previous.map_or([0.; 2], |p| sub(self.mouse, p));
        self.previous = Some(self.mouse);
        self.capture.set(false);
        // Горячие клавиши обрабатываются и до отрисовки поля, которое уже в фокусе.
        self.editing = self.text.replace(false);
    }
    pub(crate) fn end(&mut self) {
        self.editing = false;
        self.pressed.clear();
        self.released.clear();
        self.double = None;
        self.typed.clear();
        self.repeated.clear();
        self.chars.clear();
        self.wheel = [0.; 2];
    }
    fn button(&mut self, b: MouseButton, down: bool) {
        if !down {
            self.buttons.remove(&b);
            self.released.insert(b);
            return;
        }
        self.pressed.insert(b);
        self.buttons.insert(b);
        self.drag.set(self.mouse);
        if let Some((prev, time, pos)) = self.last
            && prev == b
            && time.elapsed() < Duration::from_millis(420)
            && distance(self.mouse, pos) < 5.
        {
            self.double = Some(b);
            self.last = None;
        } else {
            self.last = Some((b, Instant::now(), self.mouse));
        }
    }
    /// Передать кнопку мыши из собственного цикла событий вместо winit.
    pub fn add_mouse_button_event(&mut self, button: MouseButton, down: bool) {
        self.button(button, down);
    }
    /// Передать физическую клавишу из собственного цикла событий. Повторное
    /// нажатие удерживаемой клавиши учитывается как автоповтор.
    pub fn add_key_event(&mut self, key: Key, down: bool) {
        let code = key.code();
        self.key_state(code, down, self.keys.contains(&code));
    }
    fn key_state(&mut self, code: KeyCode, down: bool, repeat: bool) {
        if !down {
            self.keys.remove(&code);
            return;
        }
        self.keys.insert(code);
        self.repeated.insert(code);
        if !repeat {
            self.typed.insert(code);
        }
    }
    fn key(&mut self, event: &winit::event::KeyEvent) {
        if let PhysicalKey::Code(code) = event.physical_key {
            let down = event.state.is_pressed();
            self.key_state(code, down, event.repeat);
            if !down {
                return;
            }
        }
        if let Some(text) = &event.text
            && (!self.key_ctrl() || self.key_alt())
            && !self.key_super()
        {
            self.chars.extend(text.chars().filter(|c| !c.is_control()));
        }
    }
}
fn distance(a: V, b: V) -> f32 {
    let [x, y] = sub(a, b);
    x.hypot(y)
}

/// Адаптер событий окна winit, системного указателя и метода ввода.
#[derive(Default)]
pub struct WinitPlatform {
    cursor: Option<MouseCursor>,
}
impl WinitPlatform {
    /// Обновляет масштаб и логический размер интерфейса по текущему окну.
    pub fn attach_window(&mut self, window: &Window, ctx: &mut Context) {
        let io = ctx.io_mut();
        io.scale = window.scale_factor() as f32;
        let size = window.inner_size().to_logical::<f32>(window.scale_factor());
        io.set_display_size([size.width, size.height]);
    }
    /// Синхронизирует размеры окна, указатель и разрешение на ввод через IME.
    pub fn prepare_render(&mut self, ctx: &mut Context, window: &Window) {
        self.attach_window(window, ctx);
        let next = ctx.ui.cursor.take();
        if self.cursor != next {
            self.cursor = next;
            window.set_cursor(match next {
                Some(MouseCursor::Hand) => CursorIcon::Pointer,
                Some(MouseCursor::TextInput) => CursorIcon::Text,
                Some(MouseCursor::ResizeAll) => CursorIcon::Move,
                Some(MouseCursor::ResizeEW) => CursorIcon::EwResize,
                Some(MouseCursor::ResizeNS) => CursorIcon::NsResize,
                None => CursorIcon::Default,
            });
        }
        window.set_ime_allowed(ctx.ui.io.want_text_input());
    }
    /// Передаёт событие текущего окна, преобразуя физические координаты в логические.
    pub fn handle_window_event(&mut self, ctx: &mut Context, window: &Window, event: &WindowEvent) {
        let io = ctx.io_mut();
        let scale = window.scale_factor();
        match event {
            WindowEvent::CursorMoved { position, .. } => {
                let p = position.to_logical::<f32>(scale);
                io.mouse = [p.x, p.y];
            }
            WindowEvent::CursorLeft { .. } if io.buttons.is_empty() => {
                io.mouse = [-1e6; 2];
                io.previous = None;
            }
            WindowEvent::MouseInput { button, state, .. } => io.button(*button, state.is_pressed()),
            WindowEvent::MouseWheel { delta, .. } => {
                let d = match delta {
                    MouseScrollDelta::LineDelta(x, y) => [*x, *y],
                    MouseScrollDelta::PixelDelta(p) => {
                        let p = p.to_logical::<f32>(scale);
                        [p.x / 40., p.y / 40.]
                    }
                };
                io.wheel = add(io.wheel, d);
            }
            WindowEvent::ModifiersChanged(m) => io.mods = m.state(),
            WindowEvent::KeyboardInput { event, .. } => io.key(event),
            WindowEvent::Ime(Ime::Commit(s)) => io.chars.push_str(s),
            WindowEvent::Focused(f) => {
                io.focused = *f;
                if !f {
                    io.keys.clear();
                    io.buttons.clear();
                    io.mods = ModifiersState::empty();
                    io.end();
                }
            }
            _ => {}
        }
    }
}
impl Ui {
    /// Ввод и параметры отображения текущего кадра.
    pub fn io(&self) -> &Io {
        &self.io
    }
    /// Удерживается ли физическая клавиша.
    pub fn is_key_down(&self, k: Key) -> bool {
        self.io.keys.contains(&k.code())
    }
    /// Было ли в этом кадре нажатие или автоповтор клавиши.
    pub fn is_key_pressed(&self, k: Key) -> bool {
        self.is_key_pressed_with_repeat(k, true)
    }
    /// Проверяет нажатие клавиши. При `repeat = false` учитывает только первое нажатие.
    pub fn is_key_pressed_with_repeat(&self, k: Key, repeat: bool) -> bool {
        let set = if repeat {
            &self.io.repeated
        } else {
            &self.io.typed
        };
        set.contains(&k.code())
    }
    /// Запрашивает форму указателя на этот кадр. `None` восстанавливает обычную стрелку.
    pub fn set_mouse_cursor(&self, c: Option<MouseCursor>) {
        self.cursor.set(c);
    }
    /// Нажали ли кнопку мыши в текущем кадре.
    pub fn is_mouse_clicked(&self, b: MouseButton) -> bool {
        self.io.pressed.contains(&b)
    }
    /// Распознано ли двойное нажатие этой кнопки.
    pub fn is_mouse_double_clicked(&self, b: MouseButton) -> bool {
        self.io.double == Some(b)
    }
    /// Удерживается ли кнопка мыши.
    pub fn is_mouse_down(&self, b: MouseButton) -> bool {
        self.io.buttons.contains(&b)
    }
    /// Удерживается ли кнопка после перемещения как минимум на четыре логических пикселя.
    pub fn is_mouse_dragging(&self, b: MouseButton) -> bool {
        self.is_mouse_down(b) && distance(self.io.mouse, self.io.drag.get()) >= 4.
    }
    /// Смещение от начала перетаскивания при удержании и в кадре отпускания.
    /// В остальное время возвращает нулевой вектор.
    pub fn mouse_drag_delta(&self, b: MouseButton) -> V {
        if self.is_mouse_down(b) || self.io.released.contains(&b) {
            sub(self.io.mouse, self.io.drag.get())
        } else {
            [0.; 2]
        }
    }
    /// При удержании кнопки переносит начало отсчёта смещения в текущую позицию указателя.
    pub fn reset_mouse_drag_delta(&self, b: MouseButton) {
        if self.is_mouse_down(b) {
            self.io.drag.set(self.io.mouse);
        }
    }
    /// Проверяет положение указателя в экранном прямоугольнике от `a` до `b`.
    /// Правая и нижняя границы исключены. Проверка не учитывает перекрытие окон.
    pub fn is_mouse_hovering_rect(&self, a: V, b: V) -> bool {
        rect(a, b).contains(point(self.io.mouse))
    }
}
