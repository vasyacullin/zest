//! Anchor transient content above normal layout, within the owning window
//! or dialog. All choices are ordinary scene nodes with semantic identities.
use crate::{text::Run, ui::Visual, *};
use zest_core::semantics::{SemanticProperties, SemanticRole, SemanticValue};
use zest_paint::Shadow;

mod cascade;

/// A menu entry carrying an application action. Labels and enabled state
/// are checked again before an action is returned to the caller.
#[derive(Clone, Debug, PartialEq, Eq)]
#[must_use]
pub struct MenuItem<A> {
    entry: Entry,
    command: Command<A>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Command<A> {
    Action(A),
    Submenu(Vec<MenuItem<A>>),
    Separator,
}

impl<A> MenuItem<A> {
    /// Create a menu command that returns its action when chosen.
    pub fn new(label: impl Into<String>, action: A) -> Self {
        Self {
            entry: Entry::new(label.into()),
            command: Command::Action(action),
        }
    }

    /// A branch of the same menu. Empty branches and branches without any
    /// available commands are disabled automatically.
    pub fn submenu(label: impl Into<String>, items: impl IntoIterator<Item = Self>) -> Self {
        Self {
            entry: Entry::new(label.into()),
            command: Command::Submenu(items.into_iter().collect()),
        }
    }

    /// A visual divider that never receives focus or invokes a command.
    pub fn separator() -> Self {
        Self {
            entry: Entry::new(String::new()),
            command: Command::Separator,
        }
    }

    /// Display a check mark on a leaf command. The application owns the value.
    pub fn checked(mut self, checked: bool) -> Self {
        self.entry.checked = Some(checked);
        self
    }

    fn available(&self) -> bool {
        self.entry.enabled
            && match &self.command {
                Command::Action(_) => true,
                Command::Submenu(children) => children.iter().any(Self::available),
                Command::Separator => false,
            }
    }

