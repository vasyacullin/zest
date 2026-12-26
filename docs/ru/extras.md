# Компоненты редактора Zest, таблицы и стыковка панелей

[Zest](README.md) · [Документация](index.md) · [English](../extras.md) · **Русский** · [简体中文](../zh-CN/extras.md) · [Español](../es/extras.md) · [日本語](../ja/extras.md) · [Português (Brasil)](../pt-BR/extras.md)

**На этой странице** · [Одно действие для кнопок, сочетаний клавиш и поиска](#одно-действие-для-кнопок-сочетаний-клавиш-и-поиска) · [Отмена и повтор действий](#отмена-и-повтор-действий) · [Виртуальные таблицы и деревья](#виртуальные-таблицы-и-деревья) · [Разделение и стыковка панелей](#разделение-и-стыковка-панелей) · [Редактируемые таблицы и даты](#редактируемые-таблицы-и-даты) · [Инспектор данных и редактор кода](#инспектор-данных-и-редактор-кода) · [Форматированный текст, уведомления и перетаскивание](#форматированный-текст-уведомления-и-перетаскивание)

Включите `extras` в основном пакете `zest`. Эта функция включает `widgets` и работает в тестах без окна. Для системных окон добавьте `desktop`. Храните контроллер в той же структуре приложения, которая владеет отображаемыми данными.

## Одно действие для кнопок, сочетаний клавиш и поиска

Команда хранит типизированное действие, подпись, необязательное сочетание клавиш, ключевые слова и роль фокуса. Реестр отклоняет дубликаты действий и сочетания с пересекающимися областями действия. `set_enabled` одновременно меняет доступность команды для клавиатуры, кнопки, меню и палитры.

> **Как копировать примеры на Rust.** Строки с префиксом `# ` (решётка и пробел) нужны тестам rustdoc. В свою функцию перенесите основную логику и сохраните свою обработку ошибок. Атрибуты Rust вроде `#[derive(...)]` оставьте без изменений.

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

Передайте в `Command::menu_item` идентификатор исходного владельца. Так команда, зависящая от фокуса, останется доступна при переходе фокуса в меню. См. [меню области просмотра в Material Lab](../../demos/workbench/src/app.rs).

Палитра помнит, где был фокус до перехода в поле поиска. Команды отключённых или удалённых элементов становятся недоступны. Выбирайте стрелками вверх и вниз или Page Up и Page Down. Enter запускает команду, Escape или щелчок снаружи закрывает палитру. Вызывайте `show` в каждом кадре.

## Отмена и повтор действий

Для подготовленной правки используйте `History::execute`. При перетаскивании можно обновлять данные сразу и один раз вызвать `record` при отпускании. Оба метода транзакции должны сохранять входные данные при ошибке. Неудачный шаг остаётся на исходном стеке. Запись новой правки удаляет прежнюю ветку повтора.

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

## Виртуальные таблицы и деревья

Таблица получает функцию преобразования индекса в ключ и создаёт ячейки только для смонтированных строк. Строковые представления ключей должны оставаться уникальными после сортировки. Заголовок закреплён. Запрос сортировки сообщает столбец и направление. Приложение может перестроить индекс или запросить новую страницу. Выделение остаётся привязано к ключу. Вложенные элементы ячейки могут обрабатывать ввод сами.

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

Дерево задаётся в прямом порядке обхода, глубина корней равна нулю. Отсутствующий родитель или повторяющийся ключ вызывает ошибку проверки. `replace` проверяет структуру до публикации. `reveal` раскрывает предков, выбирает узел по ключу и прокручивает до него. Второй аргумент определяет, переносить ли фокус клавиатуры.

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

## Разделение и стыковка панелей

`SplitPane::new(Axis::Row, 0.3)` делит область слева направо и отводит 30% первой части. `Axis::Column` делит её сверху вниз. Обработчик `show` получает `Side` и фактический логический размер. Задайте `min_lengths`, чтобы оставить достаточно места для содержимого. Перетаскивайте разделитель или двигайте его стрелками. Двойной щелчок возвращает исходный размер.

`Dock` управляет разделителями и группами вкладок в окне. Назначьте каждой вкладке уникальный стабильный ID. Его строковое представление служит подписью. Обработчик выполняется только для активной вкладки каждой панели. Данные, которые должны сохраниться, храните за пределами обработчика.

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

Перетащите вкладку на полосу вкладок для вставки, в центр для объединения или к краю для разделения панели. Escape отменяет перенос. Из кода используйте `select`, `move_tab`, `split_tab` или `close`. При удалении последней вкладки панели пустая ветвь сворачивается. В рабочем пространстве должна остаться хотя бы одна вкладка.

В [Material Lab](../../demos/workbench/src/app.rs) эти компоненты работают вместе с интерактивным превью на GPU, моделью данных и палитрой команд с клавиатурным управлением.

### Сохранение рабочего пространства

Храните расположение панелей отдельно от данных приложения. Выберите постоянные идентификаторы вкладок с сериализацией и десериализацией через Serde. Раскладка хранит дерево разбиений, размеры, ID панелей, порядок вкладок и активные элементы.

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Перед заменой рабочего пространства загрузите настройки во временное значение. `load_layout` проверит версию, дерево, пропорции, идентификаторы и активные индексы. Незавершённое перетаскивание в новый сеанс не переходит.

Для переноса вкладок между окнами создайте `DockWindows<T>` и добавьте в него по одному контейнеру на окно с уникальным ключом `u64`. Передайте его в замыкания окон и в каждом вызовите `show(ui, key, ui.viewport(), render)`. Хост сообщает начало клиентской области в физических координатах и масштаб. При переносе учитываются поворот, масштаб и отсечение каждой панели, в том числе на экранах с разным DPI. Перенос пробуждает оба представления. Перенос последней вкладки закрывает пустое окно. Удаляйте закрытые окна через `remove(key)`. Если композитор скрывает глобальные координаты, перетаскивание работает только внутри окна. См. [пример с двумя окнами](demos.md#стыковка-вкладок-в-двух-окнах) и [многооконные тесты](../../crates/zest-extras/tests/windows.rs).

## Редактируемые таблицы и даты

`DataGrid` хранит ячейки со строками. Правки, сортировка, фильтрация и перемещение столбца сохраняют исходные индексы. Enter сохраняет ячейку, Escape отменяет изменение, уход из ячейки подтверждает правку. `visible_rows` возвращает исходные индексы в порядке показа. Таблица создаёт только видимые строки.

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

Уберите `.range()` для выбора одного дня. Без `.bars()` график станет линейным. Выберите точку указателем или стрелками и прочитайте `plot.selection()`. Неконечные значения образуют разрывы, которые стрелки пропускают.

## Инспектор данных и редактор кода

С функцией `widgets` доступны `Inspect` и `CodeEditor`. Сгенерированные элементы используют имена полей как стабильные ключи. Измените подпись через `#[inspect(name = "...")]` или скройте поле через `#[inspect(skip)]`. Есть реализации для логических значений, чисел, цветов, строк и текстовых буферов. Пока строковое поле отображается, сохраняются выделение и история отмены. Вложенные структуры могут реализовать тот же трейт вручную или через derive.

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

Редактор показывает номера строк и подсвечивает синтаксис Rust. Варианты дополнения по префиксу берутся из ключевых слов, имён в документе и переданных приложением символов. Для редактирования и отмены служит обычный текстовый буфер.

## Форматированный текст, уведомления и перетаскивание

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

Храните состояние перетаскивания и очередь уведомлений между кадрами. Регистрируйте цели и источники в любом порядке, затем один раз вызовите `finish`. Escape отменяет перенос. Ссылки в тексте возвращают адрес для обработки в приложении. Всплывающие сообщения остаются в окне. Для системных уведомлений используйте [службы рабочего стола](widgets.md#оформление-окон-и-системные-службы).

На Windows, macOS и Linux функция `dialogs` экспортирует `zest::extras::FileDialog` и `AsyncFileDialog`. Например, после нажатия кнопки вызовите `FileDialog::new().pick_folder()`. При отмене возвращается `None`. В [примере Studio](../../demos/gallery/examples/studio.rs) есть фильтры файлов и отдельные действия открытия и сохранения.
