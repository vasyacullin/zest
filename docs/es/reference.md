# Referencia de la API de Zest para Rust y de las características de Cargo

[Zest](README.md) · [Documentación](index.md) · [English](../reference.md) · [Русский](../ru/reference.md) · [简体中文](../zh-CN/reference.md) · **Español** · [日本語](../ja/reference.md) · [Português (Brasil)](../pt-BR/reference.md)

[Primeros pasos](#crear-una-aplicación) · [Características](#elegir-las-características) · [Comprobaciones](#más-ejemplos-y-comprobaciones) · [Demos](demos.md) · [Volver a Zest](README.md)

[Disposición](#disposición-persistente-con-flexbox) · [Semántica](#inspección-semántica) · [Renderizador](#renderizador-wgpu-y-sombreadores-wesl) · [Dibujo](#display-lists-and-clipping) · [Imágenes](#image-resources) · [Edición](#unicode-editing-model) · [Texto](#paragraph-shaping-and-rasterization) · [Escena](#scene-updates)

## Crear una aplicación

[Migrar desde la versión 0.2](#migrar-desde-la-versión-02) · [Migrar desde la versión 0.1](#migrar-desde-la-versión-01)

Usa la [biblioteca publicada](https://crates.io/crates/zest-ui) con Rust 1.95 o posterior.

```toml
[dependencies]
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Para trabajar con una copia local del repositorio, sustituye la dependencia por esta.

```toml
[dependencies]
zest = { path = "../zest", features = ["desktop"] }
```

```rust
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

Consulta la [guía de widgets](widgets.md) para ver claves estables, widgets propios, disposición, entrada, temas, imágenes, tareas en segundo plano, virtualización, pruebas sin ventana y dibujo en un `wgpu::RenderPass` existente. La [guía de editores](extras.md) cubre comandos, historial, tablas, árboles y paneles acoplables. La [guía de dibujo vectorial](paths.md) explica los trazados de Bézier, las transformaciones del lienzo, los degradados, el recorte y el multimuestreo.

Usa las [pruebas de fotogramas y comprobaciones de GPU](performance.md) para medir el coste del redibujado, la edición, la animación, el desplazamiento y el renderizado del texto. El [código de la galería](../../demos/gallery/src) usa la API pública en todo momento.

### Migrar desde la versión 0.2

Los métodos de widgets `menu_button` y `context_menu` siguen admitiendo menús de un solo nivel. Para añadir niveles, pasa [comandos anidados](widgets.md#menús-anidados). Incluye `SemanticRole::MenuBar` al hacer una coincidencia exhaustiva de roles. Un elemento de menú puede indicar `SemanticValue::Expanded` para una rama o `SemanticValue::Checked` para una marca de selección.

Los renderizadores propios deben gestionar tres nuevas [órdenes de la lista de dibujo](#display-lists-and-clipping) para degradados con varias paradas y capas aisladas. Esa sección también enumera los nuevos errores de dibujo y estadísticas de fotogramas. Si las texturas del anfitrión cambian dentro de una capa, [prepara las pasadas](paths.md#capas-aisladas) antes de abrir la de la aplicación.

### Migrar desde la versión 0.1

Actualiza la dependencia a `0.3.0` y conserva la importación `zest`. Si construyes `WindowOptions` con un literal de estructura, usa `..WindowOptions::new("My app")` para completar los nuevos campos `native_theme`, `decorations` y `caption_colors`. Llama a [`with_native_theme(true)`](themes.md#apariencia-de-la-plataforma) para seguir la apariencia del sistema. Las coincidencias exhaustivas de `gpu::Backend` requieren ahora una rama `WebGpu`.

## Elegir las características

[Elegir una API para menús](#elegir-una-api-para-menús)

| Características de la biblioteca principal | Qué incluyen |
| --- | --- |
| Por defecto | Escena ECS, eventos, consultas semánticas, geometría tipada, recursos y órdenes de dibujo |
| `text` | Búfer Unicode, selección, IME e historial limitado para deshacer y rehacer |
| `text-raster` | Texto con fuentes explícitas, composición, navegación y mapas de bits en CPU |
| `layout` | Disposición persistente con Flexbox y CSS Grid, recorte, desplazamiento y detección de impactos con transformaciones |
| `layout-text` | Medición de la disposición a partir del texto compuesto |
| `widgets` | Interfaz de modo inmediato, controles integrados, fuentes Noto, fotogramas en CPU con datos propios e [inspector F12](devtools.md) |
| `paths` | Rellenos y trazos reutilizables de Bézier para el dibujo |
| `theme-files` | Widgets, temas JSON con versión, supervisión de archivos y editor visual de temas |
| `images` | Decodificación de PNG, JPEG, WebP y SVG para widgets |
| `shaders` | Materiales WESL renderizados en una textura de widget |
| `gpu` | Renderizador nativo `wgpu`, shaders WESL, texturas y lectura de datos de GPU |
| `widgets,gpu` | `FrameRenderer` para renderizado fuera de pantalla e integración con la GPU |
| `desktop` | Widgets, puente de GPU, ventanas winit, teclado, puntero, entrada táctil, portapapeles e IME |
| `shell` | Funciones de escritorio, menús nativos, iconos de bandeja y notificaciones |
| `dialogs` | Componentes adicionales y selectores de archivos y directorios de escritorio |
| `android` | Widgets, puente de GPU e [integración con NativeActivity](android.md) en Android |
| `ios` | Widgets, puente de GPU e [integración experimental con UIKit](ios.md) en iOS |
| `accessibility` | Funciones de escritorio y un [puente de AccessKit](accessibility.md) para cada ventana |
| `extras` | Widgets, paleta de comandos, historial de deshacer, tablas editables, calendario, texto enriquecido, gráficas, avisos, árboles, paneles divididos y acoplamiento |
| `desktop,extras` | Entorno de escritorio con las extensiones de edición que usa Material Lab |
| `immediate` | Ventanas integradas en un bucle winit y una pasada wgpu propios (paquete publicado) |
| `web` | Adaptador del DOM del navegador y de listas con clave para WebAssembly (paquete publicado) |

Para compilar en Android, activa `android` e incluye así el anfitrión nativo y su puente Java. Los proyectos para escritorio y Android pueden activar `desktop,android` a la vez.

El paquete publicado también incluye los crates `zest-immediate` y `zest-web` del espacio de trabajo como `zest::immediate` y `zest::web`. Activa las características `immediate` y `web` respectivamente. Con `widgets`, el preludio exporta tanto el rasgo `Inspect` como la macro de derivación correspondiente.

`zest::prelude::Ui` es el constructor de widgets. `zest::Ui` es el constructor de escenas de bajo nivel con claves explícitas que usa `Scene::update`. La compilación predeterminada no tiene dependencias de ventanas, renderizado, texto ni disposición. Los nombres de la API de alto nivel aún pueden cambiar durante el desarrollo.

### Elegir una API para menús

Para los widgets, crea un árbol con `MenuItem::submenu` y usa [`ui.menu_bar` o `ui.vertical_menu`](widgets.md#menús-anidados). Puedes pasar el mismo árbol a un botón o asociarlo como menú contextual.

En ventanas integradas, usa funciones de retorno anidadas. En el espacio de trabajo local el crate se importa como `zest_immediate`. En el paquete unificado con la característica `immediate`, importa `zest::immediate::Ui`. La barra de menús se reparte en varias líneas para caber en la ventana. Los grupos verticales y los submenús se abren hacia un lado. Si una nueva columna tapara otra anterior, el submenú se abre en el mismo sitio. La fila para volver sigue visible al desplazar los comandos.

```rust
use zest_immediate::Ui;

// Llama a esta función en la ventana de la aplicación en cada fotograma.
fn menus(ui: &Ui, grid: &mut bool) -> bool {
    let mut export_png = false;
    ui.menu_bar(|| {
        ui.menu("File", || {
            ui.menu("Export", || {
                export_png = ui.menu_item("PNG");
            });
        });
    });
    ui.vertical_menu(|| {
        ui.menu("View", || {
            ui.menu_item_toggle_no_shortcut("Grid", grid, true);
        });
    });
    export_png
}
```

Pulsa F10 para enfocar el primer encabezado visible de la barra. Usa las flechas para navegar y Enter o espacio para seleccionar. Escape cierra el menú emergente más profundo.

Los bucles de eventos propios pueden llamar a `Io::add_key_event`, `Io::add_mouse_pos_event` y `Io::add_mouse_button_event` antes de `Context::frame`. Si el anfitrión ya usa `WinitPlatform`, debe reenviar cada evento una sola vez. Un editor propio puede llamar a `Io::request_text_input` en cada fotograma en que tenga el foco para que la navegación del menú no intercepte sus teclas. `Io::has_keyboard_input` también indica las repeticiones de tecla y el texto confirmado por el método de entrada.

## Más ejemplos y comprobaciones

```sh
cargo run -p zest-headless
cargo run -p zest-text-demo
cargo run -p zest-layout-demo
cargo run -p zest-layout-text-demo
cargo run -p zest-quad -- --layout
cargo run -p zest-quad -- --smoke
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

La [guía de publicación](publishing.md) explica cómo exportar y probar los dos paquetes de crates.io desde un commit de Git.

El resto de esta referencia describe las API independientes de [disposición](#disposición-persistente-con-flexbox), [semántica](#inspección-semántica), [renderizado](#renderizador-wgpu-y-sombreadores-wesl), [dibujo](#display-lists-and-clipping), [imágenes](#image-resources), [edición](#unicode-editing-model), [rasterización de texto](#paragraph-shaping-and-rasterization) y [escena](#scene-updates). Los ejemplos de `zest-quad` implementan sus propias conexiones de bajo nivel y ponen a prueba los distintos subsistemas.

## Disposición persistente con Flexbox

[Tamaños e instantáneas de la disposición](#tamaños-e-instantáneas-de-la-disposición) · [Comparar instantáneas de la disposición](#comparar-instantáneas-de-la-disposición) · [Detección de impactos y vistas semánticas](#detección-de-impactos-y-vistas-semánticas) · [Mostrar un destino semántico mediante desplazamiento](#mostrar-un-destino-semántico-mediante-desplazamiento) · [Recorte y desplazamiento](#recorte-y-desplazamiento) · [Planificar el desplazamiento o la visibilidad de un elemento](#planificar-el-desplazamiento-o-la-visibilidad-de-un-elemento) · [Medición de texto](#medición-de-texto) · [Teclado y puntero en la demo de disposición](#teclado-y-puntero-en-la-demo-de-disposición) · [Activación y enrutamiento de eventos](#activación-y-enrutamiento-de-eventos) · [Comandos diferidos e invalidación del dibujo](#comandos-diferidos-e-invalidación-del-dibujo) · [Estado de activación, foco y ámbitos modales](#estado-de-activación-foco-y-ámbitos-modales)

Flexbox es la opción predeterminada. Para definir pistas explícitas, asigna `Some(Grid { columns, rows })` a `Style::grid` y usa `Style::cell` para indicar la posición y la extensión. Ambos modos comparten el código de medición del texto, desplazamiento, transformaciones y detección de impactos. Consulta los [ejemplos de widgets](widgets.md#cuadrícula-y-estilos-de-controles).

Activa la característica `layout` de `zest` para usar `zest::layout` o añade `zest-layout` como dependencia directa. El módulo mantiene un árbol privado de [Taffy 0.15.1](https://docs.rs/taffy/0.15.1/taffy/) con el `WidgetId` de la escena como clave. Los ID de nodos de Taffy y ECS son internos. La biblioteca principal no incluye esta dependencia por defecto. La disposición se calcula sin fuentes, ventana ni GPU.

```rust
use zest::{Scene, geometry::Size, layout::{LayoutTree, Length, Style}};

let mut scene = Scene::default();
let mut save = None;
scene.update(|ui| save = Some(ui.button("save", "Save"))).unwrap();
let mut layout = LayoutTree::default();
layout.sync(&scene, |_| Style {
    width: Length::Px(100.0),
    height: Length::Px(24.0),
    ..Default::default()
}).unwrap();
let frame = layout.compute(Size::new(400.0, 200.0)).unwrap();
let bounds = frame.snapshot.bounds(&save.unwrap()).unwrap();
assert_eq!(bounds.size.width, 100.0);
```

### Tamaños e instantáneas de la disposición

`Style` permite el ajuste de filas y columnas, tamaños automáticos, en píxeles o porcentajes (0,5 equivale al 50 %), mínimos, espaciado interior, separaciones, crecimiento y contracción flexibles y alineación en los ejes principal y transversal. Los tamaños mínimos son cero por defecto.

Para el tamaño automático, las hojas usan el `intrinsic_size` del código que las invoca. Los contenedores no vacíos miden a sus hijos. Actualiza las medidas intrínsecas cuando cambien el texto, las fuentes u otro contenido. El adaptador de texto opcional descrito más adelante mide según la fuente y el ancho disponible. Las raíces de la escena se alojan en una columna vertical interna estirada al tamaño del área de visualización.

`sync` recorre la escena completa y evalúa la función de estilo antes de modificar ningún nodo de la disposición. Un estilo no válido o un pánico en la función deja intactos el árbol y la instantánea aceptados. Solo se actualizan los estilos y las listas de hijos que cambiaron. Se conservan los nodos reordenados por clave y se eliminan los omitidos. Las actualizaciones parciales de `Scene::update_children` se reflejan en la siguiente sincronización completa. Cambiar el foco, el estado bajo el puntero o las etiquetas no invalida la disposición salvo que cambien también el estilo o las medidas proporcionadas.

`compute` devuelve límites absolutos `Rect<Logical>` sin redondear, en orden de declaración y con cada padre antes de sus hijos. Taffy calcula en píxeles lógicos f32. El código de dibujo o de plataforma convierte los DPI. Se admiten áreas de visualización de tamaño cero. Las dimensiones no válidas se rechazan y nunca se publican coordenadas no finitas ni tamaños calculados negativos.

Las copias de las instantáneas permanecen inmutables incluso tras cambios o fallos. `snapshot()` devuelve None mientras haya entradas aceptadas pendientes de cálculo. Sin cambios de entrada se reutiliza la misma instantánea sin llamar a Taffy. En otras actualizaciones se reutilizan sus cachés cuando las restricciones lo permiten. `SyncStats` cuenta los nodos y las listas de hijos modificados. `ComputeStats` informa de la ejecución del motor y de las llamadas de medición intrínseca, sin contar el total de visitas a nodos.

### Comparar instantáneas de la disposición

`new.changes_since(&old)` compara instantáneas calculadas sin cambiar la escena, el motor ni las instantáneas. `LayoutChanges` enumera los ID de `added` y `changed` en el nuevo orden de declaración y los de `removed` en el antiguo. Para los nodos conservados, incluidos los invisibles, se comparan los límites proyectados y sin desplazamiento, los recortes efectivos, las métricas de desplazamiento, el padre y la política de recorte de hijos.

`order_changed` compara toda la secuencia de declaración, así que también se activa con las altas y bajas. `viewport_changed` puede ser verdadero incluso con una disposición vacía. `is_empty()` comprueba todas las listas e indicadores.

Si ambas instantáneas comparten los datos, la comparación devuelve de inmediato una diferencia vacía. En caso contrario recorre las dos mediante sus índices de identidad. Una geometría idéntica calculada por separado también da una diferencia vacía. Se excluyen los estilos de entrada, el texto, la apariencia y la generación de las entidades. Una clave recreada con la misma disposición puede parecer idéntica. Para cubrir ese caso, combina los cambios de disposición con la invalidación del dibujo de la escena. Los límites antiguos y nuevos se conservan en sus respectivas instantáneas.

Esta API no calcula rectángulos dañados, ejecuta la disposición, modifica indicadores de escena ni programa fotogramas. La vista previa marca para dibujar los nodos añadidos y modificados. Si cambia el área de visualización o la secuencia, o si se elimina un nodo, marca la raíz. Luego redibuja el fotograma completo. Un cambio de geometría invalida el dibujo incluso sin actualizar la declaración de la escena. Si la geometría no cambia, el dibujo permanece limpio. Las cachés de texto e imágenes se pueden reutilizar al cambiar el recorte o el desplazamiento.

El ejemplo sin ventana `zest-layout-demo` comprueba la identidad tras reordenar, el foco y el paso del puntero, los límites fraccionarios, la reutilización de instantáneas y cachés y la conversión explícita de los límites en cuadriláteros. Usa `Style::wrap` para el ajuste de líneas flexibles y `Style::absolute` para una posición lógica fuera del flujo. El constructor de alto nivel ofrece ambos en `Panel`.

### Detección de impactos y vistas semánticas

`LayoutSnapshot::hit_test(point, |id| accepts(id))` encuentra el último rectángulo aceptado según el orden de declaración de la instantánea. Dibuja en ese orden para mantener la misma superposición. La prueba se limita al área de visualización, usa coordenadas lógicas y rectángulos con límites semiabiertos, ignora rectángulos vacíos y rechaza puntos no finitos o externos. El predicado permite excluir contenedores y nodos desactivados o no interactivos.

Usa geometría recién calculada antes de procesar entradas de posición. Las instantáneas anteriores son inmutables y no detectan por sí solas las ediciones de la escena. La prueba incluye todas las máscaras de los antecesores y el radio de recorte del propio nodo. Para seleccionar objetos en un lienzo con una transformación propia, aplica también su inversa.

`layout.semantic_view(&semantic_snapshot)` crea una vista `SemanticView` inmutable en `zest::layout` al unir observaciones publicadas por `WidgetId`. Las copias conservan los mismos datos de disposición y semántica. `nodes()` sigue el orden de declaración semántica. `node(id)`, `find(query)` y `find_all(query)` proporcionan un `SemanticViewNode` con su nodo semántico y una referencia `&LayoutBox` opcional. Se distingue la ausencia de geometría de un rectángulo conocido fuera del área de visualización o del recorte de un antecesor. La geometría da acceso a los límites proyectados y sin desplazamiento, los recortes y las métricas de desplazamiento.

`visible_bounds()` y `is_visible()` exigen que el área lógica del rectángulo exterior sea positiva tras recortar por la vista y los antecesores. `find_visible(query)` aplica este filtro antes de exigir una coincidencia única. `find_visible_target` vincula la generación semántica observada de la coincidencia. Se excluyen las geometrías ausentes, vacías o totalmente recortadas. Los nodos desactivados o bloqueados por un diálogo modal se conservan salvo que la consulta semántica los excluya.

Usa `input_allowed(true)` para filtrar por disponibilidad de entrada. `hit_test(point, |node| accepts(node))` comparte el orden inverso al dibujo y los recortes semiabiertos de la disposición. Pasa nodos semánticos al predicado y omite los que solo tienen disposición. La visibilidad rectangular no evalúa la oclusión ni un tamaño mínimo en píxeles físicos. La aplicación se encarga de las superposiciones y transformaciones propias.

Antes de procesar la entrada, empareja instantáneas actuales y compatibles de la misma escena sincronizada. La unión no garantiza su procedencia ni que la disposición y los estilos estén actualizados. Las generaciones de los destinos provienen de la observación semántica. Reutilizar una disposición idéntica nunca traslada una vinculación antigua a un nodo recreado. Al actuar se siguen comprobando la escena actual, la ventana propietaria y la política de visibilidad.

Crear o consultar una vista no ejecuta cálculos de disposición, composición de texto ni cargas, ni modifica el estado. La característica de disposición predeterminada sigue siendo independiente de las fuentes y de la GPU. Las pruebas rápidas sin ventana y en GPU contrastan los aciertos semánticos y los destinos visibles con la entrada de la escena y los píxeles dibujados durante el recorte y el desplazamiento.

### Mostrar un destino semántico mediante desplazamiento

`SemanticView::reveal_target(&target)` vincula las recomendaciones de desplazamiento al borde más cercano con el destino observado y con cada instancia de contenedor cuyo desplazamiento debe cambiar. `SemanticRevealPlan` expone el destino, la disposición de origen, los límites visibles previstos y los ajustes `SemanticScrollAdjustment` de dentro hacia fuera con posiciones absolutas limitadas al intervalo válido. Si falta geometría, los límites son inaccesibles o están vacíos, faltan los contenedores semánticos o no coincide el vínculo del destino, devuelve None. También se pueden planificar movimientos para elementos desactivados o bloqueados por un diálogo modal.

Antes de aplicar las posiciones, llama a `plan.can_apply(&scene, &current_layout)` con geometría recién sincronizada. Exige la misma instantánea de origen y que tanto el destino como los contenedores afectados sigan existiendo y puedan recibir entrada. La comprobación falla para instancias recreadas o ajenas, instantáneas nuevas (incluso con geometría idéntica calculada por separado), destinos desactivados y contenedores fuera del ámbito modal activo.

Un plan vacío no requiere permiso de entrada en los contenedores exteriores sin cambios. La comprobación no garantiza que el código haya sincronizado los estilos o emparejado instantáneas compatibles.

El código que llama aplica todos los desplazamientos aceptados a los estilos, recalcula la disposición y comprueba la visibilidad actual y la disponibilidad del destino antes de enfocarlo o enviar una acción. Si un plan no vacío cambia la geometría, obtén otro antes de repetir la operación. La planificación y la validación por sí solas no desplazan nada ni cambian el foco.

La función semántica de la vista previa muestra así los destinos ocultos y luego usa la ruta común de activación con comprobaciones actuales de ventana y píxeles físicos. Los destinos ya visibles conservan su posición. Las pruebas unitarias y en GPU cubren las restricciones modales de los contenedores, los vínculos obsoletos, el desplazamiento al borde más cercano y el dibujo de la selección sin volver a componer ni cargar el texto.

### Recorte y desplazamiento

`Style::clip_children` (false por defecto) interseca los recortes de los descendientes con el borde exterior del nodo en coordenadas lógicas. Afecta a ambos ejes y se propaga a través de descendientes que no recortan. Un padre sin recorte permite el desbordamiento. Un padre vacío con recorte oculta a sus descendientes. Cada `LayoutBox::clip` tiene en cuenta el área de visualización y todos los antecesores que recortan. El dibujo del propio nodo no queda limitado a sus propios bordes.

El recorte por sí solo deja `bounds` intacto. `LayoutSnapshot::visible_bounds(id)` (también disponible en `LayoutBox`) devuelve la intersección rectangular visible o None para nodos vacíos, totalmente recortados o desconocidos.

Define `Style::clip_radius` para redondear el área de recorte. El radio máximo es la mitad del lado más corto del rectángulo original. `visible_bounds` da una estimación conservadora en las esquinas redondeadas. Usa `LayoutBox::contains` para comprobar un punto.

Dibuja cada nodo con el mismo recorte efectivo que se usa en la detección de impactos.

```rust
use zest::paint::Quad;

for node in snapshot.boxes() {
    painter.with_clips(node.clip, node.ancestor_clips(), |painter| {
        painter.quad(Quad { bounds: node.bounds, color: [0.1, 0.4, 0.8, 1.0] })
    })?;
}
```

Si solo cambian el recorte o el desplazamiento, se crea una instantánea inmutable sin volver a ejecutar Taffy ni a medir el texto (`ComputeStats::performed == false`). Con los mismos ajustes se reutiliza la misma instantánea. Los cambios de geometría y estilo siguen usando las cachés habituales. Las instantáneas antiguas mantienen los recortes y posiciones originales. Dibuja el fondo del contenedor con el radio elegido. Para superposiciones como las barras de desplazamiento usa `&node.rounded_clips` e incluye así la máscara del propio contenedor.

`Style::scroll_offset: Point<Logical>` pide un desplazamiento finito y no negativo para el contenido de un contenedor con recorte. Los descendientes se mueven en sentido opuesto al desplazamiento. El borde y el recorte del contenedor se mantienen fijos. Se admiten los dos ejes. Si `clip_children` es false, los desplazamientos no tienen efecto.

`LayoutSnapshot::scroll(id)` (también el campo `LayoutBox::scroll`) devuelve `ScrollMetrics { offset, max_offset }` con la posición aplicada dentro del intervalo válido y la posición máxima permitida. Los valores finitos demasiado grandes se manejan de forma segura. Las solicitudes no válidas rechazan toda la sincronización antes de cualquier modificación.

Los intervalos incluyen el desbordamiento positivo de los descendientes y el espaciado interior final. El desbordamiento atraviesa los descendientes sin recorte y se detiene en el borde de un hijo que recorta. Los contenedores anidados calculan intervalos independientes a partir de la disposición sin desplazar. Cambiar el tamaño o el contenido recalcula los intervalos y vuelve a limitar las posiciones solicitadas. Los contenedores vacíos no tienen intervalo. No se puede acceder al desbordamiento negativo anterior al origen.

La capa de widgets dirige la rueda y los gestos táctiles a través de estos intervalos. Para desplazar texto, envuélvelo en un contenedor. El propio mapa de bits de una hoja no forma parte del contenido desplazable.

`LayoutBox::layout_bounds` conserva la geometría absoluta sin desplazamiento. `bounds` contiene la posición proyectada tras aplicar el desplazamiento de todos los antecesores. El dibujo, el recorte, los límites visibles y la detección de impactos usan la misma proyección. Los tamaños y la medición del texto no cambian. La escena base es independiente de la geometría. Al desplazar o restaurar el foco, actualiza la disponibilidad de entrada y cancela los gestos según las instantáneas actuales.

### Planificar el desplazamiento o la visibilidad de un elemento

`LayoutSnapshot::reveal_plan(id)` calcula un `RevealPlan` de solo lectura con valores absolutos `ScrollAdjustment { widget, offset }` para los antecesores que deben cambiar, de dentro hacia fuera. Aplícalos a los estilos de esos nodos y repite la sincronización y el cálculo. `visible_bounds` predice la parte visible tras los cambios, incluida la restricción del área de visualización. Los destinos pequeños usan el borde más cercano donde caben. Los de mayor tamaño llenan el área desplazable y se quedan quietos si ya la cubren entera.

El recorte interior solo transmite hacia fuera la parte visible para evitar movimientos exteriores innecesarios. Un destino visible puede devolver una lista vacía. Los destinos desconocidos, vacíos o totalmente inaccesibles devuelven None. La planificación no modifica la escena ni la instantánea, ni ejecuta Taffy o mide texto. Usa instantáneas recientes y comprueba la disponibilidad en la escena. Los planes no incluyen generaciones de entidades ni autorizaciones de entrada o del ámbito modal.

`LayoutSnapshot::scroll_plan(target, delta, boundary)` distribuye una variación con signo del desplazamiento lógico entre un destino y los antecesores que recortan. Los componentes positivos aumentan el desplazamiento. Antes de llamar al método, invierte el signo del movimiento normalizado del contenido producido por la rueda. Cada área desplazable consume solo el movimiento disponible y transmite el resto hacia fuera por separado en cada eje.

`ScrollPlan::adjustments` contiene posiciones absolutas `ScrollAdjustment`, desde el contenedor interior. Aplícalas a los estilos y repite la sincronización y el cálculo. `remaining` guarda el movimiento que la cadena no usó. Los nodos sin recorte lo dejan pasar. Si se empieza en un contenedor, este se incluye. Las ramas hermanas se omiten.

El límite opcional es un antecesor o el propio destino en el que termina la propagación, incluido ese nodo. Un ejemplo es la raíz modal activa. Los límites desconocidos o sin relación con el destino y las variaciones no finitas hacen que se rechace el plan sin modificar nada. Una solicitud de cero o una cadena sin recorrido disponible produce una lista de ajustes vacía.

El plan usa una instantánea inmutable reciente, sin calcular la disposición, medir texto ni comprobar la disponibilidad de la escena o las generaciones de las entidades. Elige el inicio con la detección de impactos y los permisos actuales de la escena. La aplicación puede descartar el movimiento restante o transmitirlo a otro responsable. Descártalo si el límite debe contener la entrada, como en un diálogo modal.

`ScrollbarGeometry::new(track, Axis::{Row, Column}, viewport_extent, metrics, min_thumb)` proporciona una geometría lógica común de pista y tirador para el dibujo personalizado y la entrada. Row indica el eje horizontal y Column el vertical. Oculta las pistas vacías o no válidas y las barras sin desbordamiento. Limita las posiciones finitas excesivas y ajusta el tamaño mínimo del tirador a la pista. El tamaño proporcional y la conversión del arrastre evitan desbordamientos numéricos con medidas finitas grandes.

`hit_test` usa bordes semiabiertos. `grab_offset` registra dónde se pulsó el tirador para evitar saltos al arrastrar. `drag_offset` limita la posición del puntero capturado fuera de la pista. `page_offset` avanza o retrocede una vista completa según el lado del tirador. Si una pista es tan pequeña que no queda recorrido, conserva la posición sin dividir. La función no mantiene un widget de la escena ni el estado de captura. El código que la usa debe cancelar los arrastres cuando cambien la geometría o los intervalos.

### Medición de texto

Activa la característica `layout-text` de la biblioteca principal (o `zest-layout/text`) para vincular texto compuesto a las hojas de Flexbox. Crea `TextContent::new(raster.shape(text, families, ShapeOptions { font_size, scale })?)` y llama a `layout.sync_with_text(&scene, |id| (style, optional_text_content))`. Los contenedores no vacíos no pueden alojar texto medido. `Style::intrinsic_size` sigue siendo el valor de reserva para hojas sin texto. Una llamada normal a `sync` elimina el contenido de texto medido.

La medición recibe de Taffy las dimensiones conocidas del contenido y el ancho disponible tras descontar el espaciado interior. Usa saltos de línea reales para min-content y max-content y redistribuye el texto al indicar un ancho concreto, incluido cero. Las dimensiones conocidas se mantienen fijas. Al estrechar o ampliar la vista, se reutiliza la composición y se adaptan la altura del párrafo y la posición de los elementos siguientes sin rasterizar los glifos.

Clonar `TextContent` conserva su identidad y sus cachés de medición. Tras cambiar el texto, la fuente o su familia de reserva, el tamaño de letra o los DPI, compón el nuevo contenido. Su nueva identidad invalida el nodo y los tamaños que dependen de él. Cambiar el color no exige una nueva composición. Si falla la medición, no se publica ninguna instantánea y se borran las cachés de medidas provisionales antes de reintentar. `SyncStats::content_changed` cuenta las sustituciones por separado de los estilos.

`zest-layout-text-demo` incluye las fuentes con licencia de las demos y comprueba el ajuste de línea Unicode y de derecha a izquierda, el espaciado interior, el movimiento de elementos hermanos, la sustitución del contenido y la reutilización de cachés. El flujo de CI lo incluye. La característica `layout` por sí sola no depende de fuentes ni de composición. `widgets` añade dibujo automático de texto y mantiene cachés independientes para la composición y los mapas de bits visibles.

### Teclado y puntero en la demo de disposición

`cargo run -p zest-quad -- --layout` abre una vista previa de texto adaptable. Al cambiar de tamaño, las etiquetas se redistribuyen y el marcador siguiente se mueve según los límites de la disposición de la escena. El dibujo usa la misma composición de texto que la medición y conserva un párrafo y una imagen por etiqueta. Si el ancho se mantiene, los cambios de tinte y posición reutilizan las imágenes. Cambiar el ancho, el contenido o los DPI regenera las imágenes y retira las texturas antiguas.

Al recuperar la GPU se puede volver a cargar el párrafo conservado en CPU sin recomponerlo. La vista previa recorta al área visible, limita el ancho de columna para facilitar la lectura, omite el texto cuando el contenido tiene menos de un píxel físico de ancho y admite áreas vacías.

Al pasar el puntero se resalta una etiqueta o marcador. Pulsar el botón principal del ratón le da el foco. Soltarlo sobre el mismo nodo alterna la selección (subrayado o marcador verde). Alejarse suspende la pulsación sin transferir la captura. Al volver se reactiva. Pulsar en un espacio vacío quita el foco.

Tab y Mayús+Tab recorren en ciclo los nodos interactivos disponibles en orden de declaración, desplazando la columna para mostrar los destinos ocultos. Se omiten los nodos desactivados, bloqueados por el diálogo modal o inaccesibles por el recorte. Enter y espacio alternan la selección al soltarse. Las repeticiones y teclas sintéticas no activan nodos. Los modificadores no admitidos cancelan una pulsación pendiente.

**F2** activa o desactiva la etiqueta del cuerpo del texto. Las etiquetas desactivadas se atenúan, no se activan con el puntero o el teclado y se omiten con Tab. La selección se conserva. Al reactivarlas se comprueba de nuevo la posición del puntero inmóvil sin restaurar el foco ni la pulsación anteriores.

**F3** limita la entrada a la etiqueta del cuerpo y marca su borde superior en ámbar. Los demás nodos se atenúan y rechazan los clics. Tab y Mayús+Tab permanecen en ese ámbito. Esc o F3 lo cierra y restaura el foco anterior si el elemento sigue visible y disponible. Desactivar la etiqueta con F2 también cierra su ámbito. Estos atajos ignoran los eventos sintéticos y repetidos.

**F4** recorta la columna a la altura fija de su borde, 96,25 píxeles lógicos, o vuelve a permitir el desbordamiento. El texto y el marcador mantienen los mismos límites y texturas. El dibujo, los aciertos del puntero, Tab y la restauración del foco usan el mismo recorte efectivo de los antecesores. Los fragmentos visibles con menos de un píxel físico de ancho o de alto quedan excluidos. Cambiar el recorte cancela los gestos pendientes y vuelve a comprobar el puntero inmóvil antes de aceptar más entrada.

Al navegar con el teclado se aplica un plan de desplazamiento antes de comprobar la visibilidad del nuevo nodo con foco. Funciona en ambas direcciones y cuando un diálogo modal mantiene el ID enfocado pero necesita ajustar el desplazamiento. Volver a mostrar un destino visible o que ya cubre la vista no altera la instantánea. El ratón exige que los límites sean visibles en ese momento y midan al menos un píxel físico en cada eje.

Con el recorte de F4 activo, la rueda desplaza la columna bajo el puntero. Cada línea equivale a 36 píxeles lógicos. Los píxeles del panel táctil se dividen por la escala de DPI de la ventana. Mayús convierte los movimientos exclusivamente verticales en horizontales. Se ignoran los modificadores no admitidos y los valores no finitos. La posición se limita en los extremos. Si no hay movimiento en el borde, se reutiliza la instantánea.

La rueda usa `scroll_plan` desde el rectángulo superior que acepte entrada, incluido el espaciado interior del contenedor o la pista de la barra. Los ámbitos modales detienen la cadena en su raíz, por lo que una hoja modal sin desplazamiento no puede mover un contenedor exterior. Una columna desactivada o sin foco lo rechaza. Los valores cero o no finitos se ignoran sin cancelar un arrastre activo de la barra.

El desplazamiento vuelve a comprobar el puntero inmóvil y cancela los gestos. Si el nodo con foco queda totalmente oculto, pierde el foco. Al cambiar de tamaño se vuelve a ajustar la posición y al desactivar F4 se restablece. Los párrafos y las imágenes en GPU se pueden reutilizar.

La columna recortada dibuja una barra vertical en su margen interior derecho. Arrastra el tirador para mover el contenido o pulsa la pista para avanzar una página, sin repetición al mantener pulsado. El tirador y la pista tienen prioridad sobre los aciertos de la escena y no activan ni enfocan el nodo subyacente. La captura continúa fuera de la pista hasta soltar el botón. Fuera de la ventana depende de que la plataforma entregue los eventos capturados.

Cambiar de tamaño o DPI, reconciliar nodos, perder el foco, ocultar la ventana, desactivar la raíz, entrar en un ámbito modal, desplazar con la rueda o ejecutar comandos de teclado cancela el arrastre. Redibujar sin cambios lo mantiene activo. Esc cancela primero el arrastre de la barra antes de cerrar el ámbito o la ventana.

La superposición se oculta si no hay desbordamiento, si la columna está desactivada o es muy pequeña y mientras haya un ámbito modal abierto. Sirve para demostrar geometría y entrada. No implementa un widget de barra de la escena ni la accesibilidad. Modifica cuadriláteros sin cargar texto.

Se omiten los destinos que no puedan mostrar al menos un píxel físico por eje. La geometría se actualiza antes de procesar el puntero, el teclado o la rueda. Cambiar el tamaño vuelve a comprobar el puntero inmóvil. Los cambios de DPI descartan las coordenadas antiguas del puntero. El nodo con clave conserva el foco mientras siga visible. Perder el foco de la ventana borra el estado bajo el puntero, el foco y los modificadores, y reinicia los gestos pendientes.

Los cambios de geometría, DPI, oclusión o navegación con Tab cancelan el gesto pendiente sin activarlo. Reordenar por clave conserva foco y selección. Eliminar el nodo los borra. Estos cambios actualizan los indicadores de escena y el dibujo sin invalidar la disposición, los párrafos ni las imágenes del texto. Moverse repetidamente dentro del mismo destino no solicita redibujado.

**F6** permite que la columna intercepte la activación de sus hijos y marca su borde superior en naranja. Los clics, Enter y espacio siguen mostrando la pulsación y el foco, pero se impide la selección. Vuelve a pulsar F6 para restaurar la activación normal. El ámbito modal de F3 excluye de su ruta de eventos la columna exterior, así que dentro del ámbito la activación sigue funcionando.

**F7** permite a la columna mover el foco al pie tras una activación permitida de un hijo y marca su borde inferior en cian. La selección se aplica al nodo activado originalmente antes de cambiar el foco. Si se impide la activación o la ruta modal excluye la columna, el cambio de foco no se programa. Otra pulsación de F7 restablece el comportamiento normal.

La edición de texto y el IME se prueban en la demo predeterminada. Esc cierra la ventana de disposición cuando no hay un ámbito modal ni se arrastra una barra. Los límites de los mapas de bits siguen vigentes. La prueba rápida reproduce una entrada controlada para comprobar el estado y los píxeles resaltados. Ignora el puntero y Tab en vivo para obtener capturas reproducibles. El foco nativo del teclado y la ventana y la recepción de eventos de liberación fuera de la ventana aún deben probarse en cada plataforma.

### Activación y enrutamiento de eventos

`zest::input::ActivationState` proporciona el controlador de gestos independiente de la ventana que usa esta vista previa. Conserva uno por escena y puntero principal, pasa los destinos detectados que acepten entrada o los nodos con foco y procesa una sola vez el `InputResult::activated` devuelto. `WidgetState::pressed()` comparte el componente de indicadores existente y marca el dibujo para actualizarlo sin cambiar los arquetipos ECS. Las capturas registran la identidad de escena y la generación de entidad. Un nodo recreado con la misma clave no puede completar el gesto del anterior.

Llama a `reconcile` tras cambios de escena o foco, a `cancel` tras cambios de geometría o disponibilidad y a `reset` cuando la ventana deje de controlar la entrada. La cancelación conserva las marcas de entradas mantenidas hasta soltarlas. El reinicio las borra. Reinicia el controlador con su escena antes de descartarlo o cambiarlo. La captura es lógica. El backend de ventanas debe entregar los eventos de liberación fuera de los límites. El controlador no bloquea el cursor.

`zest::event` proporciona enrutamiento síncrono tipado sin depender de ventana, disposición ni GPU. `Scene::dispatch_event(target, &mut payload, handler)` entrega `EventContext` y los datos mutables del evento al manejador de cada nodo. La captura va del antecesor más externo al padre, el destino recibe el evento una vez y la fase de burbujeo va del padre al antecesor más externo. `dispatch_focused_event` elige el nodo con foco actual. Se omiten los ámbitos `push_id` que solo definen identidad.

La raíz modal activa es un límite incluido en la ruta. No se llama a los manejadores externos. Si el destino es desconocido, está desactivado o lo bloquea un ámbito modal, se devuelve `None` sin llamar a manejadores ni modificar los datos.

Devuelve `EventControl::Continue`, `StopPropagation`, `PreventDefault` o `Consume` (detener la propagación e impedir la acción predeterminada). Detener solo la propagación mantiene permitida la acción predeterminada, aunque la captura se detenga antes de llegar al destino. La anulación persiste para los manejadores posteriores y `EventContext::default_prevented` informa de ella. `DispatchResult` indica las visitas, la entrega al destino, la detención de la propagación y la anulación de la acción predeterminada. Ejecuta la acción predeterminada del widget o la aplicación solo si recibes `Some(result)` y se cumple `!result.default_prevented`. La vista previa de disposición usa esta ruta para la selección por puntero y teclado.

Los manejadores pueden modificar el estado de la aplicación y los datos tipados del evento mientras toman la escena prestada de forma inmutable. Registra los cambios de reconciliación o foco como acciones pendientes y aplícalos tras la entrega. Los envíos anidados tienen estados independientes de propagación y acción predeterminada. `EventContext::scene()` expone la escena de la ruta para consultas de solo lectura y vinculación de comandos.

Cada envío lee la jerarquía actual. Una clave recreada apunta al nodo nuevo. Valida por separado entradas en cola u obsoletas. `ActivationState` comprueba las generaciones de los gestos y la selección por posición exige geometría actual. El enrutamiento por sí solo no activa nodos, da foco, captura la entrada ni invalida el dibujo.

`EventHandlers<E, S>::new(&scene)` almacena funciones tipadas para los componentes, una por combinación de widget y fase. `set(&scene, id, phase, callback)` instala o sustituye ese vínculo. Las funciones reciben `EventContext`, `&mut E` y `&mut S` para el estado de la aplicación. Pueden ser propietarias de los datos capturados y no requieren las restricciones Send o Sync. Las capturas deben tener una vida `'static`. Pasa el estado transitorio de la aplicación mediante `S`.

`dispatch(&scene, target, &mut event, &mut state)` y `dispatch_focused` usan la misma ruta de escena y los mismos controles. Los nodos sin función dejan que el evento continúe. `visits` cuenta los nodos y las fases visitados en la ruta, por lo que puede diferir del número de llamadas. La vista previa registra así el interceptor del padre. La demo sin ventana registra una acción de botón que actualiza el estado de la aplicación e impide la acción predeterminada.

Un registro pertenece a la escena original. Los vínculos conservan la generación exacta de la entidad al reordenar por clave o cambiar las etiquetas. Los nodos eliminados y recreados nunca heredan las funciones anteriores. Llama explícitamente a `set` para vincular el nodo nuevo. Los nodos desactivados o bloqueados por un ámbito modal mantienen sus vínculos pero rechazan la entrega.

`prune(&scene)` descarta las funciones obsoletas tras la reconciliación y devuelve cuántas eliminó. La entrega las omite incluso antes de la limpieza. `len` incluye las entradas obsoletas hasta eliminarlas. `remove(id, phase)`, la sustitución y `clear` liberan los datos capturados en propiedad.

Una escena ajena no puede vincular ni enviar eventos y su limpieza no cambia el registro. Durante el envío se toma prestado el registro de forma mutable. Modifica los vínculos y aplica los cambios a la escena después. Los registros independientes pueden gestionar distintos tipos de eventos. No se permite el envío recursivo por el mismo registro.

### Comandos diferidos e invalidación del dibujo

`zest::commands::SceneCommands::new(&scene)` acumula cambios en la escena para después de la entrega del evento. Añade `focus`, `set_enabled`, `push_modal` o `invalidate_paint` a la cola con la escena y el ID del destino. Un destino desconocido o de otra escena devuelve false sin añadir nada. Al encolar se vincula la generación exacta de la entidad. Reordenar por clave o cambiar la etiqueta conserva los vínculos. Los nodos eliminados o recreados se omiten.

`clear_focus()` y `pop_modal()` afectan a toda la escena y actúan sobre el foco y la pila actuales sin guardar un destino. Estos métodos solo encolan. Usa `apply(&mut scene)` para ejecutar en orden de inserción. Un comando puede afectar a los siguientes, por ejemplo al activar antes de enfocar o al apilar y después desapilar. Las reglas de foco, disponibilidad y modalidad vigentes se aplican al ejecutar cada comando.

`apply` devuelve `Some(CommandStats { applied, skipped, changed })` y vacía la cola de la escena propietaria. Las operaciones aceptadas sin efecto cuentan como aplicadas. Los comandos obsoletos o rechazados cuentan como omitidos. `changed` incluye los cambios locales de disponibilidad incluso bajo antecesores desactivados. Aplicar a otra escena devuelve None y conserva la cola completa. `len`, `is_empty` y `clear` permiten consultar o descartar acciones pendientes.

La cola mantiene el orden sin ofrecer transacciones. No reconstruye declaraciones ni calcula la disposición, detecta impactos o renderiza. Tras aplicar los comandos, sincroniza los controladores de entrada y actualiza la geometría y la disponibilidad antes del siguiente evento que dependa de ellas. La demo aplica el cambio de foco solicitado por el manejador de burbujeo F7 después de la entrega y la selección predeterminada original. Luego actualiza la entrada. Encolar es independiente de la anulación de la acción predeterminada. Cada manejador debe decidir si en ese caso se ejecutan sus acciones.

`Scene::needs_paint()` informa de cambios pendientes en la apariencia o estructura de la escena. `paint_invalidation()` devuelve una instantánea `PaintInvalidation` sin consumir el trabajo. `widgets` enumera en preorden de declaración los nodos pendientes de redibujado, incluidos los desactivados o bloqueados por un ámbito modal. `structure_changed` registra altas, bajas y reordenaciones. Se omiten los ámbitos de identidad.

Al quitar la última raíz, `structure_changed` sigue indicando trabajo pendiente aunque `widgets` esté vacío, de modo que pueda limpiarse el fotograma anterior. La señal es general. Aún no se calculan rectángulos dañados ni se extrae automáticamente la lista de dibujo.

`take_paint_invalidation()` devuelve el trabajo y borra solo los indicadores de dibujo y la señal de cambio estructural. Se mantienen el foco, el estado bajo el puntero, la pulsación y el control de la entrada. Los cambios posteriores se acumulan aparte. Recoger el trabajo en CPU no confirma su ejecución en GPU. Si lo retiras antes de renderizar, consérvalo en caso de fallo o suspensión para volver a intentarlo.

También puedes consultarlo primero y retirarlo tras completar correctamente un fotograma sin ediciones intermedias en la escena. La demo de disposición usa esta opción. Los fotogramas omitidos, suspendidos, pendientes de cambio de tamaño o de mera limpieza durante la prueba rápida mantienen el trabajo pendiente.

Si cambia un estado visual que pertenece a la aplicación, llama a `invalidate_paint(id)` tras entregar el evento. Las marcas repetidas se agrupan. Los ID desconocidos devuelven false. Puedes marcar los nodos conocidos aunque no acepten entrada. La vista previa marca la selección anterior y la nueva, además del indicador de intercepción del padre. Invalidar o consumir el trabajo de dibujo no afecta a la disposición, los párrafos, las imágenes en GPU ni los arquetipos ECS.

Las consultas iniciales examinan los nodos. Recopilar o retirar el trabajo recorre la jerarquía. Volver a exponer la ventana, cambiar externamente estilos o disposición, redimensionar o recuperar el dispositivo puede requerir redibujado incluso sin marcas de la escena. El código que llama sigue programando los redibujados y eligiendo sus límites.

### Estado de activación, foco y ámbitos modales

`Scene::set_enabled(id, enabled)` cambia un ajuste local persistente. Su valor efectivo, `WidgetState::enabled()`, tiene en cuenta a los antecesores desactivados. Un hijo activado no puede anular la desactivación de un contenedor. `Scene::locally_enabled` lee el ajuste local. Los hijos nuevos heredan la disponibilidad efectiva incluso en actualizaciones parciales. Reordenar o cambiar etiquetas conserva los ajustes locales. Eliminar el nodo los restablece.

La propagación recorre solo el subárbol afectado, marca para redibujar las apariencias que cambiaron y borra de inmediato los indicadores de puntero encima, foco, pulsación y captura. Reactivar el nodo antes de la siguiente entrada no reanuda el gesto anterior. Estos indicadores comparten el componente ECS existente y no afectan a la disposición ni a los arquetipos. `focus` y `set_hovered(true)` rechazan destinos desactivados. Actualiza los destinos de la detección de impactos después de los cambios de disponibilidad.

`Scene::focus_next(FocusDirection::{Forward, Backward}, predicate)` recorre de forma circular los controles activados que pueden recibir foco en preorden de declaración. Omite subárboles estáticos o desactivados. El predicado aporta condiciones de la aplicación, como estar en el área de visualización actual. Si el foco anterior queda excluido, se empieza por el primer o último candidato. Si no hay candidatos se quita el foco. Devuelve si el foco ha cambiado. La vista previa usa este mismo recorrido.

`Scene::push_modal(root)` y `pop_modal()` gestionan una pila de ámbitos modales de entrada. Solo el `modal_root()` más interno y sus descendientes pueden recibir entrada. `input_allowed(id)` comprueba además la disponibilidad efectiva. Úsalo para la detección de impactos. El foco explícito, el paso del puntero, la activación y el recorrido con Tab respetan el mismo límite. La raíz puede ser un contenedor o un botón individual. Las raíces anidadas deben pertenecer al ámbito actual. Una inserción no válida o extraer de una pila vacía devuelve false sin cambios.

Al abrir un ámbito se conserva el foco válido dentro de él o se selecciona su primer botón activado. Un ámbito vacío retiene la entrada sin dar foco a ningún widget. Al cerrarlo solo se restaura el foco guardado si la misma generación exacta de la entidad ECS sigue disponible en el ámbito exterior. En caso contrario el foco queda vacío.

Quitar o desactivar la raíz cierra su ámbito y todos los anidados. Se recupera el foco anterior al ámbito más externo de los cerrados. Reactivar o recrear las raíces no vuelve a abrirlos. La reordenación conserva los ámbitos vigentes.

Cada cambio de ámbito correcto cancela todos los gestos en curso, incluso dentro del nuevo ámbito, borra el estado de puntero sobre nodos bloqueados y marca la escena para redibujar. Las cachés de texto y disposición, los ajustes de disponibilidad y los arquetipos ECS permanecen intactos. Tras cambiar de ámbito, llama a `ActivationState::reconcile` antes de consultar una captura almacenada.

Esta API gestiona los límites de entrada. La aplicación dibuja las superposiciones y portales, filtra la visibilidad y gestiona los clics exteriores y el ciclo de vida de la ventana. La vista previa conserva el foco al pulsar fuera y los ámbitos al perder el foco de la ventana. Usa la geometría actual para quitar el foco restaurado si el nodo está recortado. En la capa de widgets, `Ui::modal` ofrece un diálogo centrado con desplazamiento y restauración del foco.

## Inspección semántica

[Cambios semánticos y vida útil del destino](#cambios-semánticos-y-vida-útil-del-destino)

`Scene::semantic_snapshot()` copia la jerarquía, los nombres, los roles y el estado de interacción en una instantánea `zest::semantics::SemanticSnapshot` inmutable. Las copias comparten los datos de la instantánea. Las observaciones anteriores siguen disponibles tras la reconciliación sin tomar prestada la escena. `nodes()` sigue el preorden de declaración, `roots()` conserva el orden de las raíces y `node(id)` busca por el mismo `WidgetId` estable que usan la disposición y los eventos. Se omiten los ámbitos que solo definen identidad.

`SemanticNode` expone el padre y los hijos, el nombre semántico, la descripción y el ID de prueba opcionales, el rol y un valor tipado opcional. Los controles integrados exponen valores de marcado, selección, expansión, intervalo numérico y texto confirmado. Por defecto, los nombres se toman de las etiquetas de la escena. Los contenedores empiezan sin nombre.

El estado indica disponibilidad efectiva, foco, puntero encima, pulsación y permiso de entrada. Este último incluye el límite modal actual. Los datos internos de dibujo y captura se excluyen. Leer instantáneas nunca consume el trabajo de dibujo.

`snapshot.find(SemanticQuery::new().role(SemanticRole::Button).named("Save"))` requiere exactamente una coincidencia. Si no hay ninguna devuelve `FindError::NotFound`. Si hay varias devuelve `FindError::Ambiguous` con todos los ID coincidentes en orden de declaración. `find_all(query)` devuelve todas las coincidencias. Los filtros `role`, `named`, `test_id`, `id`, `value`, `within`, `enabled` y `input_allowed` se combinan con un Y lógico. Los nombres deben coincidir exactamente, incluidas las mayúsculas y los caracteres Unicode. `within(id)` incluye el nodo y sus descendientes. Un ámbito desconocido no produce coincidencias. Los nodos desactivados o bloqueados por un ámbito modal siguen visibles en la consulta salvo que se excluyan mediante filtros.

`Ui::set_semantics(&id, SemanticProperties::default().named("Save document") .described("Writes the open document").test_id("save"))` asigna metadatos a un nodo ya declarado. Devuelve false para ID desconocidos o aún sin declarar. Los nombres semánticos permiten describir botones de icono independientemente de la etiqueta dibujada. `None` usa la etiqueta como alternativa. Un nombre explícitamente vacío se mantiene vacío. La descripción y el ID de prueba son opcionales. Las cadenas vacías explícitas se distinguen de los valores ausentes.

Los ID de prueba no cambian `WidgetId` ni la identidad para eventos o foco. Pueden repetirse entre componentes reutilizables. Combina `test_id` con `within` u otros filtros para evitar errores de ambigüedad.

```rust
use zest::{
    Scene,
    semantics::{SemanticProperties, SemanticQuery},
};

let mut scene = Scene::default();
scene.update(|ui| {
    for panel in ["draft", "published"] {
        let id = ui.container(panel, |ui| {
            let save = ui.button("save", "Save");
            ui.set_semantics(&save, SemanticProperties::default().test_id("save"));
        });
        ui.set_semantics(&id, SemanticProperties::default().test_id(panel));
    }
}).unwrap();

let tree = scene.semantic_snapshot();
let saves = SemanticQuery::new().test_id("save");
assert_eq!(tree.find_all(saves).len(), 2);

let draft = tree.find(SemanticQuery::new().test_id("draft")).unwrap();
let button = tree.find(saves.within(&draft.id)).unwrap();
assert_eq!(button.parent.as_ref(), Some(&draft.id));
```

Los metadatos duran lo que dura la declaración. Volver a declarar un nodo sin ellos o asignar explícitamente las propiedades predeterminadas restaura los valores por defecto. Las actualizaciones parciales conservan los metadatos de la raíz que se mantiene y de las ramas intactas. Cada asignación sustituye todas las propiedades. Si falla una declaración, los metadatos aceptados se conservan.

Los cambios exclusivos de metadatos se cuentan en `UpdateStats::updated` y dejan intactos los indicadores de dibujo, la disposición, las cachés de párrafos e imágenes y los arquetipos ECS. Las instantáneas actuales muestran las propiedades nuevas y las anteriores conservan sus observaciones.

La vista previa usa los ID de prueba `layout.root`, `layout.title`, `layout.body` y `layout.footer` y define un nombre semántico y una descripción propios para el pie. La prueba rápida en GPU comprueba que cambiar estas propiedades conserva exactamente la misma instantánea de dibujo y los mismos píxeles.

### Cambios semánticos y vida útil del destino

`current.changes_since(&previous)` produce `SemanticChanges`. `added`, `changed` y `replaced` siguen el preorden de declaración actual. `removed` sigue el anterior. Los cambios de nodo incluyen diferencias de rol, metadatos, padre, hijos y estado observado. Una ruta que coincide pero cuya generación de entidad o escena ha cambiado solo aparece en `replaced`, incluso si los datos del nodo son idénticos. Las demás listas son disjuntas. Las marcas internas de instancia permiten distinguir estos casos sin exponer identificadores de ECS en los nodos, los diagnósticos de consultas ni la salida Debug de la instantánea.

`order_changed` compara la secuencia completa de nodos, incluidas las altas y bajas. `roots_changed` compara los ID y el orden de las raíces. `modal_changed` compara la ruta y la instancia de la raíz modal más interna, incluidos los ámbitos vacíos. `is_empty()` comprueba todas las listas e indicadores. Las instantáneas compartidas dan una diferencia vacía de inmediato. `same_snapshot` comprueba si comparten almacenamiento. Observaciones independientes de los mismos datos e instancias también dan una diferencia vacía. En los demás casos se recorren las dos listas con los índices existentes.

Solo se comparan los extremos. Se omiten los cambios transitorios de foco o pulsación entre observaciones y la profundidad no publicada de la pila modal. La geometría y el control del dibujo se gestionan aparte. Un widget recreado puede exigir una sustitución semántica aunque reutilice la misma disposición y dibujo. Los consumidores leen los datos anteriores y nuevos de sus respectivas instantáneas y eligen el orden de actualización. La comparación no publica actualizaciones de plataforma ni consume la invalidación de la escena.

`snapshot.target(id)` y `find_target(query)` crean un `SemanticTarget` opaco vinculado a la escena y la generación de la entidad observadas, incluso si se obtiene de una instantánea anterior. Un ID desconocido devuelve None. Los errores de coincidencia única son los mismos que en `find`. `Scene::semantic_target(id)` vincula un ID actual conocido sin una instantánea completa. Los destinos admiten Clone, Eq y Hash y solo exponen su ruta mediante `id()`.

`is_live(&scene)` comprueba que la instancia existe. `input_allowed(&scene)` verifica también la disponibilidad actual y las restricciones modales. Reordenar, cambiar el nombre o el estado mantiene el vínculo. Eliminar y recrear el nodo o usar otra escena invalida la vinculación incluso con datos publicados idénticos. Los filtros describen la observación inicial y no se vuelven a evaluar al ejecutar las acciones.

`target.focus(&mut scene)` respeta las reglas de foco actuales de Scene y deja el foco intacto si se rechaza la operación. `target.dispatch_event(&scene, &mut event, handler)` usa la ruta actual de captura, destino y burbujeo y sus controles. Los vínculos obsoletos o no disponibles dejan intactos los datos y no invocan manejadores. `EventHandlers::dispatch_target` aplica la misma comprobación de instancia a los manejadores registrados. El código que llama sigue ejecutando las acciones predeterminadas.

`SceneCommands::focus_target(&scene, &target)` verifica la instancia observada al encolar y vuelve a comprobar su generación y disponibilidad al aplicar. Se pueden encolar nodos desactivados antes de que surta efecto el comando que los activa. Los vínculos comprueban la pertenencia a la escena y la disponibilidad. La geometría actual, la visibilidad, la ventana propietaria y la cancelación de gestos dependen de la aplicación.

La vista previa envía la activación lógica como `ActivationSource::Semantic` con las comprobaciones habituales de visibilidad del botón y foco de la ventana. Cancela el gesto pendiente, mantiene los indicadores de teclas y botones pulsados, enfoca el destino y ejecuta los manejadores compartidos, la selección predeterminada y los efectos diferidos. Un vínculo no válido deja intactos los gestos en curso. Soltar el botón o la tecla después no puede completar un gesto cancelado.

La interceptación con F6, los límites modales y el foco diferido de F7 también se aplican aquí. Así se comprueban los contratos de la biblioteca en pruebas rápidas controladas sin simular pares de eventos de pulsación y liberación.

Cada instantánea copia la escena y las consultas recorren sus nodos. El [puente opcional de AccessKit para escritorio](accessibility.md) publica el ámbito activo y los [intervalos de texto editables](accessibility.md#intervalos-de-texto) y recibe acciones nativas. Los ID de los resultados identifican rutas. Vuelve a comprobar la disponibilidad actual al usarlos para entradas o acciones en cola.

Antes de dirigir entradas o vincular comandos de la escena, consulta datos recientes y crúzalos con la disposición y visibilidad actuales. Las pruebas rápidas sin ventana y en GPU comprueban las consultas semánticas, las observaciones inmutables, el estado de los gestos y la disponibilidad según los límites modales y los nodos desactivados junto con la ruta de entrada habitual.

## Renderizador wgpu y sombreadores WESL

[Crear o integrar un renderizador](#crear-o-integrar-un-renderizador) · [Ejemplo de ventana de bajo nivel](#ejemplo-de-ventana-de-bajo-nivel) · [Elegir un backend gráfico](#elegir-un-backend-gráfico) · [Estadísticas de fotograma](#estadísticas-de-fotograma) · [Pixel checks and capture](#pixel-checks-and-capture)

La característica `gpu` expone `zest::gpu` y vuelve a exportar la versión correspondiente de [wgpu 30.0.1](https://docs.rs/wgpu/30.0.1/wgpu/). Zest usa siempre la API pública de `wgpu`. `wgpu-hal` aparece como dependencia transitiva en las compilaciones nativas. Todos los crates de biblioteca prohíben Rust inseguro. El [punto de entrada de la demo](../../demos/android/src/lib.rs) para Android exporta `android_main` y toma prestado una vez el puntero JNI a la actividad para obtener una referencia global propia.

Escribe los sombreadores en [src/shaders](../../crates/zest-gpu/src/shaders). `quad.wesl` importa las funciones de formas, recorte, degradados y sombras de `coverage.wesl`, `clip.wesl`, `gradient.wesl` y `shadow.wesl`. [build.rs](../../crates/zest-gpu/build.rs) ejecuta el [enlazador WESL](https://docs.rs/wesl/0.4.0/wesl/struct.Wesl.html#method.build_artifact) en el equipo de compilación y rastrea los archivos importados. Cargo guarda el WGSL enlazado en `OUT_DIR`. `wgpu` recibe ese resultado mediante `ShaderSource::Wgsl`. Las pruebas de Naga analizan y validan el resultado y comprueban las entradas de vértices y fragmentos. La aplicación incluye el código fuente compilado y prescinde de WESL en tiempo de ejecución.

### Crear o integrar un renderizador

`Renderer::new` vincula una ventana. `Renderer::headless` selecciona un dispositivo para trabajar fuera de pantalla. `Renderer::from_device` acepta un dispositivo y una cola existentes y el formato de destino, y conserva las funciones de retorno de la aplicación anfitriona. `bundle_list` y `FrameRenderer::bundle` graban valores nativos `wgpu::RenderBundle` reutilizables.

Usa un área de visualización que comience en la esquina superior izquierda del adjunto y tenga el tamaño físico de la grabación. Las máscaras y los degradados con varias paradas usan la posición del fragmento en píxeles. Para colocar una capa en un destino mayor, grábala con el tamaño del destino y desplaza el contexto de dibujo o compón una textura independiente. La [prueba de integración](../../demos/gallery/src/gpu_checks.rs) dibuja sobre el fondo de la aplicación, muestrea una textura cambiante de esta y reproduce un paquete de comandos guardado.

Para imágenes directas, el paquete guardado lee la textura al reproducirse. Para el contenido previo a un desenfoque y las [capas aisladas](paths.md#capas-aisladas), `bundle_list` y `FrameRenderer::bundle` envían el trabajo fuera de pantalla al grabar. `Renderer::prepare_bundle_list` y `FrameRenderer::prepare_bundle` devuelven un `PreparedBundle` para que la aplicación controle el envío. Llama a `encode` después de generar las entradas actuales en el codificador de la aplicación y antes de abrir el paso de salida. Ejecuta el paquete devuelto en ese paso. El [ejemplo de integración](widgets.md#integración-en-una-aplicación-wgpu) usa un adjunto de una sola muestra.

`Renderer::from_device_with_samples` recibe el número de muestras del paso de la aplicación (1 o 4). Para ventanas independientes y capturas configura `RendererOptions::sample_count`. Cuatro muestras activan MSAA con un destino de resolución interno. Una muestra, el valor predeterminado, evita el adjunto de color adicional.

### Ejemplo de ventana de bajo nivel

`zest-quad` usa su propio bucle de eventos de winit para probar subsistemas individuales. La demo dibuja cuadriláteros superpuestos, una textura de tablero y texto con recortes rectangulares. El cuadrilátero izquierdo cambia de color al pasar el puntero. Los cambios de tamaño y DPI actualizan la superficie y la geometría. Normalmente se usa un bucle `Wait` dirigido por eventos. Solo se activa un temporizador si el arrastre de texto puede desplazar el contenido más allá del borde del área visible. En los demás estados de reposo no se solicitan fotogramas.

Haz clic en el campo para editarlo o fuera de él para quitarle el foco. Usa Ctrl en Windows y Linux. En macOS usa Cmd para los atajos marcados Ctrl/Cmd y Option para Ctrl/Option.

| Teclas | Acción en el campo de texto |
| --- | --- |
| `← / →` | Avanzar en orden visual en texto LTR y RTL. |
| `↑ / ↓` | Mantener la posición horizontal deseada al pasar por líneas cortas o partidas. |
| `Shift + ← / → / ↑ / ↓` | Ampliar la selección. |
| `Home / End` | Ir al inicio o final lógico de la línea mostrada. En macOS también funciona Cmd+←/→. |
| `Ctrl/Cmd + Home / End` | Ir al inicio o final del documento. En macOS también funciona Cmd+↑/↓. |
| `Ctrl/Option + ← / →` | Moverse por límites visuales de palabras. Shift amplía la selección. Sin Shift, la selección primero se contrae al borde visual indicado. |
| `PageUp / PageDown` | Avanzar aproximadamente una altura del área visible por las líneas mostradas, conservando la columna y desplazando la vista con el cursor. Shift amplía la selección. Desde la primera o última línea, otro paso hacia fuera llega al límite del documento. Las combinaciones con Ctrl, Alt o Cmd se consumen sin acción. |
| `Enter` | Insertar un salto de línea. |
| `Backspace / Delete` | Eliminar un grafema. |
| `Ctrl/Option + Backspace / Delete` | Eliminar la selección o la palabra anterior o siguiente en orden lógico en una sola operación que se puede deshacer. |
| `Ctrl/Cmd + A` | Seleccionar todo. |
| `Ctrl/Cmd + Z` | Deshacer. |
| `Ctrl/Cmd + Shift + Z / Ctrl/Cmd + Y` | Rehacer. |

Un clic sitúa el cursor mediante la detección de posición de la disposición. Mayús (Shift) y un clic amplían la selección hasta ese punto. Un doble clic selecciona una palabra Unicode o un segmento de puntuación o espacios. Un triple clic selecciona una línea mostrada, incluido su salto de línea si existe. Arrastrar después de un doble o triple clic amplía la selección por palabras o líneas completas y conserva la unidad inicial entera al cruzarla.

La demo agrupa las pulsaciones izquierdas si entre dos consecutivas pasan como máximo 500 ms y se mantienen a 4 píxeles lógicos o menos de la primera posición. La cuarta empieza una serie nueva. Los umbrales son fijos e independientes de las preferencias del sistema. Alejarse más, escribir, iniciar una composición, desplazarse, cambiar el foco o el ciclo de vida, reconstruir la disposición o cancelar el puntero interrumpe la serie. Las notificaciones nativas de activación o desactivación del IME entre clics la conservan.

Mantén pulsado el botón izquierdo y arrastra para ampliar desde un ancla fija, incluso a través de grafemas y tramos con saltos de línea o RTL. Arrastrar fuera del área visible del texto desplaza el contenido hacia ese borde hasta soltar el botón o alcanzar el límite del documento. El arrastre acaba al soltar el botón, salir de la ventana, perder el foco, cambiar los DPI o el ciclo de vida o iniciar la composición.

La rueda desplaza el campo bajo el puntero sin mover la selección ni tomar el foco de texto. Si la rueda solo envía movimiento vertical, Shift lo convierte en horizontal. Cada línea equivale a 36 píxeles lógicos. Los deltas en píxeles físicos del panel táctil se convierten según los DPI de la ventana. Los desplazamientos se limitan al contenido.

Usar la rueda al arrastrar ajusta el extremo activo de la selección bajo el puntero inmóvil y conserva el ancla. La posición manual se mantiene entre redibujados. Al escribir, navegar o cambiar la composición se vuelve a mostrar el cursor. El cursor fijo permite suspender el renderizado en reposo. Escape cancela una composición activa o sale si no hay ninguna.

Cuando el campo tiene el foco y el IME no está componiendo, Ctrl/Cmd+C, X y V copian, cortan y pegan texto plano. Copiar o cortar sin selección y pegar texto vacío no produce cambios. Los fallos del portapapeles se imprimen en stderr y el editor sigue abierto. Cierra la ventana o pulsa Esc para salir.

Linux requiere un controlador y un cargador de Vulkan y X11 o Wayland. La CI instala las bibliotecas nativas de desarrollo indicadas en su flujo de trabajo. Windows requiere un controlador operativo de DX12 o Vulkan.

### Elegir un backend gráfico

`RendererOptions::default()` usa `Backend::Auto`. En Windows prueba DX12 y después Vulkan, en Linux usa Vulkan y en Apple, Metal. Si falla la inicialización, Auto prueba la API siguiente. `renderer.backend()` indica la API elegida y `renderer.backend_failures()` conserva los fallos anteriores y la etapa de inicialización. Si se elige explícitamente un backend no disponible o incompatible con el destino, se devuelve un error sin probar otro.

El `Renderer` de bajo nivel elige el backend al construirse. Su método `device_lost_reason()` informa de la [pérdida del dispositivo wgpu](https://docs.rs/wgpu/30.0.1/wgpu/enum.DeviceLostReason.html) por separado de los errores de validación. El ejecutor de ventanas nativas recrea el dispositivo con las opciones originales y conserva el estado de la interfaz. Consulta la [gestión de la vida útil del renderizador](widgets.md#varias-ventanas). La demo ofrece las mismas opciones con `--backend`.

```sh
cargo run -p zest-quad -- --backend dx12 --smoke
cargo run -p zest-quad -- --backend vulkan --smoke
```

En Rust, pasa `RendererOptions { backend: Backend::Vulkan, ..Default::default() }` a `Renderer::with_options`. El renderizador elige una superficie sRGB RGBA8 o BGRA8 con presentación FIFO. Una superficie de tamaño cero queda suspendida hasta que su tamaño vuelva a ser distinto de cero. La ruta de ventana posee la ventana mediante `Arc` y limita las operaciones de superficie al hilo de creación.

### Estadísticas de fotograma

Cada primitiva visible usa `zest::gpu::FrameStats::INSTANCE_BYTES` de datos de instancia, actualmente 88 bytes incluido el desplazamiento fuera del eje. El sombreador de vértices expande un rectángulo a dos triángulos y una instancia triangular a un triángulo visible. Los rellenos sólidos, líneas, degradados, triángulos de trazados y rectángulos redondeados pueden compartir una llamada de dibujo con imágenes. Cambiar de textura muestreada, cruzar un límite de capa o procesar el fondo inicia otra serie. Una imagen entre dos rellenos se dibuja con ellos en una llamada y conserva el orden de dibujo.

Los mapas de bits de texto pequeños comparten un atlas limitado. Dos ranuras de búfer reutilizables crecen a capacidades que son potencias de dos dentro de los límites del dispositivo. Una lista vacía limpia el destino sin reservar un búfer de instancias. Los contadores de CPU de `last_frame_stats()` indican la cantidad de primitivas, llamadas de dibujo, bytes de instancias subidos y capacidad del búfer elegido.

Los recortes redondeados o transformados y los [degradados con varias paradas](paths.md#degradados-con-varias-paradas) comparten un búfer de almacenamiento opcional del sombreador de fragmentos. `clip_bytes` cuenta los índices de recorte por instancia y los enlaces de máscaras. `gradient_bytes` cuenta cuatro bytes de longitud y 20 por parada para cada bloque de paradas asignado por separado. Los clones comparten la carga incluso con geometrías distintas.

Todos los triángulos de la malla evalúan el mismo degradado en los centros de los píxeles físicos, incluso con multimuestreo. El renderizador crea esta canalización bajo demanda. Requiere dos grupos de enlace y un búfer de almacenamiento de fragmentos de solo lectura en el dispositivo anfitrión. Sin máscaras, las formas sencillas, imágenes, `LinearGradient` y `SrgbGradient` pueden usar la canalización predeterminada sin tabla.

> El resto de esta referencia está disponible por ahora en inglés.

`layer_count` counts visible isolated groups. `layer_bytes` is the size of
their resolved color pixels, excluding blur, alignment and multisampling.
`layer_reuses` counts matching resolved texture slots retained from the
previous frame. `trim_memory()` releases the renderer's retained slots.
`draw_calls` includes offscreen draws and replayed backdrop prefixes.
Each group renders into the enclosing rectangle of its transformed vertices,
rounded out to physical pixels and restricted to the viewport. Groups of the
same size share a multisample attachment. A 512 MiB budget covers resolved
layers, backdrop prefixes and their multisample attachments, charging each
texture in 64 KiB increments. Oversized plans fail before target allocation.

### Pixel checks and capture

`--smoke` presents 20 frames, requests a window resize, tests zero-size
suspend/resume, then reads offscreen renders back from the GPU. Eighteen
pixel samples check fractional DPI, bounds/orientation, padded row copies, sRGB
encoding and opaque/premultiplied-alpha blending (two byte tolerance). Additional
checks render 129 quads in one draw, test clipped gradients and shared triangle
edges at four device scales, nested clips and reversed painter order,
grow/reuse buffers, and check every pixel in a clear-only capture. The first two
onscreen frames test empty slots before their first vertex buffer allocation.

Image checks cover padded RGBA upload, UV crop/orientation, clipping, tint/alpha,
material order, adjacent batching, stale/foreign handles and fence retirement.
Smoke uses a 4 KiB texture upload ring, uploads 64 retained images through repeated
wraps, verifies every image in a later grid, and checks oversized dedicated
staging followed by another ring upload. To save
the demo display list rendered offscreen as PPM:

```sh
cargo run -p zest-quad -- --smoke --capture target/quad-smoke.ppm
```

Text checks shape Latin/Cyrillic/Arabic with explicit fallback fonts, upload
white coverage textures, and compare every readback pixel to the CPU coverage
blended on black in linear space (two byte tolerance after sRGB encoding).
They cover DPI 1/1.25/1.5, clipping and texture retirement. This verifies the
CPU-to-GPU path; it does not replace independent reference shaping goldens.

Editor smoke replays the same binding used for real keyboard/IME events, checks
selection/caret/preedit pixels, verifies that selection changes do not upload
text again, and exercises IME clear/commit/undo, focus cancellation, caret/drag
scrolling, wheel normalization at fractional DPI, clipped drag highlight pixels,
candidate-area bounds and texture retirement. Pointer tests use controlled elapsed
time for stationary-edge autoscroll, limit its step after a stall, and verify it
stops at document boundaries or capture cancellation. Native IME candidate
windows and actual keyboard layouts still require manual platform testing;
event replay does not establish their behavior.
Navigation checks cover vertical goal columns, visual movement in mixed bidi
text, Shift extension, ligature/grapheme boundaries, empty documents and soft-wrap
affinity. Page tests also cover tiny/extreme viewport heights, fractional DPI,
short lines, trailing empty lines and progression through narrow wrapped bidi
text. GPU checks verify the caret moves between visual lines even when its byte
offset is unchanged, page scrolling retains its viewport-relative height, Shift
page selection paints correctly and navigation reuses the same bitmap/image.
Controlled-time pointer tests and GPU replay exercise double/triple-click
selection, whole-word drag reversal, RTL, newline copy and highlight pixels
without accessing the system clipboard or sleeping between synthetic presses.

`Renderer::capture` and `capture_list` provide synchronous packed sRGB RGBA8 readback for tests and
screenshots. Ordinary rendering never reads pixels back. Validation and device
loss errors from a standalone device are surfaced as `RenderError`. Recreate
the renderer after a terminal device error. Host-owned devices keep their own
error handlers. Platform validation layers and loader diagnostics depend on
the system configuration.

## Display lists and clipping

[Cache a display list](#cache-a-display-list) · [Clip geometry and renderer upgrades](#clip-geometry-and-renderer-upgrades)

`zest::paint` is available without the GPU feature. `DisplayList` is an immutable
paint snapshot; `Painter` validates geometry/colors/UVs, preserves declaration order,
intersects nested clips and omits fully clipped or transparent primitives:

```rust
use zest::{geometry::Rect, paint::{DisplayList, Quad}};

let list = DisplayList::build(|p| {
    p.quad(Quad {
        bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
        color: [1.0, 0.0, 0.0, 1.0],
    })?;
    p.with_clip(Rect::from_xywh(20.0, 20.0, 40.0, 40.0), |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
            color: [0.0, 0.0, 1.0, 0.5],
        })
    })
}).expect("valid paint data");
assert_eq!(list.len(), 2);
```

Pass the snapshot to `Renderer::render_list` or `capture_list`. Single-quad
`render`/`capture` calls and the `zest::gpu::Quad` import remain available.

### Cache a display list

`DisplayListCache<K>` retains one CPU snapshot under an application-owned key.
`get_or_try_build(key, builder)` returns an `Arc<DisplayList>`; equal keys skip the
builder and share command buffers. Changed keys publish a new snapshot only on
success. Errors are returned, rather than substituting old paint; errors/panics
leave the previous entry available under its previous key. `get(&key)` reads only
a matching entry, and `clear()` releases cache ownership. Previously returned Arcs
remain immutable CPU snapshots. Keys need `PartialEq`, with no Clone/Default bound;
builder errors may use any type.

The caller must include every paint input in the key, or clear the cache when it
changes. This includes resource identities and device recovery. The cache owns no
GPU images and does not schedule/acknowledge frames; keeping an old Arc does not
keep its referenced textures alive. Scene invalidation, layout comparison and GPU
resource validation remain separate contracts.

The layout window uses this cache with geometry identity, visible interaction
flags, selection/modal decoration, tint, scrollbar geometry/appearance and text
image identities/bitmap bounds. Dirty/capture bookkeeping is excluded, so retrying
or acknowledging a frame can reuse its commands. Clearing/restoring GPU images
replaces cached image handles while retaining CPU paragraphs. GPU smoke compares
cached/direct commands and pixels across interaction, clipping and scrolling.

### Clip geometry and renderer upgrades

Nonfinite clips are errors; empty/negative clip extents hide their child scope.
Invalid quad input is rejected even when clipped out. A returned clip-scope error
rolls back its commands, and a failed list builder exposes no partial snapshot.
Child painters preserve the parent's clip without a mutable global clip stack.
Clipping trims axis-aligned rectangles and adjusts image UVs on the CPU.
`Painter::rounded_rect`, `gradient`, `fill_gradient`, `shadow`, `line` and
`circle` keep their original geometry when partly clipped. The shader computes
antialiasing coverage in physical pixels.
`Painter::triangle`, `triangle_gradient`, `fill_triangles` and
`fill_triangles_gradient` clip both winding orders. The
optional `paths` feature adds `PathMesh`, `Painter::mesh` and
`Painter::mesh_gradient`. See [vector drawing](paths.md).
`Painter::with_rounded_clip` applies a shared antialiased mask to every
primitive in a scope. Nested masks intersect without creating new draw calls.
Custom renderers should pair `DisplayList::primitives()` with
`DisplayList::rounded_clips()`. Each span indexes the original primitive
order. Iterate spans in reverse to visit enclosing masks before their children.

When updating a custom renderer from 0.2.0, handle `Primitive::GradientFill`
and `Primitive::GradientTriangle` by looking up each command's gradient
index in the same snapshot's `DisplayList::gradients()`. A
`Primitive::Layer { layer, count }` at index `i` groups the next `count`
commands, including any nested layer markers and transforms. Draw that
range over transparent black and composite it at `i`, then continue at
`i + 1 + count`. Apply masks indexed at the marker to the composite once.
Exhaustive error matches also need `PaintError::InvalidGradient` and
`PaintError::InvalidLayer`. Include `gradient_bytes`, `layer_count`,
`layer_bytes` and `layer_reuses` when constructing `gpu::FrameStats`, or use
`..Default::default()`.

## Image resources

[Texture uploads and retirement](#texture-uploads-and-retirement)

With the `gpu` feature, `Renderer::upload_rgba8(width, height, bytes)` accepts
top-to-bottom straight-alpha sRGB RGBA8 data and returns an `ImageId`. Use
`Painter::image(Image::new(id, bounds))` to include it in a display list.
`Image::uv` is a normalized rectangle within [0, 1]. The `tint` is straight-alpha
linear RGBA. Sampling defaults to nearest with clamp-to-edge at mip level zero.
Use [linear filtering](widgets.md#imágenes) for smooth scaling. The shader
decodes sRGB through the texture format and respects the premultiplied flag.
Enable `images` for `ImageData::decode` and `ImageData::load`. For raw pixels,
use `ImageData::from_rgba8`
and `ui.image(&data)` for CPU images, or `Renderer::register_texture` and
`Image::from_texture` for an existing same-device texture. The widget API
supports contain, cover, stretch and tint. `ui.image_id` also makes the same
data available to a custom canvas. Visible clones share their uploaded texture.

### Texture uploads and retirement

On a standalone renderer, `upload_rgba8` uses a reusable staging ring with
aligned row pitches. The default capacity is 4 MiB. Set
`RendererOptions::upload_ring_capacity` to another power of two of at least
256 bytes within the adapter limit. Completion callbacks reclaim submitted
ranges. Ring exhaustion waits for completion, and an upload larger than the
ring uses a dedicated buffer. `wgpu` manages usage transitions and coherency.

Automatic widget textures and embedded renderers use `Queue::write_texture`.
`FrameRenderer` packs text into 512 × 512 RGBA pages with a default 4 MiB
budget. See the [embedding guide](widgets.md#integración-en-una-aplicación-wgpu)
for controls, overflow and the lifetime of recorded bundles.
These writes take effect on the next queue submission. `upload_stats()`
reports direct queue uploads, ring uploads, bytes, pending ranges, wraps,
waits and dedicated allocations. The internal white texture is excluded.
`coherent` is always `None`. Ring capacity limits shared staging storage only.

`remove_image(id)` invalidates the handle immediately and queues native resources
for retirement after their last upload/draw submission completes. Later rendering,
captures and uploads collect completed entries; `wait_idle()` drains retirement
after waiting, and shutdown releases all owned resources. `image_stats()` counts
live user images and retired entries, excluding the internal white texture.
Stale handles, handles from another arena/renderer, and wrong resource kinds
cannot alias an image after slot reuse. Display lists with stale/foreign handles
fail before GPU submission and do not make the renderer terminal. Recreating a
renderer requires reuploading images; old IDs belong to its old resource arena.

The underlying `zest::resource::{ResourceArena, ResourceId}` is also available in
headless builds. It provides typed, arena-local generational identities; its
owner controls actual destruction. Resource marker types prevent mixing kinds
at compile time; exhausted generations retire slots instead of wrapping.

## Unicode editing model

[Selection and navigation](#selection-and-navigation) · [Composition, history and clipboard](#composition-history-and-clipboard)

Enable the facade's `text` feature to use `zest::text`, or depend directly on
`zest-text`. Its default editing model has no window, font, ECS or GPU dependencies. The deterministic
console demo (`cargo run -p zest-text-demo`) checks editing and composition;
it does not open a text editor window.

```rust
use zest::text::{Selection, TextBuffer};

let mut text = TextBuffer::new("Привет 👩🏽‍💻");
text.backspace().unwrap(); // se elimina el emoji completo de una vez
assert_eq!(text.text(), "Привет ");
text.set_preedit("にほん", Some(Selection::caret("にほん".len()))).unwrap();
assert_eq!(text.text(), "Привет "); // el texto confirmado no cambia
assert_eq!(text.display_text(), "Привет にほん");
text.commit_preedit("日本");
text.undo().unwrap(); // una operación deshace todo el texto recién confirmado
assert_eq!(text.text(), "Привет ");
```

### Selection and navigation

`Selection` stores anchor/head as UTF-8 byte offsets and preserves direction.
Document selections must lie on extended grapheme boundaries. Movement and
deletion use [unicode-segmentation](https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/)
to keep combining marks, emoji sequences and CRLF together. New carets snap
forward to a grapheme boundary after an edit merges adjacent clusters. Movement
is in logical string order. The optional paragraph layer provides visual bidi
movement, line navigation and layout hit testing for interactive editors. Text and line
endings are preserved verbatim.

`Movement::PreviousWord` / `NextWord` and `delete_previous_word()` /
`delete_next_word()` use Unicode word segments in logical string order. Backward
steps reach the previous segment's start; forward steps reach the next segment's
end, skipping intervening whitespace. Punctuation and emoji remain navigable
segments. Segmentation keeps full-document context for apostrophes and numbers,
and endpoints snap outward to extended grapheme boundaries. Existing selections
collapse before unextended motion; deletion replaces the selected range directly
and undo restores its original direction. This is Unicode segmentation, without
locale-specific dictionary or programming-language subword rules.

The paragraph layer adds `Navigation::WordLeft` / `WordRight` using Parley's visual
word boundaries, preserving bidi/wrap affinity and Shift anchors. It skips stops
inside model graphemes and resets the saved vertical goal column. Logical model
steps and visual paragraph steps can differ in mixed-direction text. Word motion
does not change history, rebuild the paragraph or upload another text image.
Word commands are blocked during preedit; an accepted deletion that changes no
text still reveals a manually hidden caret.

`Paragraph::move_selection_page(&selection, PageDirection::Down, height, extend)`
takes a positive finite viewport height in logical pixels; `PageDirection::Up`
moves backward. It uses displayed-line metrics, moves at least one line when
possible and clamps at the first/last line before reaching the document edge on
another outward step. Page and Up/Down moves share the saved horizontal goal,
including through short lines and grapheme normalization. Line lookup uses the
caret's center so small rounding overlaps between fractional-DPI line bounds do
not select a neighboring row. At wrapped bidi boundaries, it resolves the caret
affinity onto the target line to keep vertical navigation progressing. Invalid
heights and foreign snapshot states return
errors without mutation. Page navigation preserves history and the text image;
the demo shifts the viewport by the actual caret displacement, clamps it and
reveals the caret after manual scrolling. IME, focus and synthetic-event guards
also apply to page keys.

### Composition, history and clipboard

Preedit replaces the selected range only in `display_text()`. Its cursor is
relative to the preedit string and may use any UTF-8 scalar boundary. Invalid
document/preedit offsets return an error before mutation. During composition,
document edits, navigation and undo/redo return `CompositionActive`; the host
must commit or cancel first. An empty preedit cancels it. A commit may differ
from the last preedit or arrive without one. `display_selection()` and
`preedit_range()` project document-relative state into display-string byte offsets;
a hidden IME cursor returns None. `TextBuffer::clone()` makes an independent
copy including composition and bounded history, supporting staged edits.

Each actual replacement is one undo step, restoring text and directional
selection. Cursor-only changes and identical replacements retain redo; a new
text edit discards the redo branch. `HistoryLimits` bounds combined undo/redo by
edit count and UTF-8 delta payload bytes (defaults: 128 edits / 1 MiB). It excludes
allocation overhead and document/preedit storage. Oldest edits are evicted;
an edit larger than the budget succeeds but clears history so stale deltas cannot
be replayed. Zero in either limit disables history. `history_stats()` reports
both stacks and their combined payload size.

The `String` model scans grapheme boundaries and shifts text during edits.
It targets short UI fields. `zest-widgets` handles pointer selection and scrolling.
The `desktop` feature adds native winit input and clipboard integration.

The demo routes [winit IME events](https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html),
enables IME only for text focus, and updates the candidate area from the visible
caret in logical window coordinates. It handles the empty preedit preceding a
commit as one text edit. Focus loss, IME disablement and Escape cancel pending
preedit; late commits are ignored until IME is enabled again. Key releases,
synthetic focus key events, shortcut payloads and control text are not inserted.
Ctrl+Alt text remains available for AltGr; Option text remains available on macOS.
Command shortcuts use physical A/Z/Y/C/X/V positions so switching to a Cyrillic
layout does not disable selection, history or clipboard commands; ordinary typing
uses the event's text payload.
The binding stages the model/history and paragraph layout before accepting an
edit. If a raster budget is exceeded, it keeps the last accepted document and
reports the rejection to stderr; an active native composition is reset.

The demo opens [arboard 3.7.0](https://docs.rs/arboard/3.7.0/arboard/struct.Clipboard.html)
lazily on the first clipboard command and retains it until the window closes,
including for Linux clipboard ownership. Image clipboard support is disabled;
the Linux build enables Wayland data control as well as X11 support. Clipboard
availability depends on the desktop session. The core text model and default
facade do not depend on an OS clipboard backend.

Copy preserves selection, navigation, history and the text image. Cut stages the
deletion and paragraph layout, writes the selected text, then accepts the edit;
a failed write or layout check keeps the document and history intact. Paste is
one undo step and converts CRLF and bare CR to LF, preserving tabs and Unicode
sequences. Other control characters are rejected; copying embedded NUL is also
rejected to avoid truncation on native backends. Incoming plain text and the
resulting pasted document are limited to 64 KiB of UTF-8, with paragraph raster
budgets still applying. Clipboard rejections leave the accepted document intact.
Unit tests and the GPU smoke replay use an in-memory provider, including injected
read/write failures, and do not access the host clipboard. Native clipboard
interaction still needs manual verification on each target desktop.

## Paragraph shaping and rasterization

[Fonts and bitmaps](#fonts-and-bitmaps) · [Paragraph navigation and limits](#paragraph-navigation-and-limits)

Enable `zest`'s `text-raster` feature (or `zest-text/raster`) for
`zest::text::raster::{Rasterizer, RasterOptions}`. Parley/Fontique 0.11.1 perform
font selection, Unicode shaping, bidi ordering and line wrapping; Swash 0.2.10
rasterizes monochrome outlines. These dependencies are optional; `text` alone
retains the small editing-only dependency set. No system fonts are discovered.

`Rasterizer::shape` returns immutable `ShapedText` with resolved fonts and glyphs.
`shape.measure(MeasureWidth::Definite(width))` returns logical typographic width,
height and line count; `MinContent` and `MaxContent` use actual line-breaking
passes. Width includes trailing whitespace and excludes ink overhangs. Measurement
reflows a cloned layout, preserving the original shaping; it creates no glyph
masks or RGBA bitmap. Shape options retain font-size/scale limits and the 64 KiB
text limit; measurement does not consume the bitmap dimension/pixel budget.
Shapes retain their font data after the rasterizer is dropped. They are
caller-owned; there is no global shaping cache or automatic font invalidation.
The current shaping API is part of `text-raster`, including its dependencies.

`Rasterizer::shape_weighted` accepts an OpenType weight. `ShapedText::reflow`
returns a reusable `ParagraphLayout` with navigation and selection geometry.
`Rasterizer::rasterize_region` takes a physical origin and size. It renders a
window of that layout, keeping selection identities valid across tile changes.
Large widget paragraphs cache visible 512 × 256 tiles. The complete paragraph
may exceed the per-bitmap limits.

`Rasterizer::paragraph_from_shape(&shape, width)` reflows and rasterizes a saved
shape into a `Paragraph` without font lookup or another shaping pass. Its width
is logical and its fonts/font size/DPI come from the shape (`shape.scale()`).
The receiving rasterizer needs no registered fonts. Raster width, dimension,
pixel and mask budgets remain enforced, so zero width is valid for measurement
but cannot produce a paragraph bitmap. The shape and prior paragraphs stay
unchanged after success or failure; each new paragraph has its own selection
snapshot identity. Retain it while only selection, tint or position changes.

```rust
use zest::text::raster::{RasterOptions, Rasterizer};

let mut raster = Rasterizer::new();
let families = raster.register_font(std::fs::read("assets/fonts/NotoSans.ttf").unwrap()).unwrap();
let bitmap = raster.rasterize("Привет, office!", &[families[0].as_str()],
    RasterOptions { font_size: 24.0, width: 400.0, scale: 1.5 }).unwrap();
// Con la característica gpu puedes llamar a renderer.upload_rgba8(bitmap.width, bitmap.height, &bitmap.rgba8)
```

### Fonts and bitmaps

Register application-owned font bytes and supply an ordered list of registered
families for fallback. Missing characters produce tofu glyphs and increment
`metrics.missing_glyphs`. The demo/test fonts cover Latin/Cyrillic and Arabic,
not general CJK or emoji. Their source revision, SHA-256 hashes, copyrights and
SIL OFL 1.1 licenses are in [assets/fonts](fonts.md). The
`default-fonts` feature of `zest-widgets` includes both. `zest-text` itself uses
explicitly registered fonts. Distributions should retain the font licenses.

`RasterizedText` contains a white straight-alpha RGBA8 bitmap, physical bitmap
origin and dimensions, scale and logical typographic metrics. Ink bounds include
negative overhangs and accents beyond those metrics. To place a bitmap at logical
paragraph origin `(x, y)`, use image origin `(x + origin_x/scale, y + origin_y/scale)`
and size `(width/scale, height/scale)`; image tint supplies linear text color.
Coverage is alpha, so it is not sRGB encoded before upload. Normal GPU rendering
requires no readback.

Reuse one rasterizer per coarse UI context and retain the resulting bitmap/GPU
image until text, fonts, wrapping width or DPI changes. The demo reuses its image
across redraws and replaces it when text or DPI changes. The widget layer caches
shapes and reflowed paragraphs, then uploads visible text bitmaps. The GPU atlas
stores small bitmaps as units, so two different labels can contain duplicate
glyphs. The [CPU glyph cache](widgets.md#máscaras-de-glifos) reuses masks across
different labels. Rendering uses grayscale outlines. Color emoji and rich text decorations
remain outside this path.

### Paragraph navigation and limits

`Rasterizer::paragraph` returns an immutable `Paragraph` retaining that same
layout plus its bitmap. `caret`, `selection_rects` and `hit_test` use logical
coordinates relative to the paragraph origin. UTF-8 offsets are validated;
scalar offsets inside a shaped cluster resolve to cluster geometry. Hit testing
snaps forward to a grapheme boundary accepted by `TextBuffer`. These byte-only
methods canonicalize bidi/soft-wrap affinity. Interactive editing uses
`Paragraph::layout_selection` or `selection_at` to create a `LayoutSelection`,
then `move_selection` with `Navigation`, or `move_selection_page` with a viewport
height and `PageDirection`, plus an extension flag. The state retains both
endpoint affinities and the horizontal goal for repeated vertical moves.
`selection_caret` and `selection_geometry` use that retained visual state;
`extend_selection` preserves the pointer anchor's affinity. `selection()` gives
grapheme-aligned model byte offsets. `same_position()` compares visual endpoints,
not the saved vertical goal column.

`selection_at_granularity(x, y, SelectionGranularity::Word)` selects the pointed
Unicode word segment; `Line` selects a displayed row including its hard line
break, and `Grapheme` places a caret. Range endpoints snap outward to extended
grapheme boundaries. `extend_selection_granularity` takes the original selection
from the press, coordinates and the same granularity on every drag update; it
keeps that complete initial word/line when crossing it. Whitespace, punctuation,
wrapped lines, empty paragraphs and final empty lines have defined selections.
These operations share the paragraph snapshot/coordinate validation and leave
the text, history and bitmap untouched. The demo handles click timing in its
pointer binding; the text library does not read a system clock.

Layout selections belong to one immutable snapshot. Using them with another
paragraph returns `ForeignSelection`; rebuild them from model offsets after text,
font, wrapping width or DPI changes. The demo clears cached navigation on a layout
rebuild or model edit, and blocks navigation while IME preedit is active.
The demo projects the editing model's display selection into these snapshots,
paints selection behind text and preedit underlines/caret above it, and clips
everything to the field viewport. Selection-only changes reuse the same bitmap
and GPU image.
`Paragraph::content_size()` includes trailing whitespace, bitmap ink and the
line-end carets in the positive scroll extents from the paragraph origin, allowing
the viewport to reach whitespace and a final empty line. Negative ink overhangs
remain available through the bitmap's origin/dimensions.

Each call accepts at most 64 KiB of text. Registered input font bytes total at
most 16 MiB. Output is limited to 4096 pixels per dimension and 4 Mi pixels;
retained intermediate glyph masks have a separate 4 MiB limit. These limits do
not bound the libraries' internal caches or all temporary allocations. Font size
must be positive and at most 256 logical units, physical font size 1–512 pixels,
scale positive and at most 8, and physical wrapping width 1–4096 pixels for the
whole-bitmap paragraph constructor. Invalid
options, unknown fonts and budget failures return errors. Use trusted font assets.

## Scene updates

`Scene::update` declares the complete scene. `Scene::update_children` declares all
children of an existing container, recursively, without rebuilding its ancestors
or sibling branches:

```rust
use zest::Scene;

let mut scene = Scene::default();
let mut panel = None;
scene.update(|ui| {
    panel = Some(ui.container("panel", |ui| {
        ui.button("save", "Save");
    }));
    ui.button("status", "Ready");
}).expect("unique widget keys");

scene.update_children(&panel.unwrap(), |ui| {
    ui.button("save", "Save changes");
}).expect("valid panel and unique widget keys");
assert_eq!(scene.stats().nodes, 3); // se conserva el nodo status
```

The partial builder starts inside the target container's identity path. Repeat
only scopes declared inside it; do not redeclare the target. Omitted descendants
are removed, so an empty builder clears the container. Retained widgets keep
their ECS entities and interaction state; removing a widget clears its focus.
Removing a modal root also closes its nested scopes, restores saved focus when
available and refreshes scene-wide input eligibility/paint. Unknown targets,
leaves used as targets, duplicate IDs and declarations
outside the target subtree are rejected before scene mutation.

`roots()` and `children(&id)` expose declaration order without exposing ECS types.
Child lookup returns `None` for an unknown ID and an empty slice for an existing
empty node. The retained hierarchy lets partial reconciliation walk only the
old and new descendants of the chosen container. Updates remain synchronous
and explicit; there is no automatic dependency tracking. The optional layout
tree is synchronized separately.

## Coordinates

`zest::geometry` separates logical window pixels, physical device pixels and
canvas document coordinates at compile time:

```rust
use zest::geometry::{Logical, Point, Rect, ScaleFactor};

let scale = ScaleFactor::new(1.25).expect("valid DPI scale");
let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 40.0);
assert!(bounds.contains(Point::<Logical>::new(10.0, 5.0)));
let physical = bounds.to_physical(scale);
assert_eq!(physical.size.width, 125.0);
```

Coordinates use `f64`. DPI conversion preserves fractional pixels; platform
adapters will choose the rounding policy for integer surface sizes. Scale factors
must be finite and positive. `CanvasTransform` maps document coordinates to
logical pixels independently of DPI.
Rectangle containment includes minimum edges and excludes maximum edges;
intersection returns `None` for empty, touching or disjoint bounds. Bounds with
nonfinite coordinates, sizes or maximum edges are treated as empty.

## Reconciliation baseline

```sh
cargo bench -p zest-core --bench reconciliation --locked
cargo bench -p zest-core --bench reconciliation --locked -- --smoke
```

The full benchmark runs 1,000 and 10,000 keyed buttons under one container. It
measures unchanged declarations, keyed reversal, one changed label and alternating
insertion/removal. Each scenario warms up for 10 updates, then reports nearest-rank
p50/p95/p99 over 100 samples. Timing includes the immediate builder, string and ID
allocation, duplicate validation and ECS reconciliation; key preparation and
correctness checks run outside the timed section. This measures complete scene
updates even when one label changes, rather than partial rebuild performance.

Every iteration checks mutation counts, retained focus/hover, node count and stable
archetype count. The smoke mode uses 100 buttons, two warmup updates and four
samples to exercise these checks in CI; its percentiles are not performance data.
The harness uses the standard library and adds no dependencies. Record the CPU,
OS, Rust version and power/build settings alongside results when comparing runs.
`FullSidebar` and `PartialSidebar` also compare the same one-button panel beside
the large list: both change its label on every update, using a complete scene
declaration or `update_children`, respectively. The partial path retains the
large list and validates the panel's identity, label and hierarchy after each
sample. Partial updates still rebuild the entire selected subtree; changing one
button in a flat list requires declaring that list's other children.

These timings cover CPU reconciliation only. The [widget frame benchmark](performance.md)
also measures layout, text, animation and paint. Measure presentation,
allocation counts and idle wakeups separately. CI has no timing gate.

CI is configured for formatting, Clippy, tests, the headless/text demos and benchmark
smoke checks on Windows, Linux and macOS. Linux additionally runs the quad/pixel
smoke under Xvfb with Mesa software Vulkan. A separate Linux job tests minimum
Rust 1.95. CI also cross-checks the Android ARM64 entry point. Local GPU checks
cover Windows on DX12 and Vulkan, Ubuntu 24.04 under WSL with Mesa software
Vulkan on X11 (Xvfb) and Wayland (Weston), and the Android 15 x86_64 emulator.
Antialiased edge pixels can vary slightly between backends. A real macOS/Metal
run and physical mobile hardware still need separate verification.

## Structure

- `zest` re-exports the public modules selected by Cargo features.
- `zest-core` owns the scene, input state, events, semantics and resources.
- `zest-layout` retains Flexbox trees and immutable logical snapshots.
- `zest-text` handles Unicode editing, explicit fonts, shaping and rasterization.
- `zest-paint` builds ordered, clipped, renderer-independent display lists.
- `zest-widgets` builds controls, themes, virtual lists, custom canvases and frames.
- `zest-gpu` renders WESL-based pipelines with the safe `wgpu` API.
- `zest-platform` runs native windows, translates input and exposes optional desktop accessibility.
- `zest-extras` adds application commands, history and virtualized editor controls.
- `demos` contains the gallery, workbench, adaptive journal and low-level examples.
- Local `examples` checkouts are reference material outside the workspace.

## License

Source code is licensed under [Apache-2.0](../../LICENSE). Bundled Noto fonts retain
their [SIL OFL 1.1 licenses](fonts.md).