    /// Control whether this command or branch can be selected.
    pub fn enabled(mut self, enabled: bool) -> Self {
        self.entry.enabled = enabled;
        self
    }
    /// Distinguish actions whose labels stay the same when their target changes.
    pub fn key(mut self, key: impl ToString) -> Self {
        self.entry.key = Some(key.to_string());
        self
    }
    /// Display a hint such as a keyboard shortcut. Binding stays with the
    /// application's normal command handling.
    pub fn hint(mut self, hint: impl ToString) -> Self {
        self.entry.hint = Some(hint.to_string());
        self
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    label: String,
    key: Option<String>,
    hint: Option<String>,
    enabled: bool,
    checked: Option<bool>,
}

impl Entry {
    fn new(label: String) -> Self {
        Self {
            label,
            enabled: true,
            key: None,
            hint: None,
            checked: None,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Choice,
    Button,
    Context,
    Horizontal,
    Vertical,
}

#[derive(Clone, Copy)]
struct Anchor {
    kind: Kind,
    pointer: Option<Point<Logical>>,
}
impl Anchor {
    fn rect(self, mut owner: Rect<Logical>) -> Rect<Logical> {
        if let Some(at) = self.pointer {
            owner.origin = at;
            owner.size.height = 0.;
        }
        owner
    }
}

pub(crate) struct Popup {
    pub owner: WidgetId,
    pub panel: WidgetId,
    body: PopupBody,
    anchor: Anchor,
}

enum PopupBody {
    Choices(Vec<(WidgetId, Entry)>),
    Actions(cascade::State),
}

impl Popup {
    pub fn reposition(
        &self,
        owner: Rect<Logical>,
        content: Rect<Logical>,
        build: &mut crate::ui::Build,
    ) -> bool {
        match &self.body {
            PopupBody::Actions(state) => state.reposition(self.anchor, owner, content, build),
            PopupBody::Choices(items) => {
                let node = build.nodes.get_mut(&self.panel).unwrap();
                let mut style = menu_panel(owner, content, node.theme, items.len()).style;
                style.scroll_offset = node.style.scroll_offset;
                if style == node.style {
                    return false;
                }
                node.style = style;
                true
            }
        }
    }
}

pub(crate) struct Menu {
    owner: WidgetId,
    anchor: Anchor,
    rect: Rect<Logical>,
    theme: Theme,
    body: MenuBody,
}

enum MenuBody {
    Choices {
        items: Vec<Entry>,
        selected: usize,
        focus: Option<usize>,
    },
    Actions(cascade::Open),
}

pub(crate) struct Tip {
    owner: WidgetId,
    rect: Rect<Logical>,
    text: String,
    theme: Theme,
}

/// A single-selection menu. Selection is an index into the options in display
/// order. Empty options disable the control. An invalid index shows a placeholder
/// until the user selects a value.
#[must_use]
pub struct ComboBox<'a> {
    index: &'a mut usize,
    name: String,
    options: Vec<String>,
    width: Option<f32>,
    placeholder: String,
}

impl<'a> ComboBox<'a> {
    /// Bind the zero-based selection index and copy option labels in display order.
    pub fn new(
        name: impl Into<String>,
        index: &'a mut usize,
        options: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Self {
        Self {
            index,
            name: name.into(),
            options: options.into_iter().map(|v| v.as_ref().to_owned()).collect(),
            width: None,
            placeholder: "Choose…".into(),
        }
    }
    /// Set the closed control's width in logical pixels.
    pub fn width(mut self, width: f32) -> Self {
        self.width = Some(width);
        self
    }
    /// Show this text when the selected index is outside the available options.
    pub fn placeholder(mut self, text: impl Into<String>) -> Self {
        self.placeholder = text.into();
        self
    }
}

fn dropdown_style(theme: Theme, width: Option<f32>) -> Style {
    Style {
        width: width.map_or(Length::Auto, Length::Px),
        height: Length::Px(theme.control_height),
        shrink: 0.0,
        padding: Edges {
            left: 13.0,
            right: 38.0,
            ..Default::default()
        },
        ..Default::default()
    }
}

impl Widget for ComboBox<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        let mut response = ui.enabled(!self.options.is_empty(), |ui| {
            ui.interact(SemanticRole::ComboBox, &self.name)
        });
        let count = self.options.len();
        let (open, picked) = if let Some(anchor) = ui.menu_anchor(&response, Kind::Choice) {
            let choices = self.options.iter().cloned().map(Entry::new).collect();
            ui.options(&response, anchor, choices, *self.index)
        } else {
            (false, None)
        };
        if let Some(i) = picked
            && *self.index != i
        {
            *self.index = i;
            response.mark_changed();
        }
        let selected = self.options.get(*self.index).cloned();
        let text = Run::new(
            selected.clone().unwrap_or(self.placeholder),
            ui.theme().body,
        );
        let style = dropdown_style(ui.theme(), self.width);
        ui.semantics(
            &response.id,
            SemanticProperties::default().value(SemanticValue::Choice {
                selected,
                expanded: open,
            }),
        );
        ui.enabled(count > 0, |ui| {
            ui.install(&response.id, style, Visual::ComboBox(open), Some(text))
        });
        response
    }
}

impl Ui<'_> {
    /// Add a [ComboBox] that writes the chosen option index back to `index`.
    #[track_caller]
    pub fn combo_box(
        &mut self,
        name: impl Into<String>,
        index: &mut usize,
        options: impl IntoIterator<Item = impl AsRef<str>>,
    ) -> Response {
        self.add(ComboBox::new(name, index, options))
    }

    /// A dropdown of application actions. Use a stable key for repeated buttons.
    #[track_caller]
    pub fn menu_button<A>(
        &mut self,
        name: impl Into<String>,
        items: impl IntoIterator<Item = MenuItem<A>>,
    ) -> Option<A> {
        let items: Vec<_> = items.into_iter().collect();
        let enabled = items.iter().any(MenuItem::available);
        let name = name.into();
        self.push_id_ref(&crate::ui::call_site(), |ui| {
            ui.enabled(enabled, |ui| {
                let response = ui.interact(SemanticRole::Button, &name);
                let (expanded, chosen) = ui.actions(&response, Kind::Button, items);
                ui.semantics(
                    &response.id,
                    SemanticProperties::default().value(SemanticValue::Expanded(expanded)),
                );
                let text = Run::new(name, Font::new(ui.theme.body.size, 620));
                ui.install(
                    &response.id,
                    dropdown_style(ui.theme(), None),
                    Visual::ComboBox(expanded),
                    Some(text),
                );
                chosen
            })
        })
    }

    /// Attach a menu to an existing control or region. Right-click, the
    /// keyboard menu key and Shift+F10 all request the same menu.
    /// Declare this next to the owner every frame, including while it is open.
    pub fn context_menu<A>(
        &mut self,
        owner: &Response,
        items: impl IntoIterator<Item = MenuItem<A>>,
    ) -> Option<A> {
        self.build.context_menus.insert(owner.id.clone());
        self.actions(owner, Kind::Context, items).1
    }

