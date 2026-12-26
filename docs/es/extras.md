# Componentes de edición, tablas de datos y paneles acoplables en Zest

[Zest](README.md) · [Documentación](index.md) · [English](../extras.md) · [Русский](../ru/extras.md) · [简体中文](../zh-CN/extras.md) · **Español** · [日本語](../ja/extras.md) · [Português (Brasil)](../pt-BR/extras.md)

**En esta página** · [Compartir una acción entre botones, atajos y búsqueda](#compartir-una-acción-entre-botones-atajos-y-búsqueda) · [Deshacer y rehacer](#deshacer-y-rehacer) · [Tablas y árboles virtuales](#tablas-y-árboles-virtuales) · [Paneles divididos y acoplamiento](#paneles-divididos-y-acoplamiento) · [Tablas editables y fechas](#tablas-editables-y-fechas) · [Inspeccionar datos y editar código](#inspeccionar-datos-y-editar-código) · [Texto enriquecido, notificaciones y arrastrar y soltar](#texto-enriquecido-notificaciones-y-arrastrar-y-soltar)

Activa `extras` en la fachada `zest`. Incluye `widgets` y permite pruebas sin ventana. Añade `desktop` para usar ventanas nativas. Guarda cada controlador en la estructura de la aplicación que posee los datos que muestra.

## Compartir una acción entre botones, atajos y búsqueda

Un comando guarda una acción tipada, una etiqueta, un atajo opcional, palabras clave y un rol de foco. El registro rechaza acciones duplicadas y atajos con ámbitos superpuestos. `set_enabled` afecta a la vez al atajo, el botón, los menús y la paleta.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

```rust
use zest::{extras::{Command, CommandPalette, CommandRegistry}, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action { ToggleGrid, Reset }
let mut registry = CommandRegistry::new([
    Command::new(Action::ToggleGrid, "Toggle grid")
        .keywords("guides сетка").shortcut(Shortcut::command('G')),
    Command::new(Action::Reset, "Reset view")
        .shortcut(Shortcut::function(4))
        .when_focused(SemanticRole::InteractiveCanvas),
])?;
registry.set_enabled(&Action::Reset, false);
let mut palette = CommandPalette::default();
let mut grid = false;
let mut ctx = Context::new();
let mut show = |ui: &mut Ui<'_>| {
    if ui.take_shortcut(Shortcut::command('K')) {
        palette.open(ui);
    }
    let button = registry.button(ui, &Action::ToggleGrid).unwrap();
    let menu = ui.context_menu(&button, registry.commands().iter()
        .map(|command| command.menu_item(Some(&button.id)))).copied();
    let shortcut = registry.take_shortcut(ui).copied();
    let chosen = palette.show(ui, &registry).copied();
    for action in [button.clicked().then_some(Action::ToggleGrid), menu, shortcut, chosen]
        .into_iter().flatten()
    {
        match action {
            Action::ToggleGrid => grid = !grid,
            Action::Reset => {}
        }
    }
};
let viewport = Size::new(680.0, 520.0);
ctx.frame(viewport, &mut show)?;
ctx.handle_event(Event::Shortcut(Shortcut::command('G')));
ctx.frame(viewport, show)?;
assert!(grid);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Pasa el ID del propietario original a `Command::menu_item` para mantener disponible un comando vinculado al foco cuando este pase al menú. Consulta el [menú de la vista de Material Lab](../../demos/workbench/src/app.rs).

La paleta recuerda dónde estaba el foco antes de pasar a la búsqueda. Los elementos desactivados o eliminados pierden sus comandos de ámbito local. Elige con las flechas arriba y abajo o Re Pág y Av Pág. Intro ejecuta y Esc cierra. Un clic fuera también cierra la paleta. Llama a `show` en cada fotograma.

## Deshacer y rehacer

Usa `History::execute` para una edición preparada. Durante un arrastre puedes actualizar al instante y llamar a `record` una vez al soltar. Ambos métodos de transacción deben conservar las entradas si fallan. Un paso fallido queda en su pila original. Registrar una edición descarta la rama anterior de rehacer.

```rust
use zest::extras::{History, Transaction};

struct SetZoom { from: u8, to: u8 }
impl Transaction<u8> for SetZoom {
    type Error = &'static str;
    fn apply(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.from { return Err("zoom changed"); }
        *zoom = self.to;
        Ok(())
    }
    fn revert(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.to { return Err("zoom changed"); }
        *zoom = self.from;
        Ok(())
    }
}

let mut zoom = 100;
let mut history = History::new(64);
history.execute(&mut zoom, SetZoom { from: 100, to: 125 }).unwrap();
assert!(history.undo(&mut zoom).unwrap());
assert_eq!(zoom, 100);
assert!(history.redo(&mut zoom).unwrap());
assert_eq!(zoom, 125);
```

## Tablas y árboles virtuales

La tabla recibe una función que transforma índices en claves y solo crea celdas para las filas montadas. Las claves deben tener representaciones de texto únicas tras ordenar. El encabezado permanece fijo. La solicitud de ordenación indica columna y sentido para que la aplicación reordene el índice u obtenga otra página. La selección sigue la clave. Los controles dentro de una celda pueden gestionar su propia entrada.

```rust
use zest::{extras::{Column, SortDirection, Table}, prelude::*};

let mut ctx = Context::new();
let mut ids = vec![23, 8, 17];
let mut rows = ListLayout::fixed(ids.len(), 42.0).unwrap();
let mut table = Table::new("Materials", [
    Column::new("Number").width(100.0).sortable(),
    Column::new("Name").weight(2.0),
]);
table.select(Some(8));
ctx.frame(Size::new(440.0, 280.0), |ui| {
    let result = table.show(ui, "materials", 220.0, &mut rows, |i| ids[i],
        |ui, id, column| {
            ui.label(if column == 0 { id.to_string() } else { format!("Sample {id}") });
        });
    if let Some(sort) = result.sort_changed {
        ids.sort_unstable();
        if sort.direction == SortDirection::Descending { ids.reverse(); }
        ui.request_repaint();
    }
})?;
assert_eq!(table.selected(), Some(&8));
# Ok::<(), UiError>(())
```

Los árboles usan recorrido en preorden con raíces a profundidad cero. La validación falla si falta un padre o se repite una clave. `replace` verifica la estructura antes de publicarla. `reveal` expande los antecesores, selecciona la clave y la desplaza a la vista. El segundo argumento controla si se mueve el foco del teclado.

```rust
use zest::{extras::{Tree, TreeItem}, prelude::*};

let mut files = Tree::new("Files", [
    TreeItem::new(10, 0, "Shaders"),
    TreeItem::new(11, 1, "preview.wesl"),
    TreeItem::new(12, 1, "surface.wesl"),
])?;
assert_eq!(files.visible_count(), 1);
assert!(files.reveal(&12, true));
let mut ctx = Context::new();
ctx.frame(Size::new(350.0, 280.0), |ui| {
    files.show(ui, "files", 220.0);
})?;
assert_eq!(files.selected(), Some(&12));
assert_eq!(files.visible_count(), 3);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Paneles divididos y acoplamiento

`SplitPane::new(Axis::Row, 0.3)` divide el área a izquierda y derecha y asigna un 30 % al primer lado. `Axis::Column` divide arriba y abajo. La función de `show` recibe `Side` y el tamaño lógico real. Configura `min_lengths` para proteger el contenido. Cambia el tamaño arrastrando o con las flechas y restablécelo con doble clic.

`Dock` gestiona las divisiones y los grupos de pestañas de una ventana. Da a cada pestaña un ID único y estable. Su representación textual sirve de etiqueta. La función solo se ejecuta para la pestaña activa de cada panel, por lo que los datos persistentes del editor deben guardarse fuera.

```rust
use zest::{extras::{Dock, Edge}, prelude::*};

let mut dock = Dock::new(["Preview", "Source"])?;
let main = dock.first_pane();
let inspector = dock.split(main, Edge::Right, 0.32, ["Inspector"])?;
let mut ctx = Context::new();
ctx.root = Panel::column().fill();
ctx.frame(Size::new(860.0, 520.0), |ui| {
    dock.show(ui, "workspace", ui.viewport(), |ui, tab, size| {
        ui.heading(*tab);
        ui.caption(format!("{:.0} × {:.0}", size.width, size.height));
    });
})?;
assert_eq!(dock.active(inspector), Some(&"Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Arrastra una pestaña a la barra para insertarla, al centro para agruparla o a un borde para dividir el panel. Esc cancela. Desde el código usa `select`, `move_tab`, `split_tab` o `close`. Al eliminar la última pestaña del panel se pliega la rama vacía. El espacio de trabajo debe conservar una pestaña como mínimo.

En [Material Lab](../../demos/workbench/src/app.rs) puedes ver estos componentes con una vista previa de GPU en vivo, un modelo de datos y una paleta de comandos por teclado.

### Guardar un espacio de trabajo

Guarda la disposición de paneles aparte de los datos de la aplicación. Usa identificadores duraderos de pestaña que admitan serialización y deserialización con Serde. Se conservan el árbol de divisiones, los tamaños, los ID de panel, el orden y las pestañas activas.

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Carga primero un valor temporal antes de sustituir el espacio activo. `load_layout` comprueba versión, árbol, proporciones, identificadores e índices activos. La nueva sesión empieza sin arrastres pendientes.

Para compartir pestañas entre ventanas nativas, crea un `DockWindows<T>` e inserta una disposición por ventana con una clave `u64` única. Compártelo entre las clausuras y llama a `show(ui, key, ui.viewport(), render)` en cada una. El anfitrión proporciona el origen físico del área cliente y la escala. Al soltar se tienen en cuenta la rotación, escala y recortes de cada panel, incluso entre pantallas con distintos DPI. La transferencia despierta ambas vistas. Mover la última pestaña cierra la ventana vacía. Retira las ventanas cerradas con `remove(key)`. Si el compositor oculta las posiciones globales, solo se puede arrastrar en la ventana local. Consulta el [ejemplo de dos ventanas](demos.md#acoplar-pestañas-entre-dos-ventanas) y las [pruebas con varias ventanas](../../crates/zest-extras/tests/windows.rs).

## Tablas editables y fechas

`DataGrid` guarda celdas de texto. Las ediciones, la ordenación, el filtrado y el movimiento de columnas conservan los índices originales. Intro guarda la celda, Esc cancela y salir de la celda confirma la edición. `visible_rows` devuelve los índices originales en el orden mostrado. La tabla solo construye las filas visibles.

```rust
use zest::{extras::{Column, DataGrid, Date, DatePicker, Plot}, prelude::*};

let mut grid = DataGrid::new("Orders", [Column::new("Stock").sortable(), Column::new("Run")]);
grid.push(["Linen", "120"]);
grid.push(["Hemp", "80"]);
let mut picker = DatePicker::new(Date::from_ymd_opt(2026, 12, 1).unwrap()).range();
let mut plot = Plot::new(vec![120., 80.]).bars();
let mut ctx = Context::new();
ctx.frame(FrameInput::new(720., 850.), |ui| {
    grid.show(ui, "orders", 220.);
    if picker.show(ui, "ship") && let Some((start, end)) = picker.selection() {
        ui.label(format!("{start} to {end}"));
    }
    plot.show(ui, "Copies", 120.);
})?;
# Ok::<(), UiError>(())
```

Omite `.range()` para elegir un solo día y `.bars()` para dibujar un gráfico de líneas. Elige una muestra con el puntero o las flechas y lee `plot.selection()`. Los valores no finitos dejan huecos que las flechas omiten.

## Inspeccionar datos y editar código

La característica `widgets` incluye `Inspect` y `CodeEditor`. Los controles derivados usan los nombres de campo como claves estables. Cambia la etiqueta con `#[inspect(name = "...")]` o excluye campos con `#[inspect(skip)]`. Hay implementaciones para booleanos, números, colores, cadenas y búferes de texto. Los campos de cadena mantienen la selección y el historial de deshacer mientras se muestran. Las estructuras anidadas pueden implementar o derivar el mismo trait.

```rust
use zest::prelude::*;

#[derive(Inspect)]
struct Material {
    color: Color,
    #[inspect(name = "Surface roughness")]
    roughness: f32,
    enabled: bool,
}

fn properties(ui: &mut Ui<'_>, material: &mut Material, source: &mut TextBuffer) {
    if ui.inspect(material) {
        ui.request_repaint();
    }
    ui.add(CodeEditor::new(source).height(280.).completions(["Color", "Material"]));
}
```

El editor muestra números de línea y resaltado de sintaxis de Rust. Las sugerencias por prefijo proceden de palabras clave, nombres del documento y símbolos de la aplicación. Usa el búfer de texto normal para editar y deshacer.

## Texto enriquecido, notificaciones y arrastrar y soltar

```rust
use std::time::Duration;
use zest::{extras::{DragDrop, RichText, Toast}, prelude::*};

fn view(ui: &mut Ui<'_>, drag: &mut DragDrop<u32, u32>, toast: &mut Toast) {
    let source = ui.button("Invoice 42");
    drag.source(&source, || 42);
    let target = ui.button("Archive");
    drag.target(ui, &target, 1);
    if let Some((folder, item)) = drag.finish(ui) {
        toast.push(format!("Moved {item} to folder {folder}"), Duration::from_secs(3));
    }
    let help = RichText::new()
        .styled("Tip ", Font::new(14., 600), ui.theme().colors.accent)
        .text("Drag an invoice or ").link("open help", "help");
    if help.show(ui, "tip") == Some("help") {
        toast.push("Drop on Archive to move an invoice", Duration::from_secs(4));
    }
    toast.show(ui, "notifications");
}
```

Mantén el estado del arrastre y la cola de avisos entre fotogramas. Registra destinos y orígenes en cualquier orden y llama una vez a `finish`. Esc cancela el arrastre. Los enlaces de texto enriquecido devuelven su destino a la aplicación. Los avisos temporales se muestran en la ventana. Para solicitar una notificación del sistema usa los [servicios de escritorio](widgets.md#decoración-de-ventanas-y-servicios-de-escritorio).

La característica opcional `dialogs` vuelve a exportar `zest::extras::FileDialog` y `AsyncFileDialog` en Windows, macOS y Linux. Por ejemplo, llama a `FileDialog::new().pick_folder()` al pulsar un botón. Al cancelar se devuelve `None`. El [ejemplo de Studio](../../demos/gallery/examples/studio.rs) usa filtros de archivo y acciones explícitas para abrir y guardar.
