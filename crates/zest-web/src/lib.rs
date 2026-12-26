//! Браузерный адаптер ZEST. Узлы браузера сохраняют фокус при перестановках.
use std::collections::HashMap;
use wasm_bindgen::prelude::*;
use web_sys::Element;
use zest_core::{Scene, WidgetId};

/// Создаёт элемент текущего документа в пространстве имён SVG при `svg = true`.
/// Если документ недоступен или имя не подходит, возвращает ошибку JavaScript.
#[wasm_bindgen(js_name = zestElement)]
pub fn element(tag: &str, svg: bool) -> Result<Element, JsValue> {
    let doc = web_sys::window()
        .and_then(|w| w.document())
        .ok_or_else(|| JsValue::from_str("Нет документа для интерфейса ZEST"))?;
    if svg {
        doc.create_element_ns(Some("http://www.w3.org/2000/svg"), tag)
    } else {
        doc.create_element(tag)
    }
}

/// Каждая коллекция владеет своей областью идентификаторов.
/// Позиция с отрицательным индексом требует создания нового представления.
#[wasm_bindgen]
#[derive(Default)]
pub struct ZestList {
    scene: Scene,
    positions: HashMap<WidgetId, i32>,
}

#[wasm_bindgen]
impl ZestList {
    /// Создаёт пустой список со своей областью ключей.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self::default()
    }

    /// Для каждого ключа возвращает его индекс в предыдущем порядке или `-1` для нового узла.
    /// Повторяющиеся ключи приводят к ошибке. Предыдущий порядок при этом сохраняется.
    ///
    /// ```
    /// use zest_web::ZestList;
    ///
    /// let mut list = ZestList::new();
    /// assert_eq!(list.reconcile(&[10, 30, 50])?, [-1, -1, -1]);
    /// assert_eq!(list.reconcile(&[50, 60, 10])?, [2, -1, 0]);
    /// # Ok::<(), wasm_bindgen::JsValue>(())
    /// ```
    pub fn reconcile(&mut self, keys: &[u32]) -> Result<Vec<i32>, JsValue> {
        self.scene
            .update(|ui| {
                for key in keys {
                    ui.container(key.to_string(), |_| {});
                }
            })
            .map_err(|err| JsValue::from_str(&err.to_string()))?;
        let mut old = std::mem::take(&mut self.positions);
        let mut order = Vec::with_capacity(keys.len());
        for (index, id) in self.scene.roots().iter().enumerate() {
            order.push(old.remove(id).unwrap_or(-1));
            self.positions.insert(id.clone(), index as i32);
        }
        Ok(order)
    }
}
