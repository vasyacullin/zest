use winit::{
    event::{ElementState, KeyEvent},
    keyboard::{Key as NativeKey, KeyCode, ModifiersState, NamedKey, PhysicalKey},
};
use zest_widgets::{Context, Event, Key, Modifiers, Shortcut};

#[derive(Default)]
pub(super) struct Keyboard {
    pub modifiers: ModifiersState,
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    clipboard: Option<arboard::Clipboard>,
    #[cfg(target_os = "android")]
    pub android: Option<crate::android::Platform>,
    #[cfg(target_os = "ios")]
    pub ios: crate::ios::Keyboard,
}

impl Keyboard {
    pub fn flags(&self) -> Modifiers {
        let m = self.modifiers;
        let mac = cfg!(any(target_os = "macos", target_os = "ios"));
        Modifiers {
            shift: m.shift_key(),
            command: if mac { m.super_key() } else { m.control_key() },
            word: if mac {
                m.alt_key() && !m.super_key()
            } else {
                m.control_key() && !m.alt_key()
            },
            alt: m.alt_key(),
        }
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn clipboard(&mut self) -> Result<&mut arboard::Clipboard, arboard::Error> {
        if self.clipboard.is_none() {
            self.clipboard = Some(arboard::Clipboard::new()?);
        }
        Ok(self.clipboard.as_mut().unwrap())
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    pub fn copy(&mut self, text: &str) -> bool {
        match self.clipboard().and_then(|c| c.set_text(text)) {
            Ok(()) => true,
            Err(e) => {
                eprintln!("Zest clipboard write failed: {e}");
                false
            }
        }
    }

    #[cfg(target_os = "android")]
    pub fn copy(&mut self, text: &str) -> bool {
        self.android.as_ref().is_some_and(|a| a.copy(text))
    }

    #[cfg(target_os = "android")]
    fn paste(&mut self) -> Option<String> {
        self.android.as_ref()?.paste()
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    fn paste(&mut self) -> Option<String> {
        self.clipboard()
            .and_then(|c| c.get_text())
            .map_err(|e| {
                eprintln!("Zest clipboard read failed: {e}");
            })
            .ok()
    }

    #[cfg(target_os = "ios")]
    pub fn copy(&mut self, text: &str) -> bool {
        crate::ios::copy(text)
    }

    #[cfg(target_os = "ios")]
    fn paste(&mut self) -> Option<String> {
        crate::ios::paste()
    }

    pub fn translate(&mut self, event: KeyEvent, ctx: &Context) -> Option<Event> {
        let pressed = event.state == ElementState::Pressed;
        let modifiers = self.flags();
        let key = |key| {
            Some(Event::Key {
                key,
                pressed,
                repeat: event.repeat,
                modifiers,
            })
        };
        let editing = ctx
            .scene()
            .focused()
            .is_some_and(|id| id.role() == zest_core::semantics::SemanticRole::TextField);
        if ctx.composing() && pressed && event.logical_key != NativeKey::Named(NamedKey::Escape) {
            return None;
        }
        if pressed
            && !event.repeat
            && (event.logical_key == NativeKey::Named(NamedKey::ContextMenu)
                || (event.physical_key == PhysicalKey::Code(KeyCode::F10)
                    && self.modifiers == ModifiersState::SHIFT
                    && ctx.context_menu_target(None).is_some()))
        {
            return Some(Event::ContextMenu(None));
        }
        if pressed && editing {
            match edit_binding(&event.logical_key, event.physical_key, modifiers) {
                Some(KeyCode::KeyA) => return key(Key::SelectAll),
                Some(KeyCode::KeyZ) if !modifiers.shift => return key(Key::Undo),
                Some(KeyCode::KeyY | KeyCode::KeyZ) => return key(Key::Redo),
                Some(code @ (KeyCode::KeyC | KeyCode::KeyX)) => {
                    let copied = self.copy(ctx.selected_text()?);
                    return if copied && code == KeyCode::KeyX {
                        key(Key::Cut)
                    } else {
                        None
                    };
                }
                Some(KeyCode::KeyV) => {
                    return self.paste().filter(|s| valid_paste(s)).map(Event::Text);
                }
                _ => {}
            }
        }
        if pressed
            && !event.repeat
            && let PhysicalKey::Code(code) = event.physical_key
            && let Some(key) = shortcut(code, self.modifiers)
        {
            return Some(Event::Shortcut(key));
        }
        if pressed
            && !event.repeat
            && self.modifiers.is_empty()
            && ctx.accepts_canvas_keys()
            && let PhysicalKey::Code(code) = event.physical_key
            && let Some(letter) = physical_letter(code)
        {
            return Some(Event::Shortcut(Shortcut::canvas(letter)));
        }
        // UIKit's UIKeyInput reports Return as a string via insertText:.
        #[cfg(target_os = "ios")]
        if let NativeKey::Character(text) = &event.logical_key
            && matches!(text.as_str(), "\r" | "\n")
        {
            return key(Key::Enter);
        }
        if let NativeKey::Named(named) = &event.logical_key {
            let mapped = match named {
                NamedKey::Enter => Key::Enter,
                NamedKey::Space if pressed && editing && !modifiers.command => {
                    return Some(Event::Text(" ".into()));
                }
                NamedKey::Space => Key::Space,
                NamedKey::Tab => Key::Tab,
                NamedKey::Escape => Key::Escape,
                #[cfg(target_os = "android")]
                NamedKey::BrowserBack => Key::Escape,
                NamedKey::Backspace => Key::Backspace,
                NamedKey::Delete => Key::Delete,
                NamedKey::ArrowLeft => Key::Left,
                NamedKey::ArrowRight => Key::Right,
                NamedKey::ArrowUp => Key::Up,
                NamedKey::ArrowDown => Key::Down,
                NamedKey::PageUp => Key::PageUp,
                NamedKey::PageDown => Key::PageDown,
                NamedKey::Home => Key::Home,
                NamedKey::End => Key::End,
                _ => return None,
            };
            return key(mapped);
        }
        if pressed
            && editing
            && !self.modifiers.super_key()
            && (!self.modifiers.control_key() || modifiers.alt)
        {
            let text = event.text?;
            if !text.is_empty() && !text.chars().any(char::is_control) {
                return Some(Event::Text(text.to_string()));
            }
        }
        None
    }
}

// Android and extended keyboards send dedicated editing keys without Ctrl.
// For normal chords use the physical key irrespective of the input language.
fn edit_binding(logical: &NativeKey, physical: PhysicalKey, m: Modifiers) -> Option<KeyCode> {
    match logical {
        NativeKey::Named(NamedKey::Copy) => Some(KeyCode::KeyC),
        NativeKey::Named(NamedKey::Cut) => Some(KeyCode::KeyX),
        NativeKey::Named(NamedKey::Paste) => Some(KeyCode::KeyV),
        NativeKey::Named(NamedKey::Undo) => Some(KeyCode::KeyZ),
        NativeKey::Named(NamedKey::Redo) => Some(KeyCode::KeyY),
        _ if m.command && !m.alt => match physical {
            PhysicalKey::Code(code) => Some(code),
            _ => None,
        },
        _ => None,
    }
}

fn valid_paste(text: &str) -> bool {
    !text.is_empty()
        && text
            .chars()
            .all(|c| !c.is_control() || matches!(c, '\n' | '\r' | '\t'))
}
fn physical_letter(code: KeyCode) -> Option<char> {
    Some(match code {
        KeyCode::KeyA => 'A',
        KeyCode::KeyB => 'B',
        KeyCode::KeyC => 'C',
        KeyCode::KeyD => 'D',
        KeyCode::KeyE => 'E',
        KeyCode::KeyF => 'F',
        KeyCode::KeyG => 'G',
        KeyCode::KeyH => 'H',
        KeyCode::KeyI => 'I',
        KeyCode::KeyJ => 'J',
        KeyCode::KeyK => 'K',
        KeyCode::KeyL => 'L',
        KeyCode::KeyM => 'M',
        KeyCode::KeyN => 'N',
        KeyCode::KeyO => 'O',
        KeyCode::KeyP => 'P',
        KeyCode::KeyQ => 'Q',
        KeyCode::KeyR => 'R',
        KeyCode::KeyS => 'S',
        KeyCode::KeyT => 'T',
        KeyCode::KeyU => 'U',
        KeyCode::KeyV => 'V',
        KeyCode::KeyW => 'W',
        KeyCode::KeyX => 'X',
        KeyCode::KeyY => 'Y',
        KeyCode::KeyZ => 'Z',
        _ => return None,
    })
}

fn shortcut(code: KeyCode, m: ModifiersState) -> Option<Shortcut> {
    // Leave AltGr, option-key text and system chords to the platform.
    let primary = if cfg!(any(target_os = "macos", target_os = "ios")) {
        ModifiersState::SUPER
    } else {
        ModifiersState::CONTROL
    };
    let base = m - ModifiersState::SHIFT;
    let key = if base == primary {
        Shortcut::command(match code {
            KeyCode::Digit0 => '0',
            KeyCode::Digit1 => '1',
            KeyCode::Digit2 => '2',
            KeyCode::Digit3 => '3',
            KeyCode::Digit4 => '4',
            KeyCode::Digit5 => '5',
            KeyCode::Digit6 => '6',
            KeyCode::Digit7 => '7',
            KeyCode::Digit8 => '8',
            KeyCode::Digit9 => '9',
            code => physical_letter(code)?,
        })
    } else if base.is_empty() {
        Shortcut::function(match code {
            KeyCode::F1 => 1,
            KeyCode::F2 => 2,
            KeyCode::F3 => 3,
            KeyCode::F4 => 4,
            KeyCode::F5 => 5,
            KeyCode::F6 => 6,
            KeyCode::F7 => 7,
            KeyCode::F8 => 8,
            KeyCode::F9 => 9,
            KeyCode::F10 => 10,
            KeyCode::F11 => 11,
            KeyCode::F12 => 12,
            _ => return None,
        })
    } else {
        return None;
    };
    Some(if m.shift_key() { key.shift() } else { key })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn system_clipboard_keys_and_command_chords_use_the_same_bindings() {
        for (named, code) in [
            (NamedKey::Copy, KeyCode::KeyC),
            (NamedKey::Cut, KeyCode::KeyX),
            (NamedKey::Paste, KeyCode::KeyV),
        ] {
            let plain = Modifiers::default();
            let physical = PhysicalKey::Code(code);
            let text = NativeKey::Character("ы".into());
            assert_eq!(
                edit_binding(&NativeKey::Named(named), physical, plain),
                Some(code)
            );
            assert_eq!(edit_binding(&text, physical, plain), None);
            let command = Modifiers {
                command: true,
                ..plain
            };
            assert_eq!(edit_binding(&text, physical, command), Some(code));
            assert_eq!(
                edit_binding(
                    &text,
                    physical,
                    Modifiers {
                        alt: true,
                        ..command
                    }
                ),
                None
            );
        }
        assert!(valid_paste("Тропа\n北\t🌲"));
        assert!(!valid_paste("text\0tail"));
        assert!(!valid_paste(""));
    }

    #[test]
    fn physical_shortcuts_preserve_shift_and_ignore_altgr_and_plain_text() {
        let primary = if cfg!(any(target_os = "macos", target_os = "ios")) {
            ModifiersState::SUPER
        } else {
            ModifiersState::CONTROL
        };
        let shift = ModifiersState::SHIFT;
        assert_eq!(
            shortcut(KeyCode::KeyK, primary | shift),
            Some(Shortcut::command('k').shift())
        );
        assert_eq!(
            shortcut(KeyCode::Digit1, primary),
            Some(Shortcut::command('1'))
        );
        assert_eq!(
            shortcut(KeyCode::F12, shift),
            Some(Shortcut::function(12).shift())
        );
        assert_eq!(
            shortcut(KeyCode::KeyQ, ModifiersState::CONTROL | ModifiersState::ALT),
            None
        );
        assert_eq!(shortcut(KeyCode::KeyK, ModifiersState::empty()), None);
        assert_eq!(shortcut(KeyCode::F5, primary), None);
    }
}