    fn actions<A>(
        &mut self,
        owner: &Response,
        kind: Kind,
        items: impl IntoIterator<Item = MenuItem<A>>,
    ) -> (bool, Option<A>) {
        let Some(anchor) = self.menu_anchor(owner, kind) else {
            return (false, None);
        };
        self.open_actions(owner, anchor, items)
    }

    // Do not pull from a lazy action iterator on closed context menus.
    fn menu_anchor(&self, owner: &Response, kind: Kind) -> Option<Anchor> {
        if let Some(last) = self
            .previous
            .popup
            .filter(|p| p.owner == owner.id && p.anchor.kind == kind)
        {
            return Some(last.anchor);
        }
        let pointer = match kind {
            Kind::Context => Some(owner.input.actions.iter().find_map(|a| match a {
                crate::input::Action::ContextMenu(p) => Some(*p),
                _ => None,
            })?),
            _ if owner.clicked() || owner.key_pressed(Key::Down) || owner.key_pressed(Key::Up) => {
                None
            }
            _ => return None,
        };
        Some(Anchor { kind, pointer })
    }

    // Menu items are declared in a late overlay. Consume their pending input
    // here, at the original call site, so application actions run just once.
    fn options(
        &mut self,
        owner: &Response,
        anchor: Anchor,
        items: Vec<Entry>,
        selected: usize,
    ) -> (bool, Option<usize>) {
        let last = self
            .previous
            .popup
            .filter(|p| p.owner == owner.id && p.anchor.kind == anchor.kind);
        let enabled = self.enabled && self.build.nodes.get(&owner.id).is_none_or(|n| n.enabled);
        let mut open = enabled
            && owner.rect.is_some()
            && !self.build.blurred
            && !self.build.escape
            && items.iter().any(|item| item.enabled);
        let mut picked = None;
        let mut focus = None;
        if let Some(popup) = last {
            let PopupBody::Choices(options) = &popup.body else {
                return (false, None);
            };
            let panel = self
                .previous
                .layout
                .and_then(|l| l.visible_bounds(&popup.panel));
            // Never transfer a queued gesture to a replacement command.
            if self
                .build
                .press
                .is_some_and(|p| !panel.is_some_and(|r| r.contains(p)))
                || !options.iter().map(|(_, entry)| entry).eq(&items)
            {
                open = false;
            }
            if open {
                for (index, (id, entry)) in options.iter().enumerate() {
                    let Some(input) = self.build.input.get(id).filter(|_| entry.enabled) else {
                        continue;
                    };
                    if !input.activations.is_empty() {
                        picked = Some(index);
                        open = false;
                        break;
                    }
                    for action in &input.actions {
                        if let crate::input::Action::Key(key, _) = action {
                            let from = focus.unwrap_or(index);
                            let count = items.len();
                            focus = match key {
                                Key::Up => (0..count)
                                    .map(|i| (from + count - 1 - i) % count)
                                    .find(|i| items[*i].enabled),
                                Key::Down => (1..=count)
                                    .map(|i| (from + i) % count)
                                    .find(|i| items[*i].enabled),
                                Key::Home => items.iter().position(|item| item.enabled),
                                Key::End => items.iter().rposition(|item| item.enabled),
                                _ => focus,
                            };
                        }
                    }
                }
            }
        } else if open {
            focus = Some(selected)
                .filter(|&i| items.get(i).is_some_and(|item| item.enabled))
                .or_else(|| {
                    if owner.key_pressed(Key::Up) {
                        items.iter().rposition(|item| item.enabled)
                    } else {
                        items.iter().position(|item| item.enabled)
                    }
                });
        }
        if open && let Some(rect) = owner.rect {
            self.build.menu = Some(Menu {
                owner: owner.id.clone(),
                anchor,
                rect,
                body: MenuBody::Choices {
                    items,
                    selected,
                    focus,
                },
                theme: self.theme(),
            });
        }
        if last.is_some() && !open {
            self.request_repaint();
        }
        (open, picked)
    }

    /// A noninteractive hint shown on hover. It can escape an ancestor's clip.
    pub fn tooltip(&mut self, anchor: &Response, text: impl Into<String>) {
        if anchor.hovered()
            && let Some(rect) = anchor.rect
        {
            self.build.tip = Some(Tip {
                owner: anchor.id.clone(),
                rect,
                text: text.into(),
                theme: self.theme(),
            });
        }
    }

