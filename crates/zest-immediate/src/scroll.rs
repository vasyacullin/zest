use super::*;

impl Panel {
    pub(crate) fn wheel(&mut self, ui: &Ui) {
        let step = ui.text_line_height() * 3.;
        let mut horizontal = ui.io.mouse_wheel_h();
        let vertical = ui.io.mouse_wheel();
        if ui.io.key_shift() && self.max_x > 0. {
            horizontal += vertical;
        } else {
            self.scroll = (self.scroll - vertical * step).clamp(0., self.max);
        }
        self.scroll_x = (self.scroll_x - horizontal * step).clamp(0., self.max_x);
    }
}

impl Ui {
    pub(crate) fn end_window(&self) {
        let mut s = self.state.borrow_mut();
        let mut p = s.windows.pop().expect("Парный вызов завершения окна ZEST");
        let mut size = p.size;
        let content = add(sub(p.extent, p.base()), p.pad);
        if p.auto {
            size = [
                content[0].clamp(20., self.io.display[0].max(20.)),
                content[1].clamp(10., self.io.display[1].max(10.)),
            ];
        }
        let max_x = if p.horizontal {
            (content[0] - size[0]).max(0.)
        } else {
            0.
        };
        let inset = if p.bars && max_x > 0. {
            self.style.borrow().scrollbar_size
        } else {
            0.
        };
        let max = (content[1] + inset - size[1]).max(0.);
        let seen = s.frame;
        let scroll = p.next_scroll.unwrap_or(p.scroll).min(max);
        s.saved.insert(
            p.id,
            Stored {
                origin: p.origin,
                size,
                scroll,
                scroll_x: p.scroll_x.min(max_x),
                max_x,
                max,
                seen,
            },
        );
        if !p.child {
            s.last = p.parent_item;
            s.clips = std::mem::take(&mut p.clips);
        }
        drop(s);
        if p.bars && !p.clip.is_empty() {
            self.scrollbar(&p, [max_x, max], [p.scroll_x, scroll]);
        }
        if p.child {
            self.dummy(size);
        }
    }
    fn scrollbar(&self, p: &Panel, max: V, scroll: V) {
        let width = self.style.borrow().scrollbar_size;
        for axis in 0..2 {
            if max[axis] <= 0. || width <= 0. {
                continue;
            }
            let cross = 1 - axis;
            let inset = if max[cross] > 0. { width } else { 0. };
            let length = p.size[axis] - inset;
            if length <= 0. {
                continue;
            }
            let mut start = p.origin;
            start[cross] += (p.size[cross] - width).max(0.);
            let mut end = add(p.origin, p.size);
            end[axis] -= inset;
            let Some(clip) = p.clip.intersection(&rect(start, end)) else {
                continue;
            };
            let thumb = (length * length / (length + max[axis])).max(8.).min(length);
            let range = length - thumb;
            let offset = self
                .track_thumb(p, axis, clip, [range, thumb])
                .unwrap_or(scroll[axis]);
            let dl = DrawListMut {
                ui: self,
                layer: p.layer,
            };
            dl.add_rect(start, end, self.color(StyleColor::ScrollbarBg))
                .filled(true)
                .build();
            start[axis] += range * (offset / max[axis]).clamp(0., 1.);
            end[axis] = start[axis] + thumb;
            dl.add_rect(start, end, self.color(StyleColor::ScrollbarGrab))
                .filled(true)
                .rounding(self.style.borrow().scrollbar_rounding)
                .build();
        }
    }
    fn track_thumb(&self, p: &Panel, axis: usize, clip: Bounds, [range, thumb]: V) -> Option<f32> {
        let mut s = self.state.borrow_mut();
        let popup_depth = s.windows.iter().filter(|w| w.popup).count() + usize::from(p.popup);
        s.stack.push(HitRegion {
            id: p.id,
            clip,
            layer: p.layer,
            popup_depth,
            scroll: Some(p.id),
            bar: Some(axis),
        });
        if s.bar_drag != Some((p.id, axis)) || range <= 0. {
            return None;
        }
        let fraction = ((self.io.mouse[axis] - p.origin[axis] - 0.5 * thumb) / range).clamp(0., 1.);
        let saved = s.saved.get_mut(&p.id)?;
        if axis == 0 {
            saved.scroll_x = fraction * saved.max_x;
            Some(saved.scroll_x)
        } else {
            saved.scroll = fraction * saved.max;
            Some(saved.scroll)
        }
    }
}
