//! Window-local menu groups and child popup windows.
use super::*;
use crate::popup::Popup;

mod navigation;
#[cfg(test)]
mod tests;

#[derive(Clone, Copy)]
struct Group {
    window: u64,
    id: u64,
    horizontal: bool,
    x: f32,
    next: Option<V>,
}

#[derive(Clone, Copy)]
struct Row {
    id: u64,
    window: u64,
    group: u64,
    depth: usize,
    horizontal: bool,
    enabled: bool,
    branch: bool,
    visible: Option<Bounds>,
}

#[derive(Default)]
pub(crate) struct Menus {
    groups: Vec<Group>,
    rows: Vec<Row>,
    previous: Vec<Row>,
    pub focus: Option<u64>,
    pub escape_handled: bool,
    request: Option<(u64, bool)>,
    entering: Option<(u64, bool)>,
    hover: Option<(u64, f32)>,
    reveal: bool,
}

impl Ui {
    /// Горизонтальная строка. Заголовки переносятся, если окно слишком узкое.
    /// Внутри используйте обычные menu и menu_item.
    #[track_caller]
    pub fn menu_bar<R>(&self, f: impl FnOnce() -> R) -> R {
        let _bar = self.begin_menu_bar();
        f()
    }

    /// Начинает горизонтальную группу меню. Удерживайте область до последнего пункта группы.
    #[track_caller]
    pub fn begin_menu_bar(&self) -> Scope<'_> {
        self.menu_group(true)
    }

    /// Вертикальный список со всплывающими подменю сбоку.
    #[track_caller]
    pub fn vertical_menu<R>(&self, f: impl FnOnce() -> R) -> R {
        let _menu = self.begin_vertical_menu();
        f()
    }

    /// Начинает вертикальную группу с боковыми подменю и собственной областью ключей.
    #[track_caller]
    pub fn begin_vertical_menu(&self) -> Scope<'_> {
        self.menu_group(false)
    }

    #[track_caller]
    fn menu_group(&self, horizontal: bool) -> Scope<'_> {
        let mut state = self.state.borrow_mut();
        let location = std::panic::Location::caller();
        let id = state.id((
            location.file(),
            location.line(),
            location.column(),
            horizontal,
        ));
        let window = state.window().id;
        let x = state.window().pos[0];
        state.ids.push(id);
        state.menus.groups.push(Group {
            window,
            id,
            horizontal,
            x,
            next: None,
        });
        self.scope(ScopeKind::Menu)
    }

    pub(crate) fn end_menu_group(&self) {
        let mut state = self.state.borrow_mut();
        state.menus.groups.pop();
        state.ids.pop();
    }

    /// Добавляет доступный пункт и сообщает о выборе мышью или клавиатурой.
    pub fn menu_item(&self, key: impl AsRef<str>) -> bool {
        self.menu_item_enabled_selected_no_shortcut(key, false, true)
    }

    /// Добавляет пункт с заданными доступностью и отметкой. Выбор закрывает цепочку всплывающих меню.
    pub fn menu_item_enabled_selected_no_shortcut(
        &self,
        key: impl AsRef<str>,
        selected: bool,
        enabled: bool,
    ) -> bool {
        let _disable = self.begin_disabled_with_cond(!enabled);
        let (item, _, invoke) = self.menu_row(key.as_ref(), false, selected);
        if invoke.is_some() {
            let mut state = self.state.borrow_mut();
            state.menus.focus = state
                .popups
                .first()
                .and_then(|p| p.opener)
                .or(Some(item.id));
            state.popups.clear();
            return true;
        }
        false
    }

    /// Переключает значение при выборе доступного пункта и сообщает об изменении.
    pub fn menu_item_toggle_no_shortcut(
        &self,
        key: impl AsRef<str>,
        value: &mut bool,
        enabled: bool,
    ) -> bool {
        let clicked = self.menu_item_enabled_selected_no_shortcut(key, *value, enabled);
        if clicked {
            *value = !*value;
        }
        clicked
    }

    /// Рисует заголовок и выполняет замыкание для открытого подменю.
    pub fn menu<R>(&self, key: impl AsRef<str>, f: impl FnOnce() -> R) -> Option<R> {
        let _scope = self.begin_menu(key)?;
        Some(f())
    }

    /// Рисует заголовок подменю. Если оно открыто, возвращает область для его пунктов.
    pub fn begin_menu(&self, key: impl AsRef<str>) -> Option<Scope<'_>> {
        let key = key.as_ref();
        let (item, row, invoke) = self.menu_row(key, true, false);
        let name = format!("##menu{}", item.id);
        let id = window_id(&name);
        let mut state = self.state.borrow_mut();
        let open = state
            .popups
            .get(row.depth)
            .is_some_and(|popup| popup.id == id);
        if !row.enabled || open && item.clicked {
            if open {
                state.popups.truncate(row.depth);
                state.menus.focus = Some(item.id);
            }
            return None;
        }
        if !open && invoke.is_none() {
            return None;
        }
        let [w, h] = self.io.display;
        let old = state.saved.get(&id).copied().unwrap_or_default();
        let size = [
            w.clamp(1., 224.),
            (if old.seen == 0 { 168. } else { old.size[1] })
                .min(h)
                .max(1.),
        ];
        let parent = state.window();
        let mut compact = false;
        let [x, y] = if row.horizontal {
            let y = if item.b[1] + size[1] + 2. <= h || h - item.b[1] >= item.a[1] {
                item.b[1] + 2.
            } else {
                item.a[1] - size[1] - 2.
            };
            [item.a[0], y]
        } else {
            let right = if parent.popup {
                parent.origin[0] + parent.size[0]
            } else {
                item.b[0]
            };
            let left = if parent.popup {
                parent.origin[0]
            } else {
                item.a[0]
            };
            let y = item.a[1] - self.style.borrow().window_padding[1];
            // Flipping a third column back over the first one would make
            // the first branch impossible to reach with a pointer.
            let fits = |x: f32| {
                x >= 0.
                    && x + size[0] <= w
                    && state
                        .windows
                        .iter()
                        .filter(|p| p.popup)
                        .all(|p| x >= p.origin[0] + p.size[0] || x + size[0] <= p.origin[0])
            };
            if fits(right + 2.) {
                [right + 2., y]
            } else if fits(left - size[0] - 2.) {
                [left - size[0] - 2., y]
            } else if parent.popup {
                compact = true;
                parent.origin
            } else {
                [left, item.b[1] + 2.]
            }
        };
        let origin = [
            x.clamp(0., (w - size[0]).max(0.)),
            y.clamp(0., (h - size[1]).max(0.)),
        ];
        if !open {
            state.popups.truncate(row.depth);
            state.popups.push(Popup {
                id,
                origin,
                opener: Some(item.id),
            });
            state.menus.entering = Some((id, invoke.unwrap_or(false)));
            state.menus.focus = Some(item.id);
            state.menus.reveal = true;
        } else {
            state.popups[row.depth].origin = origin;
        }
        drop(state);
        let scope = self
            .begin_modal_popup_config(name)
            .size(size, Condition::Always)
            .flags(WindowFlags::NO_TITLE_BAR | WindowFlags::NO_MOVE | WindowFlags::NO_RESIZE)
            .begin()?;
        if compact && self.menu_back(key) {
            let mut state = self.state.borrow_mut();
            state.popups.truncate(row.depth);
            state.menus.focus = Some(item.id);
            return None;
        }
        Some(scope)
    }

    fn menu_back(&self, key: &str) -> bool {
        // Pin Back to the top of the popup. Only the rows below it scroll.
        {
            let mut state = self.state.borrow_mut();
            let p = state.current();
            p.pos[1] += p.scroll;
        }
        let back = self.item(
            Some("##back"),
            [self.content_region_avail()[0], self.frame_height()],
        );
        if back.hovered {
            self.frame_box(back, StyleColor::Header);
        }
        self.caption(back, &format!("<  {}", label(key)), false);
        let mut state = self.state.borrow_mut();
        let p = state.current();
        let top = [p.origin[0], p.pos[1]];
        let bottom = add(p.origin, p.size);
        p.pos[1] -= p.scroll;
        p.line_end -= p.scroll;
        p.extent[1] -= p.scroll;
        // A popup owns its clip stack. end_window restores the parent stack.
        let clip = p
            .clip
            .intersection(&rect(top, bottom))
            .unwrap_or_else(|| rect(top, top));
        state.clips.push(clip);
        back.clicked
    }

    // The owner identity is always the actual row ID, including its scoped
    // occurrence. A repeated label in another branch cannot open this popup.
    fn menu_row(&self, key: &str, branch: bool, selected: bool) -> (Item, Row, Option<bool>) {
        let group = {
            let state = self.state.borrow();
            state
                .menus
                .groups
                .last()
                .copied()
                .filter(|g| g.window == state.window().id)
        };
        let horizontal = group.is_some_and(|g| g.horizontal);
        let width = if let Some(g) = group.filter(|g| g.horizontal) {
            let width =
                self.measure(label(key))[0] + self.style.borrow().frame_padding[0] * 2. + 12.;
            if let Some(next) = g.next {
                let state = self.state.borrow();
                let window = state.window();
                let edge = window.origin[0] + window.size[0] - window.pad[0];
                let pos = if next[0] + width <= edge {
                    next
                } else {
                    [g.x, window.pos[1]]
                };
                drop(state);
                self.set_cursor_screen_pos(pos);
            }
            width.min(self.content_region_avail()[0])
        } else {
            self.content_region_avail()[0].min(224.)
        };
        let mut item = self.item(Some(key), [width.max(1.), self.frame_height() + 4.]);
        let mut state = self.state.borrow_mut();
        if horizontal && let Some(g) = state.menus.groups.last_mut() {
            g.next = Some([item.b[0] + 2., item.a[1]]);
        }
        let window = state.window();
        let mut visible = window.clip.intersection(&rect(item.a, item.b));
        if let Some(clip) = state.clips.last() {
            visible = visible.and_then(|r| r.intersection(clip));
        }
        let row = Row {
            id: item.id,
            window: window.id,
            group: group.map_or(window.id, |g| g.id),
            horizontal,
            branch,
            visible,
            enabled: state.disabled == 0,
            depth: state.windows.iter().filter(|w| w.popup).count(),
        };
        let active = state.popups.get(row.depth).and_then(|p| p.opener) == Some(row.id);
        if !item.hovered
            && row.enabled
            && !state.blocked_click
            && state.bar_drag.is_none()
            && state.target.is_none_or(|id| id == row.window)
            && row
                .visible
                .is_some_and(|r| r.contains(point(self.io.mouse)))
            && state.menus.same_group(&state.popups, row)
        {
            self.io.capture.set(true);
            state.hovered = true;
            item.hovered = true;
            if self.io.left_pressed() {
                state.active = row.id;
            }
            item.clicked = state.active == row.id && self.io.released.contains(&MouseButton::Left);
            state.last = item;
        }
        let eligible = row.enabled
            && state
                .popups
                .iter()
                .skip(row.depth)
                .all(|p| p.opener.is_some());
        if eligible && (state.focus_next || state.menus.entering == Some((row.window, false))) {
            state.focus_next = false;
            state.menus.entering = None;
            state.menus.focus = Some(row.id);
            state.menus.reveal = true;
        }
        let focused = state.menus.focus == Some(row.id) && eligible;
        if focused && state.menus.reveal {
            let clip_top = state.clips.last().map_or(0., |c| c.origin.y as f32);
            let p = state.current();
            let min = (p.origin[1] + p.pad[1]).max(clip_top);
            let max = p.origin[1] + p.size[1] - p.pad[1];
            if item.a[1] < min {
                p.next_scroll = Some((p.scroll + item.a[1] - min).max(0.));
            } else if item.b[1] > max {
                p.next_scroll = Some(p.scroll + item.b[1] - max);
            }
            state.menus.reveal = false;
        }
        let request = state
            .menus
            .request
            .filter(|&(id, _)| id == row.id && eligible);
        let invoke = if item.clicked {
            Some(false)
        } else {
            request.map(|(_, last)| last)
        };
        state.menus.rows.push(row);
        drop(state);
        if active || focused || item.hovered || selected {
            self.frame_box(item, StyleColor::Header);
        }
        let mut title = item;
        if !horizontal {
            title.b[0] = (item.b[0] - 20.).max(title.a[0]);
        }
        self.caption(title, label(key), horizontal);
        if !horizontal && (branch || selected) {
            let dl = self.get_window_draw_list();
            let x = item.b[0] - 12.;
            let y = (item.a[1] + item.b[1]) * 0.5;
            let [a, b, c] = if branch {
                [[x - 2., y - 4.], [x + 2., y], [x - 2., y + 4.]]
            } else {
                [[x - 5., y], [x - 1., y + 3.], [x + 5., y - 4.]]
            };
            let ink = self.color(StyleColor::Text);
            dl.add_line(a, b, ink).thickness(1.6).build();
            dl.add_line(b, c, ink).thickness(1.6).build();
        }
        (item, row, invoke)
    }
}
