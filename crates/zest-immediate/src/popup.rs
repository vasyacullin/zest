use super::*;

pub(crate) struct Popup {
    pub id: u64,
    pub origin: V,
    pub opener: Option<u64>,
}

impl Ui {
    pub fn open_popup(&self, key: impl AsRef<str>) {
        let id = window_id(key.as_ref());
        let mut s = self.state.borrow_mut();
        let depth = s.windows.iter().filter(|w| w.popup).count();
        s.popups.truncate(depth);
        s.popups.push(Popup {
            id,
            origin: self.io.mouse,
            opener: None,
        });
    }
    pub fn close_current_popup(&self) {
        self.state.borrow_mut().popups.clear();
    }
    pub fn is_popup_open(&self, key: impl AsRef<str>) -> bool {
        self.state
            .borrow()
            .popups
            .iter()
            .any(|p| p.id == window_id(key.as_ref()))
    }
    pub fn is_popup_open_with_flags(&self, key: impl AsRef<str>, flags: PopupQueryFlags) -> bool {
        if flags.contains(PopupQueryFlags::ANY_POPUP) {
            !self.state.borrow().popups.is_empty()
        } else {
            self.is_popup_open(key)
        }
    }
    pub fn begin_modal_popup_config(&self, key: impl AsRef<str>) -> Window<'_> {
        let mut w = self.window(key);
        w.popup = true;
        w
    }
    pub fn begin_popup(&self, key: impl AsRef<str>) -> Option<Scope<'_>> {
        if !self.is_popup_open(&key) {
            return None;
        }
        if self.is_key_pressed(Key::Escape) && !self.state.borrow().menus.escape_handled {
            self.close_current_popup();
            return None;
        }
        self.begin_modal_popup_config(key)
            .flags(WindowFlags::NO_TITLE_BAR)
            .begin()
    }
    pub fn popup<R>(&self, key: impl AsRef<str>, f: impl FnOnce() -> R) -> Option<R> {
        let _scope = self.begin_popup(key)?;
        Some(f())
    }
    pub fn tooltip<R>(&self, f: impl FnOnce() -> R) -> Option<R> {
        if self.state.borrow().stationary < self.style.borrow().hover_delay_short {
            return None;
        }
        let mut w = self
            .window("##zest-tip")
            .position(add(self.io.mouse, [12., 18.]), Condition::Always);
        w.tooltip = true;
        w.build(f)
    }
    pub fn tooltip_text(&self, text: impl AsRef<str>) {
        self.tooltip(|| self.text(text));
    }
}
