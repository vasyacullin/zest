# Widgets de Zest, entrada e integración con wgpu

[Zest](README.md) · [Documentación](index.md) · [English](../widgets.md) · [Русский](../ru/widgets.md) · [简体中文](../zh-CN/widgets.md) · **Español** · [日本語](../ja/widgets.md) · [Português (Brasil)](../pt-BR/widgets.md)

**En esta página** · [Cómo se construye un fotograma](#cómo-se-construye-un-fotograma) · [Identidad y entrada](#identidad-y-entrada) · [Disposición y widgets personalizados](#disposición-y-widgets-personalizados) · [Editores, imágenes y trabajo en segundo plano](#editores-imágenes-y-trabajo-en-segundo-plano) · [Listas y pruebas sin ventana](#listas-y-pruebas-sin-ventana) · [Integración en una aplicación wgpu](#integración-en-una-aplicación-wgpu) · [Cuadrícula y estilos de controles](#cuadrícula-y-estilos-de-controles) · [Paneles, imágenes y efectos](#paneles-imágenes-y-efectos) · [Decoración de ventanas y servicios de escritorio](#decoración-de-ventanas-y-servicios-de-escritorio)

Activa `desktop` para abrir una ventana nativa. Usa `widgets` para generar fotogramas solo en CPU o `widgets,gpu` para integrarlos en un renderizador existente. Añade las características opcionales que requiera cada ejemplo, como `images` y `shell`. Consulta la [tabla de características de Cargo](reference.md#elegir-las-características).

## Cómo se construye un fotograma

[Varias ventanas](#varias-ventanas)

Los datos pertenecen a la aplicación. Cada ventana mantiene un `Context` para la entrada, las identidades, la disposición, las cachés de texto y las animaciones. Un `Ui` solo existe durante una declaración de la interfaz. Un `Frame` es propietario de la instantánea de la disposición, las órdenes de dibujo en su orden de ejecución y las texturas visibles en CPU. Por ello puede seguir existiendo tras la siguiente declaración.

```no_run
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut name = TextBuffer::new("Zest");
    let mut greeting = String::new();
    run("Hello", move |ui| {
        ui.heading("Welcome");
        let submitted = ui.text_edit(&mut name, "Your name").submitted();
        let clicked = ui.primary_button("Say hello").clicked();
        if submitted || clicked {
            greeting = format!("Hello, {}!", name.text());
        }
        ui.label(&greeting);
    })
}
```

Usa `run_with(WindowOptions::new("Title"), context, view)` para ajustar el tamaño inicial, el tamaño mínimo, el backend gráfico y el panel raíz. Para asignar un icono a la ventana nativa, configura `options.icon` con `Some(zest::desktop::WindowIcon::from_rgba(pixels, width, height)?)` y pasa píxeles RGBA8 contiguos con alfa sin premultiplicar. Windows también usa el icono en la barra de tareas. Las plataformas con un icono común a toda la aplicación lo toman de los metadatos del paquete o del lanzador.

`ui.close()` solicita una salida ordenada. `ui.minimize()` minimiza la ventana en el escritorio o envía la tarea de Android al segundo plano. Al integrar Zest, el anfitrión puede leer ambas solicitudes en `Frame`. Los indicadores duran un fotograma y el cierre tiene prioridad. En el escritorio, el bucle duerme mientras está inactivo. Usa `ui.request_repaint_after(duration)` para programar otro fotograma para una animación o una respuesta temporizada.

La vista se ejecuta una vez por construcción. Asegúrate de declarar cada widget siempre que deba estar presente. Por ejemplo, obtén la respuesta del botón antes de combinarla con otra condición. La evaluación en cortocircuito de `a || ui.button(...).clicked()` puede hacer que falte el botón durante un fotograma. Los cambios de datos afectan a los controles declarados después en la misma clausura. Las ediciones integradas solicitan otro fotograma para actualizar los elementos hermanos anteriores. Llama a `ui.request_repaint()` si tu lógica necesita el mismo comportamiento.

### Varias ventanas

Llama a `run_windows` una sola vez en el hilo principal. Cada `DesktopWindow` tiene su propio contexto, dispositivo GPU y calendario de redibujado. Comparte explícitamente los datos de la aplicación. Por ejemplo, un botón de una ventana puede reactivar otra que esté inactiva.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

```no_run
use std::cell::Cell;
use zest::prelude::*;

let count = Cell::new(0_u32);
let preview = Context::new();
let signal = preview.repaint_signal();
let edit = DesktopWindow::new(WindowOptions::new("Tools"), Context::new(), |ui| {
    if ui.button("Add item").clicked() {
        count.set(count.get() + 1);
        signal.request();
    }
});
let view = DesktopWindow::new(WindowOptions::new("Preview"), preview, |ui| {
    ui.label(format!("Items  {}", count.get()));
});
run_windows([edit, view])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Al cerrar una ventana, la otra sigue funcionando. Un `RepaintSignal` mantiene una referencia débil. Su método `request()` devuelve false cuando el contexto ya no existe. `DesktopWindow::with_gpu` también pasa un `&mut FrameRenderer` a la función de retorno. La [vista previa de materiales](../../demos/workbench/src/gpu.rs) usa este mecanismo para renderizar en una textura. Usa `gpu.renderer().id()` como clave de caché de los objetos de GPU. Cuando cambia `RendererId`, vuelve a crear las canalizaciones y registra de nuevo las texturas, aunque el adaptador de GPU sea el mismo.

Cuando wgpu indica que se ha perdido el dispositivo, el gestor de ventanas conserva el estado de la aplicación y de los widgets, sustituye el renderizador y reconstruye la interfaz en el dispositivo nuevo. La entrada procesada por el fotograma se consume una sola vez. El nuevo renderizador debe presentar un fotograma correctamente antes de otro intento de recuperación. Los errores del código de la aplicación llegan al código que lo invocó, incluidos los fallos de validación sin pérdida de dispositivo.

## Identidad y entrada

[Menús y atajos de teclado](#menús-y-atajos-de-teclado) · [Menús anidados](#menús-anidados) · [Puntero y entrada táctil](#puntero-y-entrada-táctil) · [Barras del sistema y teclados en pantalla](#barras-del-sistema-y-teclados-en-pantalla) · [Soltar archivos](#soltar-archivos)

Los controles estáticos se identifican por el lugar de la llamada en el código fuente y la ruta de identificadores que la rodea. En bucles y funciones auxiliares llamadas desde distintos puntos, usa `add_keyed` o `push_id` con identificadores estables del modelo de datos. Puedes cambiar las etiquetas sin perder el foco. Repetir un ID bajo el mismo padre hace fallar la reconciliación. Al quitar un nodo se descarta su estado de interacción. Un `SemanticTarget` obtenido antes de quitarlo no puede actuar sobre una instancia posterior con la misma clave.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let entries = [(51, "Olive"), (72, "Lemon")];
let mut selected = 51;
let frame = ctx.frame(Size::new(420.0, 220.0), |ui| {
    for (id, name) in entries {
        let row = Button::new(name).selected(selected == id);
        if ui.add_keyed(id, row).clicked() {
            selected = id;
        }
    }
})?;
assert!(frame.stats.textures > 0);
# Ok::<(), zest::widgets::UiError>(())
```

- `clicked()` incluye la liberación del puntero y la activación por teclado o semántica. `activations()` conserva los orígenes cuando llegan varias acciones juntas.
- `changed()` indica que cambió el valor vinculado. `submitted()` señala la pulsación de Enter en un editor de una línea. `input_rejected()` avisa de que se alcanzó un límite de tamaño.
- `has_focus()`, `hovered()`, `pressed()` y `rect` reflejan la geometría de la última entrada procesada. Para obtener el rectángulo recién calculado, usa `frame.layout.bounds(&id)`.
- `ui.enabled(false, |ui| ...)` desactiva una rama completa. `ui.modal` crea un diálogo a nivel de ventana. Decláralo en cada fotograma mientras siga abierto y omítelo para restaurar el foco anterior. Solo puede haber un diálogo modal de alto nivel abierto por ventana. Comprueba `ui.pressed_outside()` dentro del diálogo para permitir cerrarlo pulsando sobre el fondo. Un cuadro combinado dentro del diálogo tiene su propio ámbito de foco anidado.
- Usa Tab y Mayús+Tab para recorrer los controles. Los deslizadores admiten las flechas, Page Up, Page Down, Home y End. La capa de plataforma gestiona el texto sin formato del portapapeles y la posición de los candidatos del IME.

### Menús y atajos de teclado

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut preset = 1;
let mut saved = None;
let save = Shortcut::command('S');
let mut view = |ui: &mut Ui<'_>| {
    ui.combo_box("Quality", &mut preset, ["Draft", "Normal", "Print"]);
    let button = ui.primary_button("Save");
    ui.tooltip(&button, save.to_string());
    if ui.take_shortcut(save) || button.clicked() {
        saved = Some(preset);
    }
};
let viewport = Size::new(380.0, 240.0);
ctx.frame(viewport, &mut view)?;
assert!(ctx.handle_event(Event::Shortcut(save)));
ctx.frame(viewport, view)?;
assert_eq!(saved, Some(1));
# Ok::<(), UiError>(())
```

`ComboBox::new` recibe el índice de selección y las etiquetas. Define `.placeholder(...)` para cuando no haya índice seleccionado. Con la lista abierta, recorre las opciones con las flechas. Enter selecciona y Escape cierra la lista. Al pasar el puntero aparece una ayuda emergente por encima de los recortes habituales de los paneles.

Usa `menu_button` para las acciones y `context_menu` sobre una respuesta existente. Ambos devuelven una sola vez la acción elegida. Declara el menú junto con su propietario en cada fotograma. Un clic derecho apunta al antecesor registrado más cercano. La tecla de menú o Mayús+F10 inicia la búsqueda en el control con foco. Las flechas arriba y abajo recorren las opciones de forma circular. Home y End llevan a la primera y la última opción disponibles. Un clic fuera consume la pulsación y cierra el menú.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

let mut app = Harness::new(Context::new(), FrameInput::new(360., 260.), 0u32, |count, ui| {
    let actions = || [
        MenuItem::new("Add", 1),
        MenuItem::new("Reset", 0).enabled(*count != 0),
    ];
    let selected = ui.menu_button("Edit", actions());
    let counter = ui.button(format!("Count {count}"));
    let context = ui.context_menu(&counter, actions());
    match selected.or(context) {
        Some(0) => *count = 0,
        Some(step) => *count += step,
        None => {}
    }
})?;
app.find(Query::new().named("Count 0"))?.context_menu()?;
app.key(Key::Enter)?;
assert_eq!(app.state, 1);
# Ok::<(), zest::widgets::testing::TestError>(())
```

Cambiar las etiquetas, el orden, las pistas o la disponibilidad de los elementos cierra el menú y descarta las selecciones pendientes. Usa `MenuItem::key(document_id)` si las etiquetas pueden seguir iguales al cambiar el destino. `hint` muestra un atajo sin asignarlo. Un menú contextual cerrado no consume un iterador perezoso de entradas.

`Shortcut::command` usa las posiciones físicas de letras y dígitos con Ctrl en Windows y Linux y Command en macOS. Un teclado con distribución cirílica conserva las mismas teclas de acceso rápido. Usa `.shift()` para Mayús o `Shortcut::function(6)` para F6. El ámbito activo consume el atajo coincidente una sola vez. Los editores conservan sus propios atajos de portapapeles, selección y deshacer. La composición del IME inhibe las combinaciones de teclas de la aplicación.

### Menús anidados

Pasa un árbol de valores `MenuItem` a `ui.menu_bar` para una barra horizontal, a `ui.vertical_menu` para una lista vertical permanente o a `ui.menu_button` o `ui.context_menu` para un menú emergente. Solo los elementos hoja contienen acciones. El menú devuelve `Some(action)` una vez en el punto de declaración. Las acciones pueden tomar prestados datos de la aplicación sin implementar `Clone`.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").enabled(false),
        ]),
        MenuItem::new("Guides", "guides").checked(true),
    ]
}

