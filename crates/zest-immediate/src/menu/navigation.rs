use super::*;

impl Menus {
    pub(super) fn same_group(&self, popups: &[Popup], row: Row) -> bool {
        let Some(owner) = popups.get(row.depth).and_then(|p| p.opener) else {
            return false;
        };
        self.rows
            .iter()
            .chain(&self.previous)
            .any(|r| r.id == owner && r.group == row.group)
    }

    fn hit(&self, target: Option<u64>, mouse: Point<Logical>) -> Option<Row> {
        self.rows.iter().rev().copied().find(|r| {
            r.enabled
                && r.window == target.unwrap_or(0)
                && r.visible.is_some_and(|clip| clip.contains(mouse))
        })
    }

    pub(crate) fn owns_hit(
        &self,
        popups: &[Popup],
        target: Option<u64>,
        mouse: Point<Logical>,
    ) -> bool {
        self.hit(target, mouse)
            .is_some_and(|row| self.same_group(popups, row))
    }

    pub(crate) fn finish(&mut self, popups: &mut Vec<Popup>) {
        // A header might be hidden or disabled by application code while
        // the popup is open. Never leave an invisible input blocker behind.
        if let Some(i) = popups.iter().position(|p| {
            p.opener.is_some_and(|id| {
                !self
                    .rows
                    .iter()
                    .any(|r| r.id == id && r.enabled && r.branch)
            })
        }) {
            popups.truncate(i);
        }
        if let Some((window, last)) = self.entering.take() {
            let mut children = self.rows.iter().filter(|r| r.window == window && r.enabled);
            if let Some(row) = if last {
                children.next_back()
            } else {
                children.next()
            } {
                self.focus = Some(row.id);
                self.reveal = true;
            }
        }
        if self.focus.is_some_and(|id| {
            !self.rows.iter().any(|r| {
                r.id == id && r.enabled && popups.iter().skip(r.depth).all(|p| p.opener.is_some())
            })
        }) {
            self.focus = popups.last().and_then(|p| p.opener);
        }
    }

    fn close_one(&mut self, popups: &mut Vec<Popup>) {
        self.focus = if let Some(opener) = popups.last().and_then(|p| p.opener) {
            popups.pop();
            Some(opener)
        } else {
            None
        };
        self.reveal = true;
    }

    fn adjacent(&self, row: Row, key: Key) -> Option<Row> {
        let mut siblings = self
            .rows
            .iter()
            .copied()
            .filter(|r| r.enabled && r.group == row.group);
        match key {
            Key::Home => siblings.next(),
            Key::End => siblings.next_back(),
            Key::LeftArrow | Key::UpArrow => siblings
                .rev()
                .cycle()
                .take(self.rows.len() + 1)
                .skip_while(|r| r.id != row.id)
                .nth(1),
            _ => siblings
                .cycle()
                .take(self.rows.len() + 1)
                .skip_while(|r| r.id != row.id)
                .nth(1),
        }
    }

