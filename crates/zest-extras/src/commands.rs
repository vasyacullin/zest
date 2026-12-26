//! Application actions shared by toolbar items, shortcuts and a searchable palette.
use std::fmt;
use zest_core::semantics::{SemanticRole, SemanticTarget};
use zest_widgets::prelude::*;

/// The application supplies an ID, typically a small enum. It handles the
/// returned value itself, so no callback needs to own or share the model.
#[derive(Clone, Debug)]
pub struct Command<A> {
    action: A,
    label: String,
    search: String,
    shortcut: Option<Shortcut>,
    scope: Option<SemanticRole>,
    enabled: bool,
}

impl<A> Command<A> {
    /// Define an enabled action with a searchable label and no focus restriction.
    pub fn new(action: A, label: impl Into<String>) -> Self {
        let label = label.into();
        Self {
            action,
            search: label.to_lowercase(),
            label,
            shortcut: None,
            scope: None,
            enabled: true,
        }
    }

    /// Assign the key combination checked by the command registry.
    #[must_use]
    pub fn shortcut(mut self, shortcut: Shortcut) -> Self {
        self.shortcut = Some(shortcut);
        self
    }

    /// Restrict this action to a focused widget with the given semantic role.
    #[must_use]
    pub fn when_focused(mut self, role: SemanticRole) -> Self {
        self.scope = Some(role);
        self
    }

    /// Append search terms without changing the visible label.
    #[must_use]
    pub fn keywords(mut self, words: &str) -> Self {
        self.search.push(' ');
        self.search.push_str(&words.to_lowercase());
        self
    }

    /// Return the caption used in buttons, menus and the palette.
    pub fn label(&self) -> &str {
        &self.label
    }
    /// Borrow the application-defined action ID.
    pub fn action(&self) -> &A {
        &self.action
    }
    /// Return the configured shortcut, if any.
    pub fn binding(&self) -> Option<Shortcut> {
        self.shortcut
    }

    /// Reuse this command in a dropdown or context menu. Pass the original
    /// owner for scoped commands, since focus moves into the open menu.
    pub fn menu_item(&self, owner: Option<&WidgetId>) -> MenuItem<&A> {
        let item = MenuItem::new(&self.label, &self.action).enabled(self.available(owner));
        match self.shortcut {
            Some(shortcut) => item.hint(shortcut),
            None => item,
        }
    }

    /// Check the enabled flag and any role constraint against the focus owner.
    pub fn available(&self, focus: Option<&WidgetId>) -> bool {
        self.enabled
            && self
                .scope
                .is_none_or(|role| focus.is_some_and(|id| id.role() == role))
    }
}

/// The registry could not add a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandError {
    /// The action ID is already registered.
    DuplicateAction,
    /// The same shortcut is already bound in an overlapping focus scope.
    DuplicateShortcut(Shortcut),
    /// The input system cannot dispatch this key combination.
    UnsupportedShortcut(Shortcut),
    /// The label is empty after trimming whitespace.
    EmptyLabel,
}

impl fmt::Display for CommandError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateAction => write!(f, "this action is already registered"),
            Self::DuplicateShortcut(s) => write!(f, "overlapping commands use {s}"),
            Self::UnsupportedShortcut(s) => write!(f, "the desktop host does not send {s}"),
            Self::EmptyLabel => write!(f, "commands need a nonempty label"),
        }
    }
}
impl std::error::Error for CommandError {}

/// Commands are kept in registration order. Disjoint focus roles may reuse a
/// shortcut. A conflict is rejected at registration, even for a disabled entry.
#[derive(Clone, Debug)]
pub struct CommandRegistry<A> {
    entries: Vec<Command<A>>,
}

impl<A> Default for CommandRegistry<A> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<A: Eq> CommandRegistry<A> {
    /// Validate the commands in order and return the first registration error.
    pub fn new(entries: impl IntoIterator<Item = Command<A>>) -> Result<Self, CommandError> {
        let mut registry = Self::default();
        for item in entries {
            registry.register(item)?;
        }
        Ok(registry)
    }

