//! Optional desktop services. Construct tray menus on the event-loop thread.
use crate::Result;
pub use notify_rust::Notification;
pub use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent, menu};
use zest_widgets::ImageData;

/// Create a native menu. IDs are the values reported by [menu::MenuEvent].
pub fn menu(items: &[(&str, &str)]) -> Result<menu::Menu> {
    let menu = menu::Menu::new();
    let mut ids = std::collections::HashSet::new();
    for &(id, label) in items {
        if id.is_empty() || !ids.insert(id) {
            return Err("menu IDs must be nonempty and unique".into());
        }
        menu.append(&menu::MenuItem::with_id(id, label, true, None))?;
    }
    Ok(menu)
}

/// Route a native menu click to application state and wake its sleeping window.
/// Install once before reading the default global menu event receiver.
pub fn menu_channel(
    signal: zest_widgets::RepaintSignal,
) -> std::sync::mpsc::Receiver<menu::MenuEvent> {
    let (sender, receiver) = std::sync::mpsc::channel();
    menu::MenuEvent::set_event_handler(Some(move |event| {
        if sender.send(event).is_ok() {
            signal.request();
        }
    }));
    receiver
}

/// Retain the returned tray handle while the menu should be available.
/// Read activations with menu::MenuEvent::receiver or set_event_handler.
pub fn tray(tooltip: &str, image: &ImageData, items: &[(&str, &str)]) -> Result<TrayIcon> {
    let menu = menu(items)?;
    let icon = Icon::from_rgba(image.rgba8().to_vec(), image.width(), image.height())?;
    Ok(TrayIconBuilder::new()
        .with_tooltip(tooltip)
        .with_icon(icon)
        .with_menu(Box::new(menu))
        .build()?)
}
/// Submit a notification to the desktop service. The host decides when to display it.
pub fn notify(title: &str, body: &str) -> Result {
    Notification::new().summary(title).body(body).show()?;
    Ok(())
}

#[cfg(all(test, target_os = "windows"))]
mod tests {
    use super::*;
    #[test]
    fn menu_keeps_the_command_ids() {
        let m = menu(&[("open", "Open"), ("exit", "Exit")]).unwrap();
        let commands = m.items();
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[1].id().as_ref(), "exit");
        assert!(menu(&[("x", "Open"), ("x", "Close")]).is_err());
        assert!(menu(&[("", "Missing ID")]).is_err());
    }
}
