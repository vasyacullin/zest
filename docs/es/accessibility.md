# Accesibilidad en Zest con AccessKit, TalkBack y VoiceOver

[Zest](README.md) · [Documentación](index.md) · [English](../accessibility.md) · [Русский](../ru/accessibility.md) · [简体中文](../zh-CN/accessibility.md) · **Español** · [日本語](../ja/accessibility.md) · [Português (Brasil)](../pt-BR/accessibility.md)

## Accesibilidad en dispositivos móviles

La [actividad de Android](android.md) representa el ámbito semántico activo de Zest con controles nativos para TalkBack. Un editor Android gestiona la composición del IME y los tiradores de selección. El [anfitrión experimental de iOS](ios.md) usa UIKit para la edición y VoiceOver. Ambos puentes usan posiciones UTF-16 para la selección y mantienen la identidad de los widgets entre actualizaciones. Da a cada campo una clave estable y un nombre accesible descriptivo.

## Accesibilidad en el escritorio

Activa `accessibility` en `zest` para incluir el entorno de escritorio y [AccessKit](https://github.com/AccessKit/accesskit). Se configura un [adaptador](https://docs.rs/accesskit_winit/latest/accesskit_winit/struct.Adapter.html) por ventana. Cuando un cliente de la plataforma solicita un árbol, Zest publica el ámbito semántico activo, el foco, los nombres, los valores, las acciones y los límites físicos del área cliente. Las actualizaciones posteriores envían los nodos modificados. Un adaptador inactivo no proyecta el árbol.

Usa nombres descriptivos, también en botones que solo muestran un icono y en campos editables. Para un widget compuesto, declara un rol que pueda recibir el foco con `Ui::region` y proporciona `SemanticProperties`. La identidad accesible sigue la clave estable del widget. Una petición tardía a un elemento eliminado no puede activar su sustituto. Al abrir un modal solo se expone su subárbol.

```rust
use zest::prelude::*;

fn editor(ui: &mut Ui<'_>, name: &mut TextBuffer) -> bool {
    ui.heading("Project details");
    ui.add(TextEdit::new(name).named("Project name").byte_limit(256));
    ui.add_enabled(
        !name.text().trim().is_empty(),
        Button::new("Save").description("Save the current project").primary(),
    ).clicked()
}
```

El adaptador admite foco, activación, valores e incrementos de deslizadores, sustitución completa de texto, controles desplegables, menús contextuales y desplazamiento. Un propietario registrado con `Ui::context_menu` admite `ShowContextMenu`. Los menús abiertos exponen etiquetas, pistas y estados de habilitación. Los reemplazos respetan las reglas de saltos de línea, IME, límites de bytes y deshacer. Las listas virtuales solo exponen los elementos montados, incluidos los adicionales fuera de la vista.

### Intervalos de texto

Cada `TextEdit` visible publica el texto confirmado, el cursor y la selección con su dirección. Los hijos `TextRun` describen los saltos de línea, la dirección de escritura, los inicios de palabra y las coordenadas físicas del párrafo mostrado. Un grafema extendido como `👩🏽‍💻` es un único carácter seleccionable. Los campos vacíos y las líneas finales en blanco admiten el cursor. El texto de ayuda se mantiene separado del valor editable.

`SetTextSelection` mueve el cursor o selecciona entre fragmentos. Ambos extremos deben pertenecer al mismo campo activo en el árbol. Si cambia el texto antes de aplicar la selección, la solicitud caduca. Mientras el IME controla el campo, solo se expone el valor confirmado. Los intervalos vuelven al confirmar o cancelar. Si un grafema supera los 255 bytes UTF-8, AccessKit no puede representar su longitud. El acceso queda limitado al valor completo hasta que el texto sea representable.

El puente reutiliza los fragmentos cuando solo cambia la selección. Mide grafemas únicamente con un cliente de accesibilidad activo. Un anfitrión propio puede consultar `Context::editor_snapshot` y usar `Context::select_text` con desplazamientos en bytes de `zest::text::Selection` que conservan la dirección.

### Un anfitrión propio

`zest::desktop::accessibility` vuelve a exportar los tipos compatibles de `accesskit`. Mantén un `Bridge` por ventana, ejecútalo en el hilo de la interfaz y pasa la escala del fotograma terminado. Entrega las actualizaciones en orden. Llama a `reset` al recibir una nueva petición del árbol inicial o al desactivar el adaptador. Si `request` tiene éxito, el anfitrión debe crear el siguiente fotograma y publicar la actualización.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

```rust
use zest::{desktop::accessibility::{Bridge, accesskit}, prelude::*};

let mut ctx = Context::new();
let frame = ctx.frame(FrameInput::new(320., 240.), |ui| {
    ui.button("Apply");
})?;
let mut bridge = Bridge::default();
let first = bridge.update(&ctx, frame.scale, "Preferences");
assert!(first.tree.is_some());
assert!(first.nodes.iter().any(|(_, n)| n.role() == accesskit::Role::Button));
# Ok::<(), UiError>(())
```

### Verificación

Las pruebas de plataforma envían actualizaciones incrementales al consumidor real de AccessKit. Las tres demos de escritorio activan el puente. En Windows, la siguiente prueba rápida inicia el diario, busca una entrada, navega mediante selección, comprueba el estado desactivado y rellena una entrada nueva. Lee los intervalos de texto, verifica sus límites, selecciona parte de cada campo con Windows UI Automation, guarda la entrada en memoria y cierra la ventana.

```powershell
cargo test -p zest-platform --features accessibility --locked
cargo build -p zest-adaptive --locked
.\demos\adaptive\windows-uia.ps1
```

Si usas otro directorio de destino de Cargo, indica la ruta del ejecutable con `-Executable`. Las pruebas automáticas no cubren toda la experiencia con un lector de pantalla. Comprueba el orden de lectura, los nombres y el acceso por teclado en el sistema de destino.