let mut app = Harness::new(Context::new(), FrameInput::new(860., 480.), None, |chosen, ui| {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(180.), |ui| ui.vertical_menu(commands()));
    if let Some(action) = top.or(side) {
        *chosen = Some(action);
    }
})?;
let bar = app.find(Query::new().role(SemanticRole::MenuBar))?.target().id().clone();
app.find(Query::new().within(&bar).named("File"))?.focus()?;
for key in [Key::Down, Key::Right, Key::Down, Key::Enter] {
    app.key(key)?;
}
assert_eq!(app.state, Some("svg"));
# Ok::<(), zest::widgets::testing::TestError>(())
```

| Entrada | Resultado |
| --- | --- |
| F10 | Enfoca el primer encabezado disponible de la barra. |
| Izquierda / derecha en la barra | Enfoca el encabezado anterior o siguiente. |
| Abajo / arriba en un encabezado | Abre el primer o el último elemento hijo disponible. |
| Arriba / abajo en una lista vertical | Recorre los comandos disponibles de forma circular. |
| Derecha en una rama | Abre la rama y enfoca el primer comando disponible. |
| Enter, espacio, clic o toque | Abre una rama o ejecuta una acción de hoja y cierra el menú. |
| Izquierda / Escape en un submenú | Vuelve al nivel anterior y devuelve el foco al elemento padre. |
| Mover el puntero por la barra abierta | Cambia de rama sin hacer clic. |

Los submenús se abren junto al elemento padre y cambian de lado cerca del borde. Si falta espacio, un solo panel muestra el nivel actual y una fila para volver. Los paneles largos se desplazan por separado. La navegación por teclado omite ramas vacías, separadores y filas desactivadas. La aplicación es propietaria del valor que muestra `.checked(bool)`. Usa `.key(...)` para destinos dinámicos, incluidos los comandos anidados. Consulta el [ejemplo interactivo](demos.md#menús-anidados).

### Puntero y entrada táctil

El anfitrión envía posiciones en píxeles lógicos en `Event`. En una pantalla táctil, usa `Event::Touch { id, phase, position }` con un ID de contacto estable. Envía `TouchPhase::Start`, los movimientos que haya y, por último, `End` o `Cancel`. El gestor de escritorio ya traduce estos eventos. Evita generar un segundo clic de ratón.

El primer contacto controla el gesto. Un toque se activa al soltar. Si el contacto se desplaza más de seis píxeles lógicos, se cancela el toque incluso en el límite del desplazamiento. Arrastrar un deslizador en horizontal cambia su valor. En vertical desplaza sus contenedores antecesores. Los lienzos interactivos, las pestañas y los tiradores de las barras de desplazamiento reciben directamente los arrastres.

El desplazamiento conserva el área inicial aunque se desmonten filas. El movimiento sobrante se transmite a los padres hasta el límite modal. Los contactos adicionales se ignoran salvo en un `CanvasView`, donde un segundo dedo permite hacer zoom con un gesto de pinza y desplazar la vista.

Envía `Event::Focus(false)` al perder el foco o `Event::Cancel` al suspender la aplicación. La pérdida de foco cancela los gestos y la composición del IME, y bloquea la entrada de teclado. Envía `Event::Focus(true)` cuando la ventana vuelva a activarse. Zest solo devuelve el foco al widget anterior si la instancia original sigue visible, habilitada y permitida en el ámbito modal actual. Una instancia nueva con la misma clave no hereda la entrada.

### Barras del sistema y teclados en pantalla

Mantén `FrameInput` y todos los eventos de puntero en coordenadas lógicas de la ventana completa. En `Context::safe_area` indica los píxeles lógicos reservados en cada borde. Android lo hace automáticamente. Si el teclado cubre la barra de navegación, reserva el mayor de los dos márgenes inferiores. Si el anfitrión ya ha reducido la superficie para excluir una barra, deja ese borde a cero.

`ui.viewport()` devuelve el tamaño utilizable. `ui.content_rect()` también indica su origen dentro de la ventana. Los márgenes distintos de cero recortan la raíz y permiten desplazarla hasta el campo con foco sin cambiar su ID. Los elementos emergentes usan el mismo rectángulo disponible. La disposición del fotograma y la salida de la GPU siguen cubriendo toda la ventana.

```rust
use zest::prelude::*;
let mut ctx = Context::new();
ctx.safe_area = Edges { top: 24., bottom: 288., ..Edges::default() };
let frame = ctx.frame(FrameInput::new(390., 844.), |ui| {
    assert_eq!(ui.content_rect(), Rect::from_xywh(0., 24., 390., 532.));
    ui.label("Above the keyboard");
})?;
assert_eq!(frame.layout.viewport(), Size::new(390., 844.));
# Ok::<(), UiError>(())
```

### Soltar archivos

`Event::HoveredFile`, `HoveredFileCancelled` y `DroppedFile` transportan los eventos nativos de arrastre de archivos. Llama a `ui.hovered_files()` para dar indicaciones visuales y a `ui.take_dropped_files()` una vez para recibir las rutas en el ámbito activo. Comprueba el tipo y el tamaño de cada archivo antes de abrirlo. Estos eventos de ventana pueden llegar mientras la aplicación de origen aún tiene el foco del teclado.

## Disposición y widgets personalizados

[Color y deslizadores personalizados](#color-y-deslizadores-personalizados) · [Edición de degradados](#edición-de-degradados) · [Efectos de capa](#efectos-de-capa) · [Navegación por un documento](#navegación-por-un-documento) · [Animación](#animación)

Los paneles usan píxeles lógicos y Flexbox. Una fila centra los hijos en el eje transversal y una columna los estira. Usa `.grow()` para ocupar el espacio sobrante, `.wrap()` para permitir saltos de línea, `.scroll()` para crear un área de desplazamiento con recorte y `.absolute(x, y)` para colocar un elemento fuera del flujo normal. Hay barras de desplazamiento en ambos ejes. Al llegar a un borde interno, el movimiento de la rueda que sobra pasa al padre. En el escritorio, Mayús+rueda desplaza en horizontal.

Usa `Label::new(title).ellipsize()` para una etiqueta de una línea que pueda acortarse. El texto compuesto se ajusta al ancho asignado sin dividir un grupo de grafemas. El nombre completo permanece en el árbol semántico. `response.truncated()` indica si hubo truncamiento en el último fotograma terminado y `ctx.displayed_label(&response.id)` devuelve la cadena dibujada tras calcular la disposición. Esto permite mostrar el título completo en una ayuda emergente o probar una disposición estrecha.

```rust
use zest::prelude::*;