    /// Append a valid command. A global shortcut conflicts with every role,
    /// while distinct role-specific commands may share a shortcut.
    pub fn register(&mut self, command: Command<A>) -> Result<(), CommandError> {
        if command.label.trim().is_empty() {
            return Err(CommandError::EmptyLabel);
        }
        if self.get(&command.action).is_some() {
            return Err(CommandError::DuplicateAction);
        }
        if let Some(key) = command.shortcut {
            if !key.is_supported() {
                return Err(CommandError::UnsupportedShortcut(key));
            }
            if self.entries.iter().any(|e| {
                e.shortcut == Some(key)
                    && (command.scope.is_none() || e.scope.is_none() || e.scope == command.scope)
            }) {
                return Err(CommandError::DuplicateShortcut(key));
            }
        }
        self.entries.push(command);
        Ok(())
    }

    /// Borrow all entries, including disabled commands, in registration order.
    pub fn commands(&self) -> &[Command<A>] {
        &self.entries
    }
    /// Find a registered command by its application-defined ID.
    pub fn get(&self, action: &A) -> Option<&Command<A>> {
        self.entries.iter().find(|entry| &entry.action == action)
    }
    /// Update the enabled flag. Return `false` for an unknown action.
    pub fn set_enabled(&mut self, action: &A, enabled: bool) -> bool {
        let Some(entry) = self
            .entries
            .iter_mut()
            .find(|entry| &entry.action == action)
        else {
            return false;
        };
        entry.enabled = enabled;
        true
    }

    /// The same command can also be shown in a menu or a toolbar.
    #[track_caller]
    pub fn button(&self, ui: &mut Ui<'_>, action: &A) -> Option<Response> {
        let entry = self.get(action)?;
        let enabled = entry.available(ui.previous_scene().focused());
        let mut button = Button::new(&entry.label);
        if let Some(key) = entry.shortcut {
            button = button.description(key.to_string());
        }
        let response = ui.add_enabled(enabled, button);
        if let Some(key) = entry.shortcut {
            ui.tooltip(&response, key.to_string());
        }
        Some(response)
    }

    /// Take one eligible action in event order. The caller can poll again if
    /// the host sends multiple shortcuts before building a frame.
    pub fn take_shortcut(&self, ui: &mut Ui<'_>) -> Option<&A> {
        let focus = ui.previous_scene().focused().cloned();
        let mut action = None;
        ui.take_shortcut_if(|key| {
            action = self
                .entries
                .iter()
                .find(|e| e.shortcut == Some(key) && e.available(focus.as_ref()));
            action.is_some()
        })?;
        action.map(|entry| &entry.action)
    }
}

/// One window's search text, original focus binding, and keyboard selection.
/// Open before calling [Self::show]. Only matching visible rows are mounted.
#[derive(Default)]
pub struct CommandPalette {
    open: bool,
    focus: Option<SemanticTarget>,
    query: TextBuffer,
    selected: usize,
}

impl CommandPalette {
    /// Whether the palette will display its modal on the next call to [Self::show].
    pub fn is_open(&self) -> bool {
        self.open
    }

    /// Start a fresh search in the current focus scope. Return `false` if the
    /// palette or another modal is already open.
    pub fn open(&mut self, ui: &mut Ui<'_>) -> bool {
        if self.open || ui.modal_open() {
            return false;
        }
        let scene = ui.previous_scene();
        self.focus = scene.focused().and_then(|id| scene.semantic_target(id));
        self.open = true;
        self.selected = 0;
        self.query = TextBuffer::default();
        ui.request_repaint();
        true
    }

    /// Dismiss the palette and release its saved command scope.
    pub fn close(&mut self, ui: &mut Ui<'_>) {
        if self.open {
            self.open = false;
            self.focus = None;
            ui.request_repaint();
        }
    }

