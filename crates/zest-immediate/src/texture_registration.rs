use crate::TextureId;
use std::sync::{Arc, Mutex, Weak};

pub(crate) type RetiredTextures = Arc<Mutex<Vec<TextureId>>>;

/// Владелец регистрации во внешнем окне. Снятие выполняет только исходный рендерер.
#[derive(Debug)]
pub struct TextureRegistration {
    id: TextureId,
    retired: Weak<Mutex<Vec<TextureId>>>,
}

impl TextureRegistration {
    pub(crate) fn new(id: TextureId, retired: &RetiredTextures) -> Self {
        Self {
            id,
            retired: Arc::downgrade(retired),
        }
    }

    /// Идентификатор для рисования, пока регистрация принадлежит исходному рендереру.
    /// Сохраните объект регистрации до передачи команд на отрисовку.
    pub fn id(&self) -> TextureId {
        self.id
    }

    pub(crate) fn belongs_to(&self, retired: &RetiredTextures) -> bool {
        self.retired.ptr_eq(&Arc::downgrade(retired))
    }
}

impl Drop for TextureRegistration {
    fn drop(&mut self) {
        if let Some(queue) = self.retired.upgrade() {
            queue
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push(self.id);
        }
    }
}