    // Mount after all siblings. Inside a dialog, a menu joins the backdrop
    // beside the scrollable content, preserving the nested modal focus stack.
    pub(crate) fn finish_overlays(&mut self, scope: Option<&WidgetId>) {
        let belongs = |id: &WidgetId| scope.is_none_or(|root| id.is_descendant_of(root));
        if let Some(menu) = self.build.menu.take().filter(|m| belongs(&m.owner)) {
            self.with_theme(menu.theme, |ui| ui.show_menu(menu));
        } else if let Some(tip) = self.build.tip.take().filter(|t| belongs(&t.owner)) {
            self.with_theme(tip.theme, |ui| ui.show_tip(tip));
        }
    }

    fn show_menu(&mut self, menu: Menu) {
        let MenuBody::Choices {
            items,
            selected,
            focus,
        } = menu.body
        else {
            return self.show_actions(menu);
        };
        let panel = menu_panel(menu.rect, self.content_rect(), self.theme(), items.len());
        let (panel, items) =
            self.panel_node("choice-list", panel, None, SemanticRole::Group, |ui, _| {
                items
                    .into_iter()
                    .enumerate()
                    .map(|(index, entry)| {
                        let option = ui.add_keyed(
                            index,
                            Button::new(&entry.label).selected(index == selected),
                        );
                        if focus == Some(index) {
                            ui.request_focus(&option.id);
                        }
                        (option.id, entry)
                    })
                    .collect()
            });
        self.build.popup = Some(Popup {
            owner: menu.owner,
            panel,
            body: PopupBody::Choices(items),
            anchor: menu.anchor,
        });
    }

    fn show_tip(&mut self, tip: Tip) {
        let theme = self.theme();
        let Rect { origin, size } = self.content_rect();
        let width = (tip.text.chars().count() as f64 * 8.0 + 24.0)
            .min(280.0)
            .min((size.width - 12.0).max(1.0));
        let x = (tip.rect.origin.x - origin.x).clamp(6.0, (size.width - width - 6.0).max(6.0));
        let top = tip.rect.origin.y - origin.y;
        let below = top + tip.rect.size.height + 6.0;
        let lines = (tip.text.chars().count() as f64 * 8.0 / (width - 20.0).max(1.0)).ceil();
        let height = lines * f64::from(theme.caption.size) * 1.5 + 16.0;
        let y = if below + height < size.height {
            below
        } else {
            (top - height - 6.0).max(4.0)
        };
        self.panel_with_ref(
            "hint",
            Panel::column()
                .width(width as f32)
                .absolute(x + origin.x, y + origin.y)
                .background(theme.colors.text)
                .shadow(Shadow::new(12., Color::BLACK.alpha(70).linear()).offset(0., 3.))
                .radius(theme.radius)
                .padding_xy(10.0, 7.0),
            |ui, _| {
                ui.add(
                    Label::new(tip.text)
                        .font(theme.caption)
                        .color(theme.colors.surface),
                );
            },
        );
    }
}

// Absolute menus can be positioned again after the initial layout pass without
// rerunning any application callbacks, even on a window resize.
pub(crate) fn menu_panel(
    anchor: Rect<Logical>,
    content: Rect<Logical>,
    theme: Theme,
    count: usize,
) -> Panel {
    let size = content.size;
    let y0 = anchor.origin.y - content.origin.y;
    let y1 = y0 + anchor.size.height;
    let above = (y0 - 10.0).max(0.0);
    let below = (size.height - y1 - 10.0).max(0.0);
    let width = anchor
        .size
        .width
        .max(160.0)
        .min((size.width - 12.0).max(0.0));
    let h = f64::from(theme.control_height) * count.min(7) as f64 + 12.0;
    let height = h
        .min(above.max(below).max(60.0))
        .min((size.height - 12.0).max(0.0));
    let y = if below >= h || below >= above {
        y1 + 4.0
    } else {
        y0 - height - 4.0
    };
    menu_surface(theme, height < h || count > 7)
        .absolute(
            content.origin.x
                + (anchor.origin.x - content.origin.x)
                    .clamp(6.0, (size.width - width - 6.0).max(6.0)),
            content.origin.y + y.clamp(6.0, (size.height - height - 6.0).max(6.0)),
        )
        .width(width as f32)
        .height(height as f32)
}

fn menu_surface(theme: Theme, overflow: bool) -> Panel {
    Panel::column()
        .scroll()
        .radius(theme.radius)
        .shadow(Shadow::new(20., Color::BLACK.alpha(96).linear()).offset(0., 6.))
        .background(theme.colors.surface)
        .border(1.0, theme.colors.control)
        .edges(Edges {
            right: if overflow { 14.0 } else { 6.0 },
            ..Edges::all(6.0)
        })
}
