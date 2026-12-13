use crate::mobile::{Action, Bridge};
use objc2::{MainThreadMarker, MainThreadOnly, available, rc::Retained};
use objc2_foundation::{NSRange, NSString};
use objc2_ui_kit::UITextInput;
use objc2_ui_kit::{
    NSObjectUIAccessibility, UIAccessibilityIsVoiceOverRunning, UIApplication, UIButton, UIColor,
    UIFont, UILabel, UITextView, UIView,
};
use std::collections::HashMap;
use zest_widgets::Context;

enum Proxy {
    Label(Retained<UILabel>),
    Button(Retained<UIButton>),
}
impl Proxy {
    fn view(&self) -> &UIView {
        match self {
            Self::Label(v) => v,
            Self::Button(v) => v,
        }
    }
}
struct Field {
    id: u64,
    view: Retained<UITextView>,
    text: String,
    start: usize,
    end: usize,
}
#[derive(Default)]
pub(crate) struct Controls {
    bridge: Bridge,
    proxies: HashMap<u64, Proxy>,
    active: Option<Field>,
    voiceover: bool,
}
impl Controls {
    pub fn editing(&self) -> bool {
        self.active.is_some()
    }
    pub fn voiceover(&self) -> bool {
        self.voiceover
    }
    #[allow(deprecated)]
    pub fn publish(&mut self, ctx: &Context) {
        let Some(mtm) = MainThreadMarker::new() else {
            return;
        };
        let Some(window) = UIApplication::sharedApplication(mtm).keyWindow() else {
            return;
        };
        self.voiceover = UIAccessibilityIsVoiceOverRunning();
        let items = self.bridge.snapshot(ctx, 1.);
        let mut proxies = HashMap::new();
        let mut editing = false;
        for n in items {
            let [x, y, w, h] = n.bounds;
            let mut rect = window.bounds();
            rect.origin.x = x;
            rect.origin.y = y;
            rect.size.width = w;
            rect.size.height = h;
            let name = NSString::from_str(&n.name);
            if n.role == "TextField"
                && n.focused
                && let Some([a, b]) = n.selection
            {
                editing = true;
                let fresh = self.active.as_ref().is_none_or(|f| f.id != n.id);
                if fresh {
                    self.dismiss();
                    let view = UITextView::initWithFrame(UITextView::alloc(mtm), rect);
                    view.setSelectable(true);
                    view.setEditable(true);
                    view.setScrollEnabled(n.multiline);
                    view.setFont(Some(&UIFont::systemFontOfSize(n.font)));
                    let color = |[r, g, b, a]: [u8; 4]| {
                        UIColor::colorWithRed_green_blue_alpha(
                            r as f64 / 255.,
                            g as f64 / 255.,
                            b as f64 / 255.,
                            a as f64 / 255.,
                        )
                    };
                    view.setTextColor(Some(&color(n.color)));
                    view.setBackgroundColor(Some(&color(n.background)));
                    view.setAccessibilityLabel(Some(&name), mtm);
                    window.addSubview(&view);
                    self.active = Some(Field {
                        id: n.id,
                        view,
                        text: String::new(),
                        start: 0,
                        end: 0,
                    });
                }
                let f = self.active.as_mut().unwrap();
                f.view.setFrame(rect);
                let composing = f.view.markedTextRange().is_some();
                if !composing && (fresh || f.text != n.value) {
                    f.view.setText(Some(&NSString::from_str(&n.value)));
                    f.text = n.value;
                }
                if !composing && (fresh || (f.start, f.end) != (a.min(b), a.max(b))) {
                    f.start = a.min(b);
                    f.end = a.max(b);
                    f.view
                        .setSelectedRange(NSRange::new(f.start, f.end - f.start));
                }
                if fresh {
                    f.view.becomeFirstResponder();
                }
            } else if self.voiceover {
                let proxy = self.proxies.remove(&n.id).unwrap_or_else(|| {
                    let proxy = if matches!(
                        n.role.as_str(),
                        "Label" | "Heading" | "Image" | "ProgressBar" | "Canvas"
                    ) {
                        Proxy::Label(UILabel::new(mtm))
                    } else {
                        let button = UIButton::new(mtm);
                        if available!(ios = 15.0) {
                            button.setChangesSelectionAsPrimaryAction(true);
                        }
                        Proxy::Button(button)
                    };
                    window.addSubview(proxy.view());
                    proxy
                });
                let view = proxy.view();
                view.setFrame(rect);
                view.setIsAccessibilityElement(true, mtm);
                view.setAccessibilityLabel(Some(&name), mtm);
                let value = if let Some(c) = n.checked {
                    if c {
                        "On".to_string()
                    } else {
                        "Off".to_string()
                    }
                } else if let Some(r) = n.range {
                    r[2].to_string()
                } else {
                    n.value
                };
                view.setAccessibilityValue(Some(&NSString::from_str(&value)), mtm);
                if let Proxy::Button(button) = &proxy {
                    button.setEnabled(n.enabled);
                }
                proxies.insert(n.id, proxy);
            }
        }
        for proxy in self.proxies.values() {
            proxy.view().removeFromSuperview();
        }
        self.proxies = proxies;
        if !editing {
            self.dismiss();
        }
    }
    fn dismiss(&mut self) {
        if let Some(field) = self.active.take() {
            field.view.resignFirstResponder();
            field.view.removeFromSuperview();
        }
    }
    #[allow(deprecated)]
    pub fn poll(&mut self, ctx: &mut Context) -> bool {
        let mut changed = self.voiceover != UIAccessibilityIsVoiceOverRunning();
        if let Some(f) = self.active.as_mut()
            && f.view.markedTextRange().is_none()
        {
            let text = f.view.text().to_string();
            let sel = f.view.selectedRange();
            let start = sel.location;
            let end = start.saturating_add(sel.length);
            if (start, end) != (f.start, f.end) || text != f.text {
                let single = !ctx.scene().focused().is_some_and(|id| ctx.is_multiline(id));
                if single && text.contains('\n') {
                    f.view.setText(Some(&NSString::from_str(&f.text)));
                    f.view
                        .setSelectedRange(NSRange::new(f.start, f.end - f.start));
                    changed |= self.bridge.apply(
                        ctx,
                        Action {
                            id: f.id,
                            kind: "submit".into(),
                            ..Default::default()
                        },
                    );
                } else if self.bridge.apply(
                    ctx,
                    Action {
                        id: f.id,
                        kind: "edit".into(),
                        start,
                        end,
                        text: text.clone(),
                        ..Default::default()
                    },
                ) {
                    f.text = text;
                    f.start = start;
                    f.end = end;
                    changed = true;
                }
            }
        }
        for (&id, proxy) in &self.proxies {
            if let Proxy::Button(button) = proxy
                && button.isSelected()
            {
                button.setSelected(false);
                changed |= self.bridge.apply(
                    ctx,
                    Action {
                        id,
                        kind: "click".into(),
                        ..Default::default()
                    },
                );
            }
        }
        changed
    }
}
impl Drop for Controls {
    fn drop(&mut self) {
        self.dismiss();
        for proxy in self.proxies.values() {
            proxy.view().removeFromSuperview();
        }
    }
}