struct Gain<'a>(&'a mut f32);

impl Widget for Gain<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        ui.column(|ui| {
            ui.caption(format!("Gain  {:.1} dB", self.0));
            ui.add(Slider::new(self.0, -24.0..=6.0).named("Gain").step(0.5))
        })
    }
}

let mut ctx = Context::new();
let mut gain = -3.0;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let card = Panel::column().padding(12.0).radius(10.0)
        .shadow(Shadow::new(18., Color::BLACK.alpha(72).linear()).offset(0., 5.))
        .background(ui.theme().colors.surface);
    ui.panel(card, |ui| { ui.add(Gain(&mut gain)); });
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`Panel::shadow` proyecta la silueta redondeada del panel detrás del fondo. Solo los antecesores la recortan. La sombra no afecta a la disposición, al desplazamiento ni a la detección de impactos. Su radio de desenfoque es la distancia en píxeles lógicos a la que el filtro llega a cero. En un lienzo propio, llama a `painter.shadow(bounds, radius, shadow)` antes del relleno. El shader evalúa el filtro con una instancia en el mismo lote que las formas normales, sin textura intermedia.

Usa `ui.region` si el propio widget compuesto necesita un rol, foco o activación. Los clics en controles anidados corresponden al control anidado.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut pinned = false;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let props = SemanticProperties::default().named("Brushes").test_id("brushes");
    let (row, _) = ui.region(
        "brushes", Panel::row().gap(12.0), SemanticRole::Row, props,
        |ui, _| {
            ui.label("Brushes");
            ui.checkbox(&mut pinned, "Pin");
        },
    );
    if row.clicked() {
        ui.label("Selected brushes");
    }
})?;
# Ok::<(), UiError>(())
```

`ui.canvas` recibe un nombre, un estilo, un indicador de interacción y una clausura de dibujo. Mueve los datos que necesites para dibujar a la clausura. Zest la llama tras calcular la disposición y aplicar el recorte efectivo. Usa `CanvasInfo::bounds` para las coordenadas locales y el `Response` devuelto para las posiciones y la captura del puntero y las teclas. `Color::rgb` acepta sRGB empaquetado. Llama a `.linear()` para las primitivas de dibujo. Las líneas tienen extremos redondeados y los rectángulos redondeados admiten un borde interior. Consulta [controls.rs](../../demos/gallery/src/controls.rs) y [canvas.rs](../../demos/gallery/src/canvas.rs).

`Panel::radius` redondea el fondo y el borde. Usa `Panel::clip_rounded` para recortar también el contenido hijo, la zona de detección del puntero y las barras de desplazamiento. Activa el desplazamiento si hay desbordamiento. `Image::radius` sigue la parte visible de la imagen tras ajustarla. Para un retrato circular, combina un tamaño cuadrado, `ImageFit::Cover` y un radio igual a la mitad del lado. En un lienzo propio puedes llamar a `Painter::with_rounded_clip` para capas individuales. Consulta el [selector de color](../../demos/gallery/src/images.rs).

Parte de `Theme::light()`, `Theme::dark()` o `Theme::high_contrast()`. Configura `context.theme` antes del primer fotograma. `ui.set_theme` programa un cambio de tema de la ventana para el fotograma siguiente y `ui.with_theme` cambia el tema de un subárbol en la declaración actual. Asigna `Duration::ZERO` a `theme.transition` para desactivar las transiciones integradas y `ui.animate`.

### Color y deslizadores personalizados

Guarda `ColorPicker` junto a tus datos. Usa `.opaque()` para ocultar la opacidad. El selector recuerda el tono en grises y negro. Al editar un valor incompleto, `color()` conserva el último valor válido y `has_valid_input()` permite controlar si se puede pulsar Guardar. `set_color` sustituye el borrador al elegir otra muestra de color.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut picker = ColorPicker::new("Ink", Color::rgb(0x8046ec));
let mut value = 0.4;
ctx.frame(Size::new(360., 440.), |ui| {
    if ui.add(&mut picker).changed() {
        let ink = picker.color();
        assert_eq!(Color::from_hex(&ink.to_hex()), Some(ink));
    }
    let ink = picker.color();
    ui.add(Slider::new(&mut value, 0.0..=1.0).named("Strength").paint(move |p, info| {
        let track = info.track(12.);
        if !track.is_empty() {
            p.gradient(LinearGradient::horizontal(
                track, Color::BLACK.linear(), ink.linear()
            ).radius(6.))?;
        }
        p.circle(info.thumb(), 8., info.canvas.theme.colors.text.linear())
    }));
})?;
# Ok::<(), UiError>(())
```

