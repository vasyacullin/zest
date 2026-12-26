use zest_widgets::prelude::*;

use std::time::Duration;
struct Message {
    id: u64,
    text: String,
    life: Duration,
    start: Option<Duration>,
}
/// Show after the main content so notifications paint above it.
#[derive(Default)]
pub struct Toast {
    next: u64,
    items: Vec<Message>,
}
impl Toast {
    /// Queue a message. Its lifetime starts on the first call to [Self::show] after insertion.
    pub fn push(&mut self, message: impl Into<String>, life: Duration) {
        self.items.push(Message {
            id: self.next,
            text: message.into(),
            life,
            start: None,
        });
        self.next += 1;
    }
    /// Whether the queue contains no messages, including any awaiting their first frame.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
    /// Draw dismissible messages at the top right, discard expired entries and
    /// schedule the next animation or expiration.
    pub fn show(&mut self, ui: &mut Ui<'_>, key: impl ToString) {
        let now = ui.time();
        let area = ui.content_rect();
        let w = area.size.width.min(340.);
        let c = ui.theme().colors;
        let mut y = area.origin.y + 12.;
        ui.push_id(key, |ui| {
            self.items.retain_mut(
                |Message {
                     id,
                     text,
                     life,
                     start,
                 }| {
                    let elapsed = now.saturating_sub(*start.get_or_insert(now));
                    if elapsed >= *life {
                        return false;
                    }
                    let left = *life - elapsed;
                    let fade = ui.theme().transition.min(*life / 2);
                    let t = if fade.is_zero() {
                        1.
                    } else {
                        (elapsed.min(left).as_secs_f32() / fade.as_secs_f32()).min(1.)
                    };
                    if t < 1. || left <= fade {
                        ui.request_repaint_after(Duration::from_millis(16).min(left));
                    } else {
                        ui.request_repaint_after(left - fade);
                    }
                    let x = area.origin.x + area.size.width - w + (1. - f64::from(t)).powi(2) * w;
                    let opacity = (255. * t) as u8;
                    let closed = ui
                        .panel_with(
                            *id,
                            Panel::row()
                                .absolute(x, y)
                                .width(w as f32)
                                .height(54.)
                                .padding_xy(10., 4.)
                                .radius(10.)
                                .background(c.raised.alpha(opacity))
                                .border(1., c.border.alpha(opacity)),
                            |ui, _| {
                                ui.add(
                                    Label::new(&*text)
                                        .color(c.text.alpha(opacity))
                                        .grow()
                                        .ellipsize(),
                                );
                                ui.add(Button::new("×").named("Dismiss").style(ButtonStyle::Quiet))
                                    .clicked()
                            },
                        )
                        .1;
                    y += 62.;
                    if closed {
                        ui.request_repaint();
                    }
                    !closed
                },
            );
        });
    }
}
