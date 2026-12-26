# Temas de Zest, apariencia del sistema y edición de JSON en vivo

[Zest](README.md) · [Documentación](index.md) · [English](../themes.md) · [Русский](../ru/themes.md) · [简体中文](../zh-CN/themes.md) · **Español** · [日本語](../ja/themes.md) · [Português (Brasil)](../pt-BR/themes.md)

**En esta página** · [Apariencia de la plataforma](#apariencia-de-la-plataforma) · [Formato de archivo](#formato-de-archivo) · [Recarga en vivo](#recarga-en-vivo) · [Edición visual](#edición-visual)

La característica opcional `theme-files` permite importar y exportar JSON en `Theme`. Añade `desktop` para una ventana nativa. Para probar la edición en vivo, inicia la galería con el [ajuste Orchard](../../demos/gallery/themes/orchard.json).

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

Guarda los cambios con la galería abierta o arrastra un archivo JSON local a la ventana. Elige un esquema integrado para dejar de observarlo. **Edit** abre la vista previa. Elige un color de acento o despliega **Custom color** para editar saturación, valor, tono y código hexadecimal. El editor elige texto claro u oscuro según la luminancia del acento. **Copy JSON** copia el tema completo al portapapeles. Esc descarta la vista previa y **Apply** conserva los cambios en memoria. El archivo original queda intacto.

## Apariencia de la plataforma

Los ejemplos con `PlatformStyle`, `apply_native_theme` y controles de macOS requieren una copia local del repositorio. Con `zest-ui` 0.3.0 de crates.io, usa `WindowOptions::new("Notes").with_native_theme(true)` para activar el estilo del sistema.

El estilo de la plataforma se activa por ventana. Por defecto se conservan el tema y las fuentes del contexto. Con la característica de escritorio, abre una ventana así.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

```no_run
# #[cfg(feature = "desktop")] {
use zest::prelude::*;

let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
run_with(options, Context::new(), |ui| {
    ui.heading("Notes");
    ui.primary_button("Create");
})?;
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

El método existente `.with_native_theme(true)` activa el mismo ajuste. `PlatformStyle::Classic` conserva el contexto intacto. El anfitrión consulta la apariencia al abrir la ventana y actualiza el tema cuando detecta cambios compatibles. Zest dibuja sus controles con los colores, fuentes, espacios y radios obtenidos. Windows usa UISettings y busca Segoe UI. macOS usa los colores y el tamaño de letra de AppKit. En Linux se consultan los ajustes de GNOME y fontconfig si están disponibles. Android usa la escala de letra del sistema y, desde la API 31, los recursos de la paleta del sistema. En iOS los datos proceden de UIKit. Si falta la fuente del sistema, se mantienen las fuentes alternativas incluidas.

Para obtener el tema una vez sin cambiar las fuentes llama a `zest::desktop::native_theme(dark)`. Usa `zest::desktop::apply_native_theme(&mut ctx, dark)` para intentar cargar también la fuente del sistema en una vista integrada o fuera de pantalla. Los estilos explícitos de un botón prevalecen sobre los predeterminados del componente. Ejecuta [Studio](demos.md#studio) para probar el editor y comparar ambos modos de inicio.

El [diario de Android](android.md) con `-NativeTheme` cambia su paleta y los iconos de las barras del sistema cuando Android cambia de modo.

<p align="center">
  <img src="../android-native-light.png" width="32%" alt="Diario con el tema claro de Android">
  <img src="../android-native-dark.png" width="32%" alt="El mismo diario tras cambiar Android al modo oscuro">
</p>

### Controles de macOS

En macOS, el [ejemplo de ajustes](demos.md#ajustes-de-macos) usa el marco del sistema y consulta los colores y las métricas de fuente de AppKit y los ajustes Aumentar contraste y Reducir movimiento. El anfitrión comprueba los cambios al recuperar el foco. Zest dibuja los controles y gestiona la entrada, el foco y el árbol de accesibilidad sin necesitar una jerarquía de vistas SwiftUI.

Usa `Theme::macos(false)` para una vista previa clara en cualquier plataforma o `Theme::macos(true)` para una oscura. Hay botones compactos, interruptores al final de la fila, casillas, botones de opción, deslizadores, cuadros combinados y campos de texto. Llama a `theme.with_accent(Color::rgb(0x0069da))` para cambiar el acento y actualizar a la vez los colores de selección, foco y primer plano.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.theme = Theme::macos(false);
let mut query = TextBuffer::new("");
let mut size = 1;
let mut icons = true;
ctx.frame(FrameInput::new(420., 220.), |ui| {
    ui.add(TextEdit::search(&mut query).named("Search").placeholder("Search"));
    ui.segmented("Size", &mut size, &["Small", "Medium", "Large"]);
    ui.switch(&mut icons, "Show icons");
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`TextEdit::search` usa el editor normal e indica `submitted()` al pulsar Intro. `ui.segmented` devuelve `changed()` cuando cambia el índice asociado. Con el foco en un segmento, usa las flechas izquierda y derecha, Inicio o Fin para mover la selección. Ambos widgets funcionan también con temas clásicos.

## Formato de archivo

Cada archivo requiere `"version": 1`. Los valores sin especificar se heredan de `base`. Elige `light` (predeterminado), `dark` o `contrast`. La versión 1 admite archivos UTF-8 de hasta 64 KiB. Si hay un campo desconocido o un valor no válido, devuelve un error.

```rust
use zest::prelude::*;

let theme = Theme::from_json(r##"{
    "version": 1,
    "base": "dark",
    "colors": {
        "accent": "#74f0d4",
        "selection": "#369e8760",
        "on_accent": "#112921"
    },
    "components": {
        "button_background": "#305f53",
        "button_text": "#ffffff",
        "button_radius": 9,
        "button_padding": 12
    },
    "body": { "size": 15, "weight": 520 },
    "radius": 12,
    "transition_ms": 0
}"##)?;
assert_eq!(theme.colors.background, Theme::dark().colors.background);
assert_eq!(theme.colors.selection.0, [0x36, 0x9e, 0x87, 0x60]);
let export = theme.to_json()?;
assert_eq!(Theme::from_json(&export)?, theme);
# Ok::<(), zest::widgets::ThemeError>(())
```

| Parámetro | Valores |
| --- | --- |
| `colors` | Cadenas sRGB `#RRGGBB` o `#RRGGBBAA`, con el canal alfa al final |
| `body`, `heading`, `caption` | Fuente con `size` de 1 a 128 píxeles lógicos y `weight` entero de 1 a 1000 |
| `control_height` | De 1 a 512 píxeles lógicos |
| `gap` y `radius` | De 0 a 512 píxeles lógicos |
| `transition_ms` | De 0 a 60 000 milisegundos, cero desactiva las transiciones |

Los colores son `background`, `surface`, `raised`, `text`, `muted`, `border`, `control`, `accent`, `on_accent`, `selection`, `focus` y `danger`. El objeto opcional `components` acepta `button_background`, `button_text`, `label_text` y `heading_text` en hexadecimal, además de `button_radius` y `button_padding` de 0 a 512 píxeles lógicos y `editor_height` de 1 a 512. Asigna `"macos"` a `control_style` para usar la geometría y el dibujo de macOS con tu paleta, o `"classic"` para el estilo predeterminado. Los archivos antiguos usan `"classic"`. Omite un campo para mantener el estilo normal del componente. Los equivalentes en Rust están en `Theme::components`.

Prueba los tamaños de letra con las escalas, el diseño y las fuentes alternativas de tu aplicación.

## Recarga en vivo

Para una lectura puntual usa `Theme::read_json(path)`. Para observar el archivo conserva un `ThemeWatcher` junto al contexto. Solo el observador inicia un hilo de trabajo. Lee al arrancar y después cada 350 ms. Un cambio de contenido o un error de lectura despierta la vista. Llama a `poll` entre fotogramas para publicar el último resultado. El ejemplo funciona con cualquier anfitrión.

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
if source.poll() {
    ctx.theme = source.theme();
}
ctx.frame(Size::new(640.0, 480.0), |ui| {
    if let Some(message) = source.error() {
        ui.caption(message);
    }
    ui.heading("Live preview");
})?;
# Ok(()) }
# render(&mut ctx, &mut source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

El observador conserva el último tema válido si falla el análisis o se borra el archivo. Antes de la primera lectura válida usa la alternativa indicada. Al destruirlo termina la observación. La [integración en la galería](../../demos/gallery/src/theme.rs) usa `ui.set_theme` cuando consulta desde la vista.

## Edición visual

`ThemeEditor::new(theme)` crea un borrador en memoria. El editor incluye un selector de color, ajustes específicos de componentes y controles de espaciado, tipografía y duración de las transiciones. El método `show` actualiza la ventana en el siguiente fotograma. Coloca el editor en un panel desplazable y consérvalo entre fotogramas.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` crea un archivo nuevo sin sobrescribir otro existente. `ThemeEditor::open(path, ctx.repaint_signal())` abre uno existente. Ambos detectan cambios externos. Un borrador sin cambios se actualiza solo. Si cambian ambas versiones, el editor conserva el borrador local e informa del conflicto. En Studio, elige **Reload** para descartar las ediciones locales o **Save as** para guardar una copia. Un fallo de lectura conserva el borrador. Solo se escribe en disco al guardar de forma explícita.
