use super::{Key, LayoutSnapshot, Scene, SemanticTarget, WidgetId};

/// Holds belong to the mounted widget instance, not just its reusable ID.
#[derive(Default)]
pub(crate) struct HeldArrows {
    pub canvases: Vec<WidgetId>,
    owner: Option<SemanticTarget>,
    keys: [bool; 4],
}

impl HeldArrows {
    fn owns_focus(&self, scene: &Scene, id: &WidgetId) -> bool {
        self.owner.as_ref().is_some_and(|owner| {
            owner.id() == id && scene.focused() == Some(id) && owner.input_allowed(scene)
        })
    }

    pub fn read(&self, scene: &Scene, id: &WidgetId) -> [bool; 4] {
        if self.owns_focus(scene, id) {
            self.keys
        } else {
            [false; 4]
        }
    }

    pub fn clear(&mut self) -> bool {
        if self.owner.take().is_none() {
            return false;
        }
        self.keys = [false; 4];
        true
    }

    pub fn reconcile(&mut self, scene: &Scene, layout: &LayoutSnapshot) -> bool {
        let stale = self.owner.as_ref().is_some_and(|owner| {
            let id = owner.id();
            !self.owns_focus(scene, id)
                || !self.canvases.contains(id)
                || layout.visible_bounds(id).is_none()
        });
        stale && self.clear()
    }

    pub fn key(
        &mut self,
        scene: &Scene,
        key: Key,
        pressed: bool,
        repeat: bool,
        plain: bool,
    ) -> Option<bool> {
        let index = match key {
            Key::Left => 0,
            Key::Right => 1,
            Key::Up => 2,
            Key::Down => 3,
            _ => return None,
        };
        let id = scene
            .focused()
            .filter(|id| self.canvases.contains(id) && scene.input_allowed(id))?;
        if !plain || (pressed && repeat) || self.keys[index] == pressed {
            return Some(false);
        }
        // A release without an accepted press never starts a hold.
        if pressed && self.owner.is_none() {
            self.owner = scene.semantic_target(id);
        }
        self.keys[index] = pressed;
        if !pressed && !self.keys.contains(&true) {
            self.clear();
        }
        Some(true)
    }
}