    /// Show the open palette and borrow the chosen action from the registry.
    /// Every search word must match the label or keywords. Escape and outside
    /// presses cancel the selection.
    pub fn show<'a, A>(
        &mut self,
        ui: &mut Ui<'_>,
        registry: &'a CommandRegistry<A>,
    ) -> Option<&'a A> {
        if !self.open {
            return None;
        }
        let focus = self
            .focus
            .as_ref()
            .filter(|target| {
                let scene = ui.previous_scene();
                target.is_live(scene) && scene.state(target.id()).is_some_and(|s| s.enabled())
            })
            .map(SemanticTarget::id);
        let (cancel, chosen) = ui.modal("zest:commands", 520.0, |ui| {
            let search = ui.add(
                TextEdit::new(&mut self.query)
                    .named("Find a command")
                    .placeholder("Find a command…")
                    .byte_limit(256),
            );
            let query = self.query.text().to_lowercase();
            let matches: Vec<_> = registry
                .entries
                .iter()
                .enumerate()
                .filter(|(_, entry)| {
                    entry.available(focus)
                        && query
                            .split_whitespace()
                            .all(|word| entry.search.contains(word))
                })
                .collect();
            if search.changed() {
                self.selected = 0;
            }
            let count = matches.len();
            let cancel = ui.escape_pressed() || ui.pressed_outside();
            let theme = ui.theme();
            let step = theme.control_height.clamp(1.0, 256.0) + 4.0;
            let Some(mut rows) = ListLayout::fixed(count, step)
                .filter(|_| theme.control_height.is_finite() && theme.control_height >= 0.)
            else {
                ui.report_invalid_widget(&search.id, "command row height");
                return (false, None);
            };
            let step = f64::from(step);
            let visible = (((ui.viewport().height - 184.0) / step).floor() as usize)
                .clamp(1, 7)
                .min(registry.entries.len().max(1));
            let height = (step * visible as f64) as f32;
            if count == 0 {
                self.selected = 0;
                ui.panel(
                    Panel::column()
                        .height(height)
                        .justify(Justify::Center)
                        .align(Align::Center),
                    |ui| {
                        ui.caption("No matching commands");
                    },
                );
                ui.caption("Esc to close");
                return (cancel, None);
            }
            self.selected = self.selected.min(count - 1);
            let current = self.selected;
            if search.key_pressed(Key::Down) {
                self.selected = (current + 1) % count;
            } else if search.key_pressed(Key::Up) {
                self.selected = (current + count - 1) % count;
            } else if search.key_pressed(Key::PageDown) {
                self.selected = (current + visible).min(count - 1);
            } else if search.key_pressed(Key::PageUp) {
                self.selected = current.saturating_sub(visible);
            }
            if search.changed() || current != self.selected {
                rows.reveal(self.selected);
            }
            let mut chosen = search.submitted().then(|| &matches[self.selected].1.action);
            rows.show(
                ui,
                "commands",
                height,
                |i| format!("{}:{}", matches[i].0, matches[i].1.label),
                |ui, i| {
                    let entry = matches[i].1;
                    let selected = i == self.selected;
                    let mut panel = Panel::row()
                        .gap(8.0)
                        .height(theme.control_height)
                        .padding_xy(12.0, 0.0)
                        .radius(theme.radius);
                    if selected {
                        panel.background = theme.colors.selection;
                    }
                    let mut props = SemanticProperties::default()
                        .named(&entry.label)
                        .value(SemanticValue::Selected(selected));
                    if let Some(key) = entry.shortcut {
                        props = props.described(key.to_string());
                    }
                    let (item, _) = ui.region(
                        "command",
                        panel,
                        SemanticRole::Selectable,
                        props,
                        |ui, _| {
                            let ink = if selected {
                                theme.colors.accent
                            } else {
                                theme.colors.text
                            };
                            ui.add(
                                Label::new(&entry.label)
                                    .named("")
                                    .color(ink)
                                    .ellipsize()
                                    .grow(),
                            );
                            if let Some(binding) = entry.shortcut {
                                ui.caption(binding.to_string());
                            }
                        },
                    );
                    if item.clicked() {
                        chosen = Some(&entry.action);
                    }
                },
            );
            ui.caption("Enter to run    /    Esc to close");
            (cancel, chosen)
        });
        if cancel || chosen.is_some() {
            self.close(ui);
        }
        if cancel { None } else { chosen }
    }
}