    fn navigate(&mut self, popups: &mut Vec<Popup>, key: Key) {
        self.hover = None;
        self.reveal = true;
        if key == Key::F10 {
            if popups.iter().any(|p| p.opener.is_none()) {
                return;
            }
            popups.clear();
            self.focus = if self.focus.is_some() {
                None
            } else {
                let roots = || {
                    self.rows
                        .iter()
                        .filter(|r| r.enabled && r.depth == 0 && r.visible.is_some())
                };
                roots()
                    .find(|row| row.horizontal)
                    .or_else(|| roots().next())
                    .map(|r| r.id)
            };
            return;
        }
        if key == Key::Escape {
            self.escape_handled = popups.last().is_some_and(|p| p.opener.is_some());
            self.close_one(popups);
            return;
        }
        let Some(row) = self
            .rows
            .iter()
            .copied()
            .find(|r| Some(r.id) == self.focus && r.enabled)
        else {
            return;
        };
        if matches!(key, Key::Enter | Key::KeypadEnter | Key::Space)
            || row.branch
                && (row.horizontal && matches!(key, Key::UpArrow | Key::DownArrow)
                    || !row.horizontal && key == Key::RightArrow)
        {
            self.request = Some((row.id, key == Key::UpArrow));
            return;
        }
        if !row.horizontal && matches!(key, Key::LeftArrow | Key::RightArrow) {
            let bar = popups
                .first()
                .and_then(|p| p.opener)
                .and_then(|owner| self.rows.iter().find(|r| r.id == owner && r.horizontal));
            if let Some(bar) = bar
                && (row.depth == 1 || key == Key::RightArrow)
                && let Some(next) = self.adjacent(*bar, key)
            {
                popups.clear();
                self.focus = Some(next.id);
                if next.branch {
                    self.request = Some((next.id, false));
                }
            } else if key == Key::LeftArrow {
                self.close_one(popups);
            }
            return;
        }
        if (matches!(key, Key::Home | Key::End)
            || row.horizontal && matches!(key, Key::LeftArrow | Key::RightArrow)
            || !row.horizontal && matches!(key, Key::UpArrow | Key::DownArrow))
            && let Some(next) = self.adjacent(row, key)
        {
            self.focus = Some(next.id);
        }
    }

    fn track(&mut self, io: &Io, popups: &mut Vec<Popup>, target: Option<u64>) {
        if io.left_pressed() {
            self.hover = None;
            self.focus = None;
            return;
        }
        if popups.is_empty()
            || io.buttons.contains(&MouseButton::Left)
            || (io.mouse_delta() == [0.; 2] && self.hover.is_none())
        {
            return;
        }
        let last = self.hover.take();
        let Some(row) = self.hit(target, point(io.mouse)) else {
            return;
        };
        let sibling = self.same_group(popups, row);
        let inside = row.depth > 0
            && popups
                .get(row.depth - 1)
                .is_some_and(|p| p.id == row.window);
        if !sibling && !inside
            || popups
                .get(row.depth)
                .is_some_and(|p| p.opener == Some(row.id))
        {
            return;
        }
        if !sibling && !row.branch {
            self.focus = Some(row.id);
            return;
        }
        if row.depth == 0 && !row.branch {
            return;
        }
        let dwell = last
            .filter(|&(id, _)| id == row.id)
            .map_or(0., |(_, t)| t + io.dt);
        if row.depth != 0 && dwell < 0.16 {
            self.hover = Some((row.id, dwell));
            return;
        }
        popups.truncate(row.depth);
        self.focus = Some(row.id);
        if row.branch {
            self.request = Some((row.id, false));
        }
    }
}

impl Ui {
    pub(crate) fn begin_menus(&self) {
        let mut state = self.state.borrow_mut();
        let state = &mut *state;
        let menus = &mut state.menus;
        menus.request = None;
        menus.escape_handled = false;
        if menus.rows.is_empty() {
            return;
        }
        if !self.io.focused || state.blocked_click {
            menus.focus = None;
            menus.hover = None;
            if !self.io.focused
                && let Some(i) = state.popups.iter().position(|p| p.opener.is_some())
            {
                state.popups.truncate(i);
            }
        } else if let Some(key) = [
            Key::Escape,
            Key::F10,
            Key::Enter,
            Key::KeypadEnter,
            Key::Space,
            Key::LeftArrow,
            Key::RightArrow,
            Key::UpArrow,
            Key::DownArrow,
            Key::Home,
            Key::End,
        ]
        .into_iter()
        .find(|&key| {
            self.is_key_pressed_with_repeat(
                key,
                matches!(
                    key,
                    Key::LeftArrow | Key::RightArrow | Key::UpArrow | Key::DownArrow
                ),
            )
        })
        .filter(|_| {
            !self.io.want_text_input()
                && !self.io.key_alt()
                && !self.io.key_ctrl()
                && !self.io.key_super()
        }) {
            menus.navigate(&mut state.popups, key);
        } else {
            menus.track(&self.io, &mut state.popups, state.target);
        }
        std::mem::swap(&mut menus.rows, &mut menus.previous);
        menus.rows.clear();
    }
}
