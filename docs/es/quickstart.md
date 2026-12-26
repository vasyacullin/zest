# Tu primera aplicación en Rust con Zest

[Zest](README.md) · [Documentación](index.md) · [English](../quickstart.md) · [Русский](../quickstart-ru.md) · [简体中文](../zh-CN/quickstart.md) · **Español** · [日本語](../ja/quickstart.md) · [Português (Brasil)](../pt-BR/quickstart.md)

**En esta página** · [Probar la biblioteca](#probar-la-biblioteca) · [Crear una ventana](#crear-una-ventana) · [Probar el formulario sin ventana](#probar-el-formulario-sin-ventana) · [Integrar en un renderizador existente](#integrar-en-un-renderizador-existente) · [Otras guías](#otras-guías)

## Probar la biblioteca

[Metal en equipos Mac con Intel](#metal-en-equipos-mac-con-intel) · [Inspector y mediciones](#inspector-y-mediciones) · [Menús anidados](#menús-anidados) · [Degradados](#degradados) · [Capas y opacidad](#capas-y-opacidad) · [Apariencia del sistema](#apariencia-del-sistema) · [Inicio en Windows](#inicio-en-windows)

Con Rust 1.95 o posterior, ejecuta una de estas aplicaciones desde la raíz del repositorio.

| Comando | Qué probar |
| --- | --- |
| `cargo run -p zest-gallery --locked` | Abre **Colors**, cambia un color del atardecer y pulsa **Source** para ver el código de la página. |
| `cargo run -p zest-gallery --example settings --locked` | En los ajustes de Zest, elige un tema [claro](../settings-light.png) u [oscuro](../settings-dark.png), el color de acento y el tamaño de los controles. |
| `cargo run -p zest-gallery --locked -- --page menus` | Abre un [menú anidado](../menus.png) y cambia el dibujo desde la barra superior o la lista lateral. |
| `cargo run -p zest-gallery --locked -- --page gradients` | Edita un [degradado](../gradients.png) y elige **Copy Rust** para copiar el código del relleno. |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | En el [mezclador de capas](../layers.png), selecciona **Boats** y reduce la opacidad de los veleros. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Edita una celda en **Editions**, prueba el autocompletado en **Source** y ajusta un tema en **Appearance** para guardarlo en JSON. |
| `cargo run -p zest-workbench --locked` | Gira el modelo en **Viewport**, edita un material y arrastra una pestaña al borde del panel contiguo. |
| `cargo run -p zest-adaptive --locked` | Añade una entrada al diario y ajusta el ancho de la ventana. Por debajo de 780 píxeles lógicos, la lista y la entrada se muestran por separado. |

En la galería, Ctrl+K abre los comandos, Ctrl+Mayús+T el editor de temas y Ctrl+Mayús+I el inspector de widgets. En macOS usa Command en lugar de Ctrl. Los cambios del diario se conservan hasta que termina el proceso.

### Metal en equipos Mac con Intel

En algunos Mac con Intel y macOS 15, al crear el dispositivo Metal aparece `Parent device is lost`. Si el registro de `wgpu` incluye `invalid value 'metal3.2'`, inicia la galería desde la raíz del repositorio con Python 3.

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

El [script](../../tools/metal31.py) selecciona Metal Shading Language 3.1 para Mac Intel con macOS 15 en una copia local de `wgpu-hal 30.0.1` bajo `target`. El cambio solo afecta a esa ejecución de Cargo. La galería funciona en Radeon R9 M370X, aunque la vista previa 3D de Workbench puede reiniciar la GPU. Intel Iris Pro puede presentar otro error del compilador de Metal.

### Inspector y mediciones

Pulsa **F12** en cualquier ventana del anfitrión estándar de Zest para abrir el [inspector](devtools.md). Activa la selección con el ratón y haz clic en un widget. Para probarlo en el navegador, abre el [ejemplo de WebGPU](webgpu.md).

La [tabla de resultados](README.md#pruebas-de-tiempo-de-cpu-por-fotograma) compara Zest, GPUI, gpui-fast y dear-imgui-rs en cinco escenas idénticas. Indica el tiempo de CPU en microsegundos para preparar cada fotograma. Sigue el [método y los comandos](benchmarks.md) para repetir la prueba en tu equipo.

### Menús anidados

Pulsa Ctrl+M para abrir **Menus**. En la barra superior elige **Design → Petals → Count → 8 petals**. En el menú vertical elige **Palette → Cool → Tide**. También puedes hacer clic con el botón derecho sobre el dibujo.

Usa `ui.menu_bar` para la barra horizontal y `ui.vertical_menu` para la lista vertical. Ambos aceptan el mismo árbol de `MenuItem`. Las ramas anidadas también funcionan en `ui.menu_button` y `ui.context_menu`.

```rust
use zest::prelude::*;

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").hint("Ctrl+S"),
        ]),
        MenuItem::new("Help", "help"),
    ]
}

fn menus(ui: &mut Ui<'_>) -> Option<&'static str> {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(200.), |ui| ui.vertical_menu(commands()));
    top.or(side)
}
```

Pulsa F10 para enfocar el menú superior y muévete con las flechas izquierda y derecha. En el [menú lateral](../menus-vertical.png), usa arriba y abajo. Intro o Espacio abren una rama o eligen un comando. La flecha derecha abre el siguiente nivel y Esc retrocede uno. En una [pantalla estrecha](../menus-touch.png), toca la flecha junto al nombre del menú superior para volver. `.checked(true)` muestra una marca y `.hint("Ctrl+S")` una pista. Asigna el atajo con `Shortcut`.

Si tu aplicación dibuja la interfaz en su propia pasada wgpu, prueba los [menús de `zest-immediate`](reference.md#elegir-una-api-para-menús). Anida llamadas a `ui.menu` dentro de `ui.menu_bar` y `ui.vertical_menu` y procesa las selecciones con `ui.menu_item`.

[Código de la galería](../../demos/gallery/src/menus.rs) · [Prueba de menús sin ventana](widgets.md#menús-anidados)

### Degradados

Pulsa **Ctrl+9** en la galería. Arrastra una parada o selecciónala y toca su nueva posición en la barra. Mayús+clic añade una parada con el color de ese punto. Re Pág y Av Pág alternan entre paradas. Las flechas las mueven un 1 % o un 10 % con Mayús. Desactiva **Layers** para ver el relleno sin los círculos.

**Copy Rust** copia la declaración `let fill = …`. Pégala en la función de la ventana antes de `ui.gradient_panel` para rellenar el panel. Este ejemplo crea un degradado lineal de tres colores.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let fill = Gradient::angled(35_f32.to_radians(), [
        (0., Color::rgb(0x2a166c)),
        (0.4, Color::rgb(0x11d6d1)),
        (1., Color::rgb(0xffec99)),
    ]);
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, &fill, |_| {});
}
```

El [ejemplo de GradientEditor](widgets.md#edición-de-degradados) muestra cómo añadir una barra y un selector de color para la parada activa.

### Capas y opacidad

Pulsa **Ctrl+0** en la galería. Elige **Scene** para cambiar todo el paisaje o **Sky**, **Peaks** o **Boats** para un grupo. Ajusta la opacidad, la saturación, el brillo y el contraste. Activa **Original** para ver la imagen inicial sin perder los ajustes. **Copy Rust** copia los parámetros de la capa seleccionada.

Para atenuar un panel de texto y botones, aplica el efecto al grupo. Zest dibuja juntos los elementos superpuestos y después compone la imagen con la opacidad elegida.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let layer = Layer::opacity(0.7).saturation(0.3);
    let panel = Panel::column().padding(16.).background(Color::rgb(0x31498a));
    ui.layer_panel(panel, layer, |ui| {
        ui.add(Label::new("Preview").color(Color::WHITE));
    });
}
```

Usa `ui.set_layer(&response.id, layer)` en un widget existente. En un lienzo usa `p.with_layer(layer, |p| …)` o `p.with_opacity(0.5, |p| …)`. La opacidad va de 0 a 1. Incluso a cero los widgets conservan el espacio, el foco y la recepción de eventos. Envuélvelos en `ui.enabled(false, |ui| …)` para desactivar la interacción.

### Apariencia del sistema

Zest conserva el tema de la aplicación por defecto. Activa la opción en cada ventana para usar colores, fuentes y medidas de la plataforma. En la versión 0.3.0 de crates.io, usa `.with_native_theme(true)`. El ejemplo siguiente usa la API nueva del repositorio local. Si una fuente del sistema no está disponible, Zest recurre a las incluidas.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
    run_with(options, Context::new(), |ui| {
        ui.heading("Notes");
        if ui.button("Close").clicked() {
            ui.close();
        }
    })
}
```

En macOS, la ventana usa el marco del sistema. Zest obtiene los colores, el tamaño de letra y las preferencias de accesibilidad de AppKit y dibuja los widgets en la GPU. En cualquier plataforma, asigna `ctx.theme = Theme::macos(false)` para una vista clara o usa `Theme::macos(true)` para la oscura.

En el [ejemplo de ajustes](../../demos/gallery/examples/settings.rs), pulsa ⌘F, escribe «шрифт» y pulsa Intro. Usa ⌘1–⌘5 para cambiar de sección. Los cambios solo afectan a esa ventana hasta que se cierra.

`.with_native_theme(true)` sigue activando la apariencia del sistema. Studio la usa al iniciarse y en macOS mantiene la barra de título y los botones del sistema. Añade `-- --classic` para comparar el tema y la barra de título de Zest. Consulta la [guía de temas](themes.md).

### Inicio en Windows

Compila las tres demos principales sin consola para iniciarlas con doble clic en el Explorador de Windows. Con la configuración predeterminada de Cargo, los archivos `.exe` aparecen en `target/release`.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## Crear una ventana

Fuera del repositorio, ejecuta `cargo new hello-zest` y entra en el directorio `hello-zest`. Añade [`zest-ui` de crates.io](https://crates.io/crates/zest-ui) en la sección `[dependencies]` de `Cargo.toml`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Si tienes una copia local del repositorio junto a `hello-zest`, usa esta dependencia por ruta.

```toml
zest = { path = "../zest", features = ["desktop"] }
```

Sustituye el contenido de `src/main.rs` por el siguiente código. Si traduces las etiquetas, comprueba la [cobertura de las fuentes](fonts.md). Usa `Context::with_fonts(&[font_bytes, fallback_bytes])` con `run_with` para cargar las tuyas.

```rust
use zest::prelude::*;

#[derive(Default)]
struct Form {
    name: TextBuffer,
    greeting: String,
}

impl Form {
    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Welcome");
        let field = ui.add(
            TextEdit::new(&mut self.name)
                .named("Name")
                .placeholder("What is your name?"),
        );
        let name = self.name.text().trim();
        let greet = ui.add_enabled(!name.is_empty(), Button::new("Say hello").primary());
        if !name.is_empty() && (field.submitted() || greet.clicked()) {
            self.greeting = format!("Hello, {name}!");
        }
        ui.label(&self.greeting);
    }
}

fn main() -> zest::desktop::Result {
    let mut form = Form::default();
    run("My app", move |ui| form.show(ui))
}
```

Ejecuta `cargo run`. Escribe un nombre y pulsa Intro o el botón. El botón permanece desactivado si el campo está vacío. `Form` guarda los datos entre fotogramas. Zest conserva el estado de los widgets, el foco, el desplazamiento y el diseño. Usa `ui.add_keyed` o `ui.push_id` para dar claves estables a las filas que puedas reordenar o filtrar.

## Probar el formulario sin ventana

Añade la prueba al final del mismo archivo y ejecuta `cargo test`. Usa los mismos controles sin necesidad de un dispositivo gráfico.

```rust
#[test]
fn greeting() -> Result<(), zest::widgets::testing::TestError> {
    use zest::widgets::testing::{Harness, Query};

    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(360., 300.),
        Form::default(),
        Form::show,
    )?;
    app.find(Query::new().named("Name"))?.type_text("Lena")?;
    app.find_visible(Query::new().named("Say hello"))?.tap()?;
    assert_eq!(app.state.greeting, "Hello, Lena!");
    Ok(())
}
```

## Integrar en un renderizador existente

Activa `features = ["widgets", "gpu"]` y usa `zest::gpu::wgpu`. Llama a `Renderer::from_device` con tu dispositivo, cola y formato del búfer de color. Pasa el renderizador a `FrameRenderer::new`. Crea el fotograma con `Context::frame`, llama a `FrameRenderer::bundle` y ejecuta el `RenderBundle` resultante en tu pasada de renderizado. Consulta la [guía de integración](widgets.md#integración-en-una-aplicación-wgpu) y la [prueba de GPU](../../demos/gallery/src/gpu_checks.rs).

Si la textura de una capa cambia en cada fotograma, llama una vez a `FrameRenderer::prepare_bundle`. Después llama a `prepared.encode(&mut encoder)` en cada fotograma tras actualizar la textura y antes de iniciar la pasada principal. Dentro de ella, ejecuta el paquete con `pass.execute_bundles([bundle])`. Con `FrameRenderer::bundle`, el contenido de las capas queda fijado al grabar.

En el módulo integrado `zest-immediate`, tanto `Ui` como `DrawListMut` ofrecen `with_layer` y `with_opacity`. El efecto se aplica a los comandos de la lista elegida. Para texturas dinámicas de un grupo, usa `WgpuRenderer::prepare_draw_data`.

Los shaders de la interfaz están en [módulos WESL](../../crates/zest-gpu/src/shaders). Los módulos enlazados se compilan en WGSL en `OUT_DIR` de Cargo. Para una pasada personalizada, consulta el [shader del material](../../demos/workbench/src/shaders) y la [creación de la canalización](../../demos/workbench/src/gpu.rs).

## Otras guías

- [Widgets, animación, entrada y listas virtuales](widgets.md)
- [Temas y recarga en vivo desde JSON](themes.md)
- [Gráficos vectoriales y transformaciones](paths.md)
- [Comandos, historial, tablas y paneles](extras.md)
- [Medición del rendimiento](performance.md)
- [Accesibilidad en el escritorio](accessibility.md)
- [Android](android.md) y [compatibilidad experimental con iOS](ios.md)
