use super::*;

pub(super) struct WindowFrame<T> {
    pub(super) areas: Vec<Area>,
    pub(super) outgoing: Option<(T, Point<Logical>)>,
}
impl<T> Default for WindowFrame<T> {
    fn default() -> Self {
        Self {
            areas: Vec::new(),
            outgoing: None,
        }
    }
}
struct Window<T> {
    dock: Dock<T>,
    origin: Option<[f64; 2]>,
    scale: f64,
    geometry: Option<(Size<Logical>, Size<Logical>)>,
    areas: Vec<Area>,
    wake: Option<RepaintSignal>,
}

/// Share one instance between desktop views, e.g. via RefCell. Keys identify
/// native windows. Global positioning is optional on some compositors.
pub struct DockWindows<T>(BTreeMap<u64, Window<T>>);
impl<T> Default for DockWindows<T> {
    fn default() -> Self {
        Self(BTreeMap::new())
    }
}
impl<T: Clone + Eq + ToString> DockWindows<T> {
    /// Register a dock for a native window, returning its previous dock if replaced.
    pub fn insert(&mut self, key: u64, dock: Dock<T>) -> Option<Dock<T>> {
        self.0
            .insert(
                key,
                Window {
                    dock,
                    origin: None,
                    scale: 1.,
                    geometry: None,
                    areas: Vec::new(),
                    wake: None,
                },
            )
            .map(|w| w.dock)
    }
    /// Unregister the window and return its dock, if present.
    pub fn remove(&mut self, key: u64) -> Option<Dock<T>> {
        self.0.remove(&key).map(|w| w.dock)
    }
    /// Borrow the current dock for a registered window.
    pub fn dock(&self, key: u64) -> Option<&Dock<T>> {
        self.0.get(&key).map(|w| &w.dock)
    }
    /// Moving the final tab out closes its now empty window. Duplicate tab IDs
    /// and releases outside a live destination leave the original dock untouched.
    pub fn show(
        &mut self,
        ui: &mut Ui<'_>,
        key: u64,
        size: Size<Logical>,
        render: impl FnMut(&mut Ui<'_>, &T, Size<Logical>),
    ) -> Option<DockResponse> {
        let source = self.0.get_mut(&key)?;
        let mut frame = WindowFrame::default();
        let mut response = source.dock.show_window(ui, key, size, render, &mut frame);
        source.origin = ui.screen_origin();
        // Areas come from the previous frame. Refresh them once after a
        // resize or a layout edit, even when the window is otherwise idle.
        let geometry = (size, ui.viewport());
        if source.geometry != Some(geometry)
            || source.scale != ui.scale().get()
            || response.layout_changed
        {
            ui.request_repaint();
        }
        source.geometry = (!response.layout_changed).then_some(geometry);
        source.scale = ui.scale().get();
        source.wake = Some(ui.repaint_signal());
        source.areas = frame.areas;
        let (Some([x, y]), Some((tab, at))) = (source.origin, frame.outgoing) else {
            return Some(response);
        };
        let x = x + at.x * source.scale;
        let y = y + at.y * source.scale;
        let destination = self
            .0
            .iter()
            .rev()
            .filter(|(id, _)| **id != key)
            .find_map(|(&id, w)| {
                let [ox, oy] = w.origin?;
                let p = Point::new((x - ox) / w.scale, (y - oy) / w.scale);
                w.areas
                    .iter()
                    .find_map(|area| area.target(p))
                    .map(|(d, _)| (id, d))
            });
        if let Some((id, drop)) = destination {
            let dest = self.0.get_mut(&id).unwrap();
            if !dest.wake.as_ref().is_some_and(RepaintSignal::request) {
                return Some(response);
            }
            let accepted = match drop {
                Drop::Split(pane, edge) => dest.dock.split(pane, edge, 0.5, [tab.clone()]).is_ok(),
                Drop::Insert(pane, index) => dest
                    .dock
                    .add(pane, tab.clone())
                    .and_then(|_| dest.dock.move_tab(&tab, pane, index))
                    .is_ok(),
            };
            if accepted {
                dest.geometry = None;
                let source = self.0.get_mut(&key).unwrap();
                source.geometry = None;
                if source.dock.close(&tab) == Err(DockError::LastTab) {
                    self.remove(key);
                    ui.close();
                }
                response.layout_changed = true;
                ui.request_repaint();
            }
        }
        Some(response)
    }
}