En el campo de color, las flechas ajustan la saturación y el valor. Mantén Mayús para dar pasos mayores. Home y End fijan la saturación mínima y máxima. Page Down y Page Up seleccionan negro y brillo máximo. El tono y la opacidad usan deslizadores normales. `Slider::paint` solo modifica su apariencia. Recibe el valor limitado al intervalo, la fracción, la disposición, el estado y el mismo eje que usa el puntero.

`Color::from_hex` lee `#RRGGBB` y `#RRGGBBAA` con alfa al final. El selector también admite valores sin `#`. `SrgbGradient::new(bounds, corners)` recibe cuatro colores en bytes sRGB en este orden: superior izquierdo, superior derecho, inferior izquierdo e inferior derecho. Dibuja con `p.srgb_gradient(...)` para obtener el mismo degradado que en el campo de color. `p.gradient(...)` interpola dos paradas en luz lineal.

### Edición de degradados

`ui.gradient_panel` aplica un [degradado con varias paradas](paths.md#degradados-con-varias-paradas) a un panel. Sustituye el fondo y respeta el radio de las esquinas, el borde, la sombra y la transformación existentes. En un lienzo usa `p.fill_gradient(bounds, radius, &fill)`.

```rust
use zest::prelude::*;

let fill = Gradient::angled(35_f32.to_radians(), [
    (0., Color::rgb(0x283782)),
    (0.4, Color::rgb(0x11d6d1)),
    (1., Color::rgb(0xffec99)),
]);
let mut editor = GradientEditor::new("Sky", fill)?;
let mut picker = ColorPicker::new("Stop", editor.selected_color());
let mut ctx = Context::new();
ctx.frame(FrameInput::new(440., 580.), |ui| {
    let selection = (editor.selected(), editor.gradient().stops().len());
    ui.add(&mut editor);
    if selection != (editor.selected(), editor.gradient().stops().len())
        || picker.color() != editor.selected_color()
    {
        picker.set_color(editor.selected_color());
    }
    if ui.add(&mut picker).changed() {
        editor.set_selected_color(picker.color());
    }
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, editor.gradient(), |_| {});
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Conserva ambos editores en el estado de la aplicación. La banda muestra las paradas de izquierda a derecha para todos los tipos de relleno. Toca un marcador para seleccionarlo. Arrástralo o toca un espacio vacío para moverlo. Mayús+clic añade el color muestreado.

Page Up y Page Down seleccionan una parada vecina. Las flechas mueven la parada un 1 % o un 10 % con Mayús. Home y End la llevan a los extremos. Enter inserta una parada en el hueco más amplio. Delete elimina una parada si quedan más de dos. El intervalo semántico del deslizador va de 0 a 100.

`Response::changed()` informa de las ediciones de la banda, incluidos los cambios de orden de las paradas. Lee `selected()` para seguir la selección por separado. El [ejemplo de Gallery](../../demos/gallery/src/gradients.rs) añade botones táctiles para recorrer, insertar y quitar paradas, y exporta una expresión Rust para el relleno.

### Efectos de capa

`Ui::layer_panel` compone en conjunto la sombra, el fondo, los hijos, los indicadores de foco y las barras de desplazamiento del panel. Se puede desvanecer todo el panel sin cambiar antes de la composición el contraste entre el texto y su propio fondo.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>, opacity: f32) {
    let effect = Layer::opacity(opacity).saturation(0.4);
    let panel = Panel::column().background(Color::WHITE).padding(12.);
    ui.layer_panel(panel, effect, |ui| {
        ui.label("Preview");
        ui.button("Open");
    });
}
```

Llama a `ui.set_layer(&id, effect)` con el ID de un panel con clave o el de la respuesta de un control para aplicar un efecto a un subárbol existente. Para cada ID prevalece el último ajuste del fotograma. Cambiar solo estos ajustes conserva la disposición, la semántica y la entrada incluso con opacidad cero. Usa `ui.enabled(false, …)` para desactivar la entrada u omite el subárbol para retirarlo de la vista. Consulta el [orden de composición y los intervalos](paths.md#capas-aisladas) y el [ejemplo interactivo](demos.md#mezclador-de-capas).

### Navegación por un documento

Mantén un `CanvasView` en el estado de la aplicación por cada área de visualización interactiva. El centro usa coordenadas del documento. El zoom indica el número de píxeles lógicos por unidad del documento. La conversión de DPI se aplica aparte. El [mapa de transporte](../../demos/gallery/src/map.rs) muestra cómo descartar partes no visibles de una cuadrícula regular, seleccionar una estación y dibujar etiquetas.

```rust
use zest::prelude::*;

fn map(ui: &mut Ui<'_>, camera: &mut CanvasView) {
    let label = ui.canvas_text("Origin", ui.theme().body).unwrap();
    let style = Style { height: Length::Px(280.), ..Default::default() };
    ui.canvas_view("Document grid", style, camera, move |p, info, view| {
        let origin = Point::new(0., 0.);
        let step = Size::new(64., 64.);
        let (cols, rows) = view.visible_cells(origin, step, 1_000, 1_000);
        for y in rows {
            for x in cols.clone() {
                let dot = Point::new(x as f64 * step.width, y as f64 * step.height);
                p.circle(view.transform.map(dot), 2., info.theme.colors.muted.linear())?;
            }
        }
        label.paint(p, view.transform.map(origin), info.theme.colors.text)
    });
}

let mut ctx = Context::new();
let mut camera = CanvasView::default();
camera.set_zoom_range(0.5, 4.);
ctx.frame(FrameInput::new(520., 360.), |ui| map(ui, &mut camera))?;
# Ok::<(), UiError>(())
```

Arrastra o pulsa las flechas para desplazar la vista. Mayús aumenta el paso de las flechas. Page Up y Page Down aplican zoom en el centro. Ctrl+rueda (Command en macOS) amplía o reduce bajo el puntero. Un gesto con dos dedos permite mover el punto de enfoque al cambiar la escala. La rueda sin modificadores desplaza el panel contenedor. Al integrar Zest, el anfitrión puede enviar `Event::Zoom { position, factor }` directamente.

`CanvasProjection::visible` es un rectángulo conservador en coordenadas del documento que sirve para consultar un índice. El dibujante aplica el recorte completo, incluidos los antecesores redondeados. Para seleccionar a partir de la entrada, llama a `camera.project(bounds, bounds)` con los límites anteriores de la respuesta y aplica `projection.inverse.map(point)`. La llamada programática a `pan` recibe un desplazamiento lógico. `zoom_at` mantiene fija la posición del documento bajo el ancla indicada incluso en los límites configurados.

Prepara `ui.canvas_text` en cada fotograma antes de la clausura de dibujo diferido. Devuelve el tamaño natural y usa la misma caché de composición y el mismo atlas de texto que las etiquetas normales. Puedes dibujarlo en varias posiciones y con distintos tintes sin añadir nodos a la escena. En documentos largos, prepara solo las etiquetas visibles. Proporciona nombres semánticos y controles equivalentes para el contenido interactivo importante.

### Animación

`ui.animate(key, target, transition)` devuelve el escalar actual. Una clave nueva empieza en su valor objetivo. Cada cambio posterior, incluso una inversión, parte del valor en `FrameInput::time`. Las claves pertenecen al panel actual y al ámbito de `push_id`. Asigna una clave única a cada pista. Un fotograma que termina correctamente descarta las pistas omitidas.

```rust
use zest::prelude::*;

fn activity(ui: &mut Ui<'_>, busy: bool) {
    let t = ui.animate("status", if busy { 1. } else { 0. }, Transition::SPRING);
    let colors = ui.theme().colors;
    let tint = colors.muted.mix(colors.accent, t.clamp(0., 1.));
    ui.canvas("", Style { height: Length::Px(32.), ..Default::default() },
        false, move |p, info| {
            let origin = info.bounds.origin;
            let center = Point::new(origin.x + 16., origin.y + 16.);
            p.circle(center, 5. + 4. * t.clamp(0., 1.), tint.linear())
        });
}
```

`Transition::linear` y `smooth` reciben una duración. `cubic_bezier` recibe una duración y dos puntos de control. Un resorte conserva la velocidad al cambiar de objetivo. `Transition::spring(2.5, 0.72)` especifica la frecuencia en Hz y la razón de amortiguamiento. Los constructores con validación devuelven `None` para entradas no válidas. Los resortes pueden sobrepasar el objetivo. Usa el resultado al dibujar para reutilizar la disposición o pásalo a un método de tamaño si los controles vecinos deben moverse. El anfitrión debe respetar `Frame::repaint_after` hasta que se estabilice la transición. El [editor de curvas](../../demos/gallery/src/canvas.rs) muestra ambos modos de temporización.

## Editores, imágenes y trabajo en segundo plano

[Imágenes](#imágenes) · [Trabajo en segundo plano](#trabajo-en-segundo-plano)

`TextBuffer` conserva la selección, el historial de deshacer y la preedición del IME. `TextEdit` toma prestado el búfer durante la declaración. `.multiline(height)` activa el ajuste de línea y el desplazamiento interno. `.byte_limit(n)` limita el tamaño tras la sustitución. Si la inserción supera el límite, se rechaza entera. El motor de composición acepta hasta 64 KiB de UTF-8 por párrafo, incluido el texto inicial. Los cambios de selección reutilizan los mapas de bits existentes. Al redistribuir párrafos largos se conserva toda la geometría y solo se rasterizan las teselas visibles.

Los widgets incluyen Noto Sans y Noto Sans Arabic por defecto. Para elegir otras fuentes, pasa datos de fuentes de confianza a `Context::with_fonts(&[font_bytes, fallback_bytes])`. Si usas `zest-widgets` directamente, puedes desactivar las características predeterminadas para omitir las fuentes integradas. Las incluidas cubren los idiomas de la galería. Otros sistemas de escritura pueden requerir más familias de reserva.

### Imágenes

```rust
use zest::prelude::*;

let pixels = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])?
    .with_filter(ImageFilter::Linear);
let mut ctx = Context::new();
let frame = ctx.frame(Size::new(350.0, 180.0), |ui| {
    ui.row(|ui| {
        ui.add(Image::new(&pixels).width(100.0).alt("Two color swatch"));
        ui.add(Image::new(&pixels).size(70.0, 70.0).fit(ImageFit::Cover).radius(35.));
    });
})?;
assert_eq!(frame.stats.textures, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Crea `ImageData` una sola vez y consérvalo en la aplicación. Las copias comparten los mismos bytes y la identidad de carga. Un lienzo propio puede llamar a `ui.image_id(&pixels)` durante la declaración y pasar el resultado a `zest::paint::Image::new` en su función de dibujo. Los fotogramas en CPU conservan sus recursos independientemente de la GPU.

El filtro predeterminado `ImageFilter::Nearest` conserva los téxeles originales. Selecciona `ImageFilter::Linear` en el recurso para suavizar una imagen escalada. Antes de filtrar, el renderizador multiplica RGB por alfa en luz lineal para que los vecinos transparentes no tiñan el borde visible.

El recurso en CPU permanece en sRGB con alfa sin premultiplicar. Cambiar el filtro crea una nueva identidad de carga. Conserva el valor devuelto entre fotogramas. Consulta [images.rs](../../demos/gallery/src/images.rs).

Para una textura del mismo dispositivo, `FrameRenderer::register_filtered` acepta un `wgpu::FilterMode`. El anfitrión controla el formato y el contenido de los píxeles. Si los valores RGB lineales de la textura ya están multiplicados por alfa, usa `Image::from_texture(id, width, height).premultiplied()`. En un lienzo propio, configura `zest::paint::Image::premultiplied` en esa imagen. El tinte siempre usa color sin premultiplicar.

### Trabajo en segundo plano

Para el trabajo asíncrono, obtén `ui.repaint_signal()` y muévelo a la tarea en segundo plano. Llama a `signal.request()` tras enviar un mensaje de la aplicación. Para una carga que pueda ser sustituida por otra, obtén un productor de un solo uso con `AsyncResource::begin`. En el hilo de interfaz, `poll` publica el resultado más reciente sin esperar.

```no_run
use zest::prelude::*;

let mut file = AsyncResource::<String, std::io::Error>::new();
run("Background file", move |ui| {
    if ui.button("Read file").clicked() {
        let request = file.begin(ui.repaint_signal());
        std::thread::spawn(move || {
            if !request.is_cancelled() {
                request.finish(std::fs::read_to_string("notes.txt"));
            }
        });
    }
    match file.poll() {
        LoadState::Loading => { ui.caption("Reading…"); }
        LoadState::Ready(text) => { ui.label(format!("{} bytes", text.len())); }
        LoadState::Failed(error) => { ui.label(error.to_string()); }
        _ => {}
    }
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

La aplicación elige el ejecutor. Una nueva solicitud sustituye al productor anterior. La cancelación es cooperativa. Si se descarta un productor sin terminar, el consumidor se despierta con `LoadState::Cancelled`.

## Listas y pruebas sin ventana

[Controlar una aplicación sin ventana](#controlar-una-aplicación-sin-ventana)

`ListLayout::fixed` usa un espacio de almacenamiento constante. `ListLayout::variable` recibe las alturas de las filas y hace una búsqueda binaria sobre sumas acumuladas. Solo se llama al constructor de filas para el intervalo visible y el margen de filas adicionales. Guarda los datos y la selección fuera de las filas.

Usa `scroll_to` para montar un registro fuera de pantalla antes de enfocarlo o consultarlo. `reveal` desplaza la vista lo justo para mostrar la fila. `index_at` convierte una posición del contenido en una fila. Para conservar la posición tras insertar filas o cambiar alturas, guarda la primera clave visible y el desplazamiento en píxeles del último `ListRange`.

```rust
use zest::prelude::*;

let keys = [10, 20, 30];
let old = ListLayout::variable([24.0, 40.0, 36.0]).unwrap();
let range = old.range(26.0, 60.0);
let anchor = old.anchor(range.offset, |i| keys[i]).unwrap();
assert_eq!(anchor, ListAnchor { key: 20, offset: 2.0 });
let updated = [5, 10, 20, 30];
let mut list = ListLayout::variable([28.0, 24.0, 40.0, 36.0]).unwrap();
assert!(list.restore(&anchor, |key| updated.iter().position(|k| k == key)));
let mut ctx = Context::new();
ctx.frame(Size::new(300.0, 180.0), |ui| {
    let range = list.show(ui, "list", 60.0, |i| updated[i], |ui, i| {
        ui.label(updated[i].to_string());
    });
    assert_eq!(range.offset, 54.0);
})?;
# Ok::<(), UiError>(())
```

La misma vista funciona en una prueba sin crear una ventana.

```rust
use zest::{prelude::*, semantics::SemanticQuery};

let mut ctx = Context::new();
let mut list = ListLayout::fixed(100_000, 42.0).unwrap();
list.scroll_to(99_999);
let mut selected = None;
let mut view = |ui: &mut Ui<'_>| {
    list.show(ui, "rows", 210.0, |i| i, |ui, i| {
        if ui.selectable(selected == Some(i), format!("Row {i}")).clicked() {
            selected = Some(i);
        }
    });
};
let viewport = Size::new(340.0, 300.0);
ctx.frame(viewport, &mut view)?;
let last = ctx.semantics().find_target(SemanticQuery::new().named("Row 99999"))?;
assert!(ctx.activate(&last));
ctx.frame(viewport, view)?;
assert_eq!(selected, Some(99_999));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Usa `ctx.focus`, `ctx.set_value`, `ctx.scroll` y `ctx.type_text` con destinos semánticos vigentes. Las consultas aceptan filtros por rol, nombre, ID de prueba, valor, disponibilidad y ámbito. `ctx.semantic_view()` combina el estado con los límites y recortes actuales. Esta API de inspección funciona sin un adaptador nativo de accesibilidad.

### Controlar una aplicación sin ventana

El entorno de pruebas recibe el estado habitual de la aplicación y una función de vista. El reloj y el portapapeles son locales a la prueba. `click` y `tap` envían eventos reales de puntero o táctiles al centro de la parte visible de un control. Fallan si otro control recibiría el gesto. `activate`, `focus`, `type_text`, `select_text`, `replace_text`, `scroll` y `set_value` usan la instancia semántica encontrada. Los desplazamientos de selección se expresan en bytes UTF-8 y deben coincidir con límites de grafemas. Al escribir se sustituye el intervalo seleccionado.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

#[derive(Default)]
struct Form { name: TextBuffer, saved: String }

impl Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text_edit(&mut self.name, "Name");
        if ui.button("Save").clicked() {
            self.saved = self.name.text().into();
        }
    }
}
let mut app = Harness::new(
    Context::new(), FrameInput::new(360., 240.), Form::default(), Form::ui,
)?;
app.find(Query::new().named("Name"))?.replace_text("Tina")?;
app.find(Query::new().named("Name"))?.select_text(zest::text::Selection::new(0, 1))?;
app.find(Query::new().named("Name"))?.type_text("L")?;
app.find_visible(Query::new().named("Save"))?.tap()?;
assert_eq!(app.state.saved, "Lina");
# Ok::<(), zest::widgets::testing::TestError>(())
```

Tras una acción, el entorno procesa los redibujados inmediatos hasta un límite. `advance` controla el tiempo transcurrido, `resize` cambia el área de visualización y los DPI, y `step` procesa un lote grabado de eventos en un único fotograma. Usa `frame` para inspeccionar la última disposición y lista de dibujo. `find` exige una coincidencia única y `find_visible` aplica primero límites rectangulares conservadores. Los clics y toques también comprueban las esquinas redondeadas en el punto exacto de contacto. Consulta los [escenarios del diario](../../demos/adaptive/src/tests.rs).

## Integración en una aplicación wgpu

[Máscaras de glifos](#máscaras-de-glifos) · [Atlas de texto](#atlas-de-texto) · [Presión de memoria](#presión-de-memoria)

Usa los tipos reexportados por `zest::gpu::wgpu`. Crea un `FrameRenderer` por cada integración de dispositivo y un `Context` por vista. Para capturas independientes, crea el puente con `Renderer::headless(Default::default())?`.

```rust
use zest::{gpu::{FrameRenderer, Renderer, RenderError, wgpu}, prelude::*};

fn attach(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> Result<(Context, FrameRenderer), RenderError> {
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::TRANSPARENT;
    let gpu = Renderer::from_device(device, queue, format)?;
    Ok((ctx, FrameRenderer::new(gpu)))
}

fn overlay(
    renderer: &mut FrameRenderer,
    frame: &Frame,
    pass: &mut wgpu::RenderPass<'_>,
) -> Result<(), RenderError> {
    let bundle = renderer.bundle(frame)?;
    pass.execute_bundles([&bundle]);
    Ok(())
}
```

Usa una pasada con un único destino de color compatible y sin adjunto de profundidad ni de plantilla. `from_device` espera una muestra. Para MSAA 4× usa `Renderer::from_device_with_samples(device, queue, format, 4)` y resuelve las muestras en la pasada del anfitrión. Dibuja primero el contenido del anfitrión o carga un adjunto existente. Ejecutar un paquete restablece los enlaces de la pasada. Configúralos de nuevo antes de dibujar más contenido del anfitrión. Puedes reutilizar un paquete que no haya cambiado. Registra texturas dinámicas del mismo dispositivo con `renderer.register_texture` y `Image::from_texture`. Consulta la [prueba de composición en GPU](../../demos/gallery/src/gpu_checks.rs).

El dibujo directo de imágenes muestrea las texturas en cada reproducción. `bundle` resuelve las capas y el desenfoque del fondo al grabar y envía de inmediato esas pasadas adicionales. Para una cámara en directo, un fotograma de vídeo u otra textura del anfitrión dentro de una capa, usa `prepare_bundle` una vez y llama a `encode` en cada fotograma antes de iniciar la pasada del anfitrión. El anfitrión puede generar la entrada en el mismo codificador de comandos.

```rust
use zest::gpu::{PreparedBundle, wgpu};

fn draw(
    ui: &PreparedBundle,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
) {
    let bundle = ui.encode(encoder);
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.execute_bundles([bundle]);
}
```

Este ejemplo usa un destino de una sola muestra. Reutiliza el paquete preparado mientras no cambien la disposición, las órdenes de dibujo ni las identidades de las texturas. Termina de codificar la salida de un fotograma antes de actualizar los recursos intermedios de ese paquete.

El anfitrión proporciona coordenadas lógicas del puntero y un reloj creciente en `FrameInput`. Envía los valores `Event` a `ctx.handle_event`. Si devuelve true, reconstruye la interfaz antes del siguiente evento que dependa de la geometría. Configura el portapapeles, el cursor y el área de candidatos del IME a partir de `Frame`.

Usa `frame.repaint_after` para el temporizador siguiente y `ctx.set_repaint_callback` para despertar al anfitrión desde una tarea en segundo plano. El renderizador encola las escrituras de imágenes durante la preparación. El anfitrión envía sus comandos, presenta el fotograma y sondea el dispositivo. Al sustituir un dispositivo, vuelve a crear la integración y registra de nuevo las imágenes de la GPU.

### Máscaras de glifos

Los píxeles de texto se reutilizan en tres niveles. El rasterizador de CPU recuerda las máscaras de glifos entre etiquetas. Cada párrafo guarda sus teselas de mapa de bits visibles. La GPU empaqueta los mapas de bits de texto pequeños en un atlas. Al cambiar una etiqueta se pueden reutilizar máscaras individuales incluso si hay que volver a componer y dibujar el párrafo.

`Context::glyph_cache_stats()` informa de aciertos, fallos, bytes, entradas y presupuesto efectivo en CPU. Llama a `set_glyph_cache_budget(bytes)` en `Context` o `Rasterizer` para fijar el límite. La caché se vacía cuando el límite cambia. Por defecto, dos generaciones de hasta 2048 entradas cada una comparten 1 MiB. Las entradas demasiado grandes evitan la caché. Un presupuesto de cero la desactiva.

El recuento de bytes incluye las máscaras y las coordenadas de variación de las fuentes. Las fuentes, la sobrecarga de la tabla hash, la disposición, los búferes temporales de rasterización y los mapas de bits de cada fotograma tienen costes aparte. La [prueba de fotogramas](performance.md) compara ambos modos.

### Atlas de texto

`FrameRenderer::new` reserva un presupuesto de cuatro páginas RGBA de 512 × 512 que se asignan a demanda. `FrameRenderer::with_text_atlas_budget(gpu, bytes)` redondea hacia abajo a páginas enteras de 1 MiB. Pasa cero para desactivar el empaquetado. Las etiquetas de hasta 512 × 128 píxeles pueden compartir una página. Las teselas grandes, el contenido que no cabe y las imágenes normales usan texturas individuales. El límite solo cubre páginas activas del atlas. Llama a `text_atlas_stats()` para consultar las entradas, los bytes en uso, los bytes asignados y el presupuesto efectivo.

Los espacios solo se añaden al final. Al recalcular la disposición o expulsar entradas se puede sustituir una página fragmentada mientras un paquete grabado aún hace referencia a sus píxeles originales. El paquete mantiene vivos esos recursos hasta que el anfitrión lo libera. Las texturas registradas explícitamente siguen reflejando el contenido actual del anfitrión. Mantenlas válidas mientras algún paquete las use.

### Presión de memoria

Al recibir [avisos de memoria de winit](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html#method.memory_warning), el anfitrión de la ventana descarta el último fotograma y reduce las cachés de CPU y GPU. La entrada y los temporizadores siguen funcionando. El siguiente redibujado reconstruye los píxeles visibles.

En una aplicación que integra Zest, libera los objetos `Frame` y los paquetes de renderizado que ya no uses. Luego llama a `ctx.trim_memory()` y a `renderer.trim_memory()?` en `FrameRenderer`. El contexto conserva las fuentes, la composición, la disposición, el foco, la selección, la preedición y los desplazamientos.

El renderizador descarta las imágenes cargadas automáticamente, las páginas del atlas, el destino intermedio de MSAA y los búferes de dibujo reutilizables. Libera el almacenamiento de carga inactivo sin esperar a la GPU. El sondeo del anfitrión y las texturas de la aplicación se mantienen intactos. Una instantánea o paquete que conserves sigue siendo válido y puede mantener vivos sus propios recursos.

## Cuadrícula y estilos de controles

Puedes anidar paneles Flexbox y CSS Grid. Pasa segmentos estáticos con valores `Track::Px`, `Track::Percent` (una fracción), `Track::Fr` o `Track::Auto`. Las líneas de la cuadrícula empiezan en 1. El cero indica colocación automática. La extensión se mide en pistas.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(680., 400.), |ui| {
    let grid = Panel::grid(&[Track::Px(180.), Track::Fr(1.)],
                           &[Track::Auto, Track::Auto]).gap(12.);
    ui.panel(grid, |ui| {
        ui.panel(Panel::column().cell(1, 1).span(2, 1), |ui| {
            ui.heading("Document");
        });
        ui.label("Actions");
        let save = Button::new("Save").primary()
            .bg(Color::rgb(0x0067c0)).rounded(12.).padding(16.)
            .shadow(Shadow::medium()).transition(150);
        if ui.add(save).clicked() {
            ui.request_repaint();
        }
    });
})?;
# Ok::<(), UiError>(())
```

`transition` admite milisegundos y respeta los temas con el movimiento desactivado. Los [valores predeterminados de los componentes](themes.md) también se aplican a las funciones auxiliares de botones estándar.

## Paneles, imágenes y efectos

Usa `Panel::gradient(top, bottom)` para un relleno vertical. Un panel de cristal toma muestras del contenido anterior del mismo destino de renderizado y aplica un tinte translúcido. Dibuja primero el contenido que quedará detrás. El desenfoque añade trabajo a la GPU.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(560., 300.), |ui| {
    let colors = ui.theme().colors;
    ui.panel(Panel::column().height(200.).padding(32.)
        .gradient(colors.accent, colors.raised), |ui| {
        ui.panel(Panel::row().radius(10.).padding(12.)
            .glass(9., colors.surface.alpha(160)).rotate(-0.04).scale(0.95), |ui| {
            ui.label("Rotated content");
        });
    });
})?;
# Ok::<(), UiError>(())
```

Las transformaciones conservan el espacio original en la disposición. Los ángulos se expresan en radianes. La instantánea de la disposición tiene en cuenta las transformaciones anidadas al seleccionar y recortar. Para un solo widget, usa `ui.transformed(widget, affine)`.

Con la característica opcional `images`, usa `ImageData::decode(bytes)` para decodificar PNG, JPEG, WebP o SVG en UTF-8. `ImageData::load(path)` lee un archivo. Usa `ImageData::from_svg(bytes, scale)` para rasterizar a la resolución elegida. Las referencias a archivos externos están desactivadas. Cada lado puede medir hasta 16 384 píxeles y el total se limita a 33 554 432 píxeles. Guarda el resultado fuera de la clausura de la interfaz para reutilizar la textura entre fotogramas.

Consulta las [herramientas de desarrollo](devtools.md) para usar materiales WESL personalizados y analizar el rendimiento.

## Decoración de ventanas y servicios de escritorio

Deja `WindowOptions::decorations` activado para usar el marco del sistema. En Windows, `caption_colors` acepta los colores de fondo y de primer plano. Para una barra de título propia, define `options.decorations = false` y llama a `ui.title_bar("Document")` en un panel de ancho completo. Arrastra el título para mover la ventana, haz doble clic para maximizarla o restaurarla, o haz clic derecho en Windows para abrir el menú del sistema. En Windows y Linux, arrastra los bordes o las esquinas de una ventana sin decoración para cambiar su tamaño. Los botones de la barra tienen nombres accesibles.

La característica opcional `shell` proporciona `zest::desktop::shell`. Crea `shell::menu_channel(ctx.repaint_signal())` una vez antes de gestionar los menús. En el hilo del bucle de eventos, llama a `shell::tray(tooltip, &image, &items)` con pares de ID de cadena único y etiqueta. Conserva el identificador devuelto. En la vista, consume los eventos pendientes con `receiver.try_iter()` y distribúyelos según `event.id()`. `shell::menu` también ofrece un menú nativo independiente. La disponibilidad depende del entorno de escritorio. `shell::notify(title, body)` solicita una notificación. El sistema operativo controla los permisos y la entrega. Consulta el [ejemplo de Studio](../../demos/gallery/examples/studio.rs).
