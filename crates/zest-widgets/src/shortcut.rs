//! Host-independent keyboard shortcuts. Physical letters are independent of the
//! current text input language. Text and navigation travel as separate events.
use crate::Ui;
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Key {
    Command(char),
    Canvas(char),
    Function(u8),
}

/// A primary-modifier letter/digit or a function key, optionally with Shift.
/// `Display` uses the native desktop modifier name. The desktop host maps the
/// physical US positions so shortcuts still work with another keyboard layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shortcut {
    key: Key,
    shift: bool,
}

impl Shortcut {
    /// Ctrl on Windows/Linux and Command on macOS. ASCII letters ignore case.
    pub const fn command(key: char) -> Self {
        Self {
            key: Key::Command(key.to_ascii_uppercase()),
            shift: false,
        }
    }

    /// A bare physical key delivered only to a focused, opted-in custom canvas.
    pub const fn canvas(key: char) -> Self {
        Self {
            key: Key::Canvas(key.to_ascii_uppercase()),
            shift: false,
        }
    }

    pub(crate) const fn canvas_letter(self) -> Option<char> {
        match self.key {
            Key::Canvas(ch) => Some(ch),
            _ => None,
        }
    }

    /// Create a function key binding. Supported indices are 1 through 12.
    pub const fn function(n: u8) -> Self {
        Self {
            key: Key::Function(n),
            shift: false,
        }
    }

    /// Require Shift in addition to the shortcut's other modifiers.
    #[must_use]
    pub const fn shift(mut self) -> Self {
        self.shift = true;
        self
    }

    /// Check the supported key ranges. Canvas shortcuts require an unmodified
    /// ASCII letter and primary shortcuts accept ASCII letters and digits.
    pub const fn is_supported(self) -> bool {
        match self.key {
            Key::Command(ch) => ch.is_ascii_alphanumeric(),
            Key::Canvas(ch) => !self.shift && ch.is_ascii_alphabetic(),
            Key::Function(n) => n >= 1 && n <= 12,
        }
    }

    pub(crate) fn reserved_for_editor(self) -> bool {
        matches!(self.key, Key::Command('A' | 'C' | 'V' | 'X' | 'Y' | 'Z'))
    }
}

impl fmt::Display for Shortcut {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Key::Command(_) = self.key {
            f.write_str(if cfg!(target_os = "macos") {
                "Cmd+"
            } else {
                "Ctrl+"
            })?;
        }
        if self.shift {
            f.write_str("Shift+")?;
        }
        match self.key {
            Key::Command(ch) | Key::Canvas(ch) => write!(f, "{ch}"),
            Key::Function(n) => write!(f, "F{n}"),
        }
    }
}

impl Ui<'_> {
    /// Consume one matching event in the active scope. A disabled subtree or
    /// the background of an open modal cannot intercept a shortcut.
    pub fn take_shortcut(&mut self, shortcut: Shortcut) -> bool {
        self.take_shortcut_if(|s| s == shortcut).is_some()
    }

    /// Consume the first matching shortcut in input order. Unmatched events
    /// remain available to other handlers during this frame.
    pub fn take_shortcut_if(
        &mut self,
        mut accepts: impl FnMut(Shortcut) -> bool,
    ) -> Option<Shortcut> {
        if self.build.blurred || !self.in_input_scope() {
            return None;
        }
        let index = self.build.shortcuts.iter().position(|&s| accepts(s))?;
        self.request_repaint();
        Some(self.build.shortcuts.remove(index))
    }
}
