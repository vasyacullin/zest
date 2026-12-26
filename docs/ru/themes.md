# Темы Zest, системное оформление и редактирование JSON на лету

[Zest](README.md) · [Документация](index.md) · [English](../themes.md) · **Русский** · [简体中文](../zh-CN/themes.md) · [Español](../es/themes.md) · [日本語](../ja/themes.md) · [Português (Brasil)](../pt-BR/themes.md)

**На этой странице** · [Системное оформление](#системное-оформление) · [Формат файла](#формат-файла) · [Автоматическая перезагрузка](#автоматическая-перезагрузка) · [Визуальное редактирование](#визуальное-редактирование)

Функция `theme-files` добавляет импорт и экспорт JSON в `Theme`. Для системного окна подключите `desktop`. Чтобы попробовать редактирование на лету, запустите галерею с [темой Orchard](../../demos/gallery/themes/orchard.json).

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

Сохраните правки в файле при открытой галерее или перетащите в окно локальный JSON. Выберите встроенную схему, чтобы прекратить наблюдение. **Edit** открывает предпросмотр. Выберите цвет акцента или раскройте **Custom color**, чтобы изменить насыщенность, яркость, тон и шестнадцатеричное значение. По яркости акцента редактор подбирает светлый или тёмный текст кнопки. **Copy JSON** копирует всю тему в буфер обмена. Escape отменяет предпросмотр, **Apply** сохраняет изменения в памяти. Исходный файл остаётся без изменений.

## Системное оформление

Для примеров с `PlatformStyle`, `apply_native_theme` и элементами в стиле macOS нужна локальная копия репозитория. В `zest-ui` 0.3.0 с crates.io системное оформление включает `WindowOptions::new("Notes").with_native_theme(true)`.

Системное оформление включается отдельно для каждого окна. По умолчанию тема и шрифты контекста сохраняются. Для настольного приложения откройте окно следующим образом.

> **Как копировать примеры на Rust.** Строки с префиксом `# ` (решётка и пробел) нужны тестам rustdoc. В свою функцию перенесите основную логику и сохраните свою обработку ошибок. Атрибуты Rust вроде `#[derive(...)]` оставьте без изменений.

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

Прежний метод `.with_native_theme(true)` включает ту же настройку. `PlatformStyle::Classic` сохраняет контекст без изменений. Хост считывает оформление при открытии окна и обновляет тему при поддерживаемых изменениях. Zest рисует свои элементы с полученными цветами, шрифтами, отступами и радиусами скругления. В Windows используются UISettings и, если найден, Segoe UI. В macOS цвета и размер шрифта предоставляет AppKit. В Linux хост обращается к настройкам GNOME и fontconfig, если они доступны. Android передаёт масштаб системного шрифта, а начиная с API 31 и системную палитру. В iOS за оформление отвечает UIKit. При отсутствии системного шрифта остаются встроенные запасные шрифты.

Чтобы один раз получить тему без смены шрифтов, вызовите `zest::desktop::native_theme(dark)`. Для загрузки системного шрифта во встроенном или закадровом представлении используйте `zest::desktop::apply_native_theme(&mut ctx, dark)`. Явный стиль кнопки имеет приоритет над настройками компонента по умолчанию. Запустите [Studio](demos.md#studio), чтобы сравнить два режима запуска и попробовать редактор.

[Дневник на Android](android.md) с параметром `-NativeTheme` меняет палитру и значки системных панелей вместе с режимом Android.

<p align="center">
  <img src="../android-native-light.png" width="32%" alt="Дневник в светлой теме Android">
  <img src="../android-native-dark.png" width="32%" alt="Тот же дневник после переключения Android в тёмный режим">
</p>

### Элементы управления macOS

На macOS [пример настроек](demos.md#настройки-macos) использует системную рамку окна, считывает цвета и метрики шрифтов AppKit, настройки повышения контрастности и уменьшения движения. При возвращении фокуса хост проверяет изменения. Zest рисует элементы, обрабатывает ввод, управляет фокусом и деревом доступности. Иерархия представлений SwiftUI для этого не нужна.

На любой платформе используйте `Theme::macos(false)` для светлого предпросмотра или `Theme::macos(true)` для тёмного. Доступны компактные кнопки, переключатели в конце строки, флажки, радиокнопки, ползунки, выпадающие списки и поля ввода. Вызов `theme.with_accent(Color::rgb(0x0069da))` меняет акцент, одновременно обновляя цвета выделения, фокуса и переднего плана.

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

`TextEdit::search` использует обычный редактор и сообщает `submitted()` по Enter. `ui.segmented` сообщает `changed()` при изменении связанного индекса. Если сегмент в фокусе, используйте стрелки влево и вправо, Home или End для смены выбора. Оба виджета работают и с классическими темами.

## Формат файла

В каждом файле требуется `"version": 1`. Пропущенные параметры наследуются от `base`. Выберите `light` (по умолчанию), `dark` или `contrast`. Версия 1 принимает файлы UTF-8 до 64 КиБ. Неизвестное поле или недопустимое значение вызывает ошибку.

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

| Параметр | Значения |
| --- | --- |
| `colors` | Строки sRGB `#RRGGBB` или `#RRGGBBAA`, альфа-канал в конце |
| `body`, `heading`, `caption` | Шрифт с `size` от 1 до 128 логических пикселей и целым `weight` от 1 до 1000 |
| `control_height` | От 1 до 512 логических пикселей |
| `gap` и `radius` | От 0 до 512 логических пикселей |
| `transition_ms` | От 0 до 60 000 мс, ноль отключает переходы |

Цветовые параметры — `background`, `surface`, `raised`, `text`, `muted`, `border`, `control`, `accent`, `on_accent`, `selection`, `focus` и `danger`. Необязательный объект `components` принимает цвета `button_background`, `button_text`, `label_text` и `heading_text` в шестнадцатеричной записи, параметры `button_radius` и `button_padding` от 0 до 512 логических пикселей и `editor_height` от 1 до 512. Задайте `control_style` значение `"macos"` для геометрии и отрисовки macOS со своей палитрой или `"classic"` для вида по умолчанию. В старых файлах используется `"classic"`. Чтобы оставить обычный стиль компонента, пропустите поле. Аналоги в Rust находятся в `Theme::components`.

Проверьте выбранные размеры шрифтов с раскладкой, запасными шрифтами и масштабами вашего приложения.

## Автоматическая перезагрузка

Для однократного чтения вызовите `Theme::read_json(path)`. Для наблюдения за файлом храните `ThemeWatcher` рядом с контекстом. Только наблюдатель запускает рабочий поток. Он читает файл при запуске и каждые 350 мс. Изменение содержимого или ошибка чтения пробуждает представление. Вызовите `poll` на границе кадров, чтобы получить последний результат. Пример подходит для любого хоста.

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

При ошибке разбора или удалении файла наблюдатель оставляет последнюю корректную тему. До первого удачного чтения используется переданный запасной вариант. Удаление наблюдателя останавливает слежение. В [коде галереи](../../demos/gallery/src/theme.rs) при опросе внутри представления вызывается `ui.set_theme`.

## Визуальное редактирование

`ThemeEditor::new(theme)` создаёт черновик в памяти. В редакторе есть выбор цвета, переопределение стилей компонентов и настройка отступов, типографики и длительности переходов. Метод `show` обновляет окно на следующем кадре. Поместите редактор в прокручиваемую панель и сохраняйте его между кадрами.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` создаёт новый файл без перезаписи существующего. `ThemeEditor::open(path, ctx.repaint_signal())` открывает существующий. Оба способа отслеживают внешние изменения. Черновик без правок обновляется автоматически. При изменении обеих версий редактор сохраняет локальный черновик и сообщает о конфликте. В Studio нажмите **Reload**, чтобы отбросить локальные правки, или **Save as**, чтобы сохранить отдельную копию. Ошибка чтения не удаляет черновик. Запись на диск происходит только по явной команде.
