# Первое приложение на Zest

[Zest](ru/README.md) · [Документация](ru/index.md) · [English](quickstart.md) · **Русский** · [简体中文](zh-CN/quickstart.md) · [Español](es/quickstart.md) · [日本語](ja/quickstart.md) · [Português (Brasil)](pt-BR/quickstart.md)

**На этой странице** · [Попробовать библиотеку](#попробовать-библиотеку) · [Создать своё окно](#создать-своё-окно) · [Проверить сценарий без окна](#проверить-сценарий-без-окна) · [Встроить в существующий рендерер](#встроить-в-существующий-рендерер) · [Справочники](#справочники)

## Попробовать библиотеку

[Metal на Intel Mac](#metal-на-intel-mac) · [Инспектор и замеры](#инспектор-и-замеры) · [Многоуровневые меню](#многоуровневые-меню) · [Градиенты](#градиенты) · [Слои и прозрачность](#слои-и-прозрачность) · [Системное оформление](#системное-оформление) · [Запуск в Windows](#запуск-в-windows)

Из корня репозитория с Rust 1.95 или новее запустите одно из приложений.

| Команда | Что попробовать |
| --- | --- |
| `cargo run --example dashboard --features desktop,extras --locked` | Откройте [панель задержек API](../examples/dashboard.rs), поменяйте интервал и сузьте окно, чтобы увидеть перестроение сетки. |
| `cargo run -p zest-gallery --locked` | Откройте **Colors**, измените цвет заката и нажмите **Source**, чтобы посмотреть код этой страницы. |
| `cargo run -p zest-gallery --example settings --locked` | В настройках Zest выберите [светлую](settings-light.png) или [тёмную](settings-dark.png) тему, цвет акцента и размер элементов. |
| `cargo run -p zest-gallery --locked -- --page menus` | Откройте [многоуровневое меню](menus.png) и измените рисунок через верхнюю строку или боковой список. |
| `cargo run -p zest-gallery --locked -- --page gradients` | Настройте [градиент](gradients.png) и нажмите **Copy Rust**, чтобы скопировать код заливки. |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | Откройте [редактор слоёв](layers.png), выберите **Boats** и уменьшите непрозрачность парусников. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | В **Editions** измените ячейку, в **Source** проверьте автодополнение, в **Appearance** настройте тему и сохраните её в JSON. |
| `cargo run -p zest-workbench --locked` | Покрутите модель в **Viewport**, измените материал, перетащите вкладку к краю соседней панели. |
| `cargo run -p zest-adaptive --locked` | Создайте запись в дневнике и измените ширину окна. При ширине меньше 780 логических пикселей список и карточка открываются по отдельности. |

В галерее Ctrl+K открывает команды, Ctrl+Shift+T — редактор темы, а Ctrl+Shift+I
— инспектор виджетов. На macOS вместо Ctrl используйте Command. Изменения
в дневнике хранятся до завершения процесса.

### Metal на Intel Mac

На некоторых Intel Mac с macOS 15 создание устройства Metal завершается
ошибкой `Parent device is lost`. Если в журнале `wgpu` есть сообщение
`invalid value 'metal3.2'`, запустите галерею из корня репозитория
с помощью Python 3.

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

[Скрипт](../tools/metal31.py) выбирает Metal Shading Language 3.1 для
Intel Mac с macOS 15 в локальной копии `wgpu-hal 30.0.1` внутри `target`.
Подмена действует только для этой команды Cargo. На Radeon R9 M370X
галерея запускается, но 3D-превью Workbench может вызвать сброс GPU.
На Intel Iris Pro возможна отдельная ошибка компилятора Metal.

### Инспектор и замеры

В любом окне стандартного хоста Zest нажмите **F12**, чтобы открыть
[инспектор](ru/devtools.md). Включите выбор мышью и щёлкните по виджету.
Для проверки в браузере есть [пример WebGPU](ru/webgpu.md).

В [таблице замеров](ru/README.md#замеры-времени-кадра-на-cpu) можно сравнить Zest,
GPUI, gpui-fast и dear-imgui-rs на пяти одинаковых сценах. Время подготовки
кадра на CPU указано в микросекундах. [Методика и команды](ru/benchmarks.md)
помогут повторить тест на своём компьютере.

### Многоуровневые меню

Откройте **Menus** по Ctrl+M. В верхней строке выберите **Design → Petals →
Count → 8 petals**. В вертикальном меню выберите **Palette → Cool → Tide**.
Команды также доступны по правому клику на рисунке.

Используйте `ui.menu_bar` для горизонтальной строки, `ui.vertical_menu` для
вертикального списка. Оба принимают одно и то же дерево `MenuItem`.
Вложенные ветки также работают в `ui.menu_button` и `ui.context_menu`.

```rust
use zest::prelude::*;

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("Файл", [
            MenuItem::submenu("Экспорт", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Сохранить", "save").hint("Ctrl+S"),
        ]),
        MenuItem::new("Справка", "help"),
    ]
}

fn menus(ui: &mut Ui<'_>) -> Option<&'static str> {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(200.), |ui| ui.vertical_menu(commands()));
    top.or(side)
}
```

Нажмите F10, чтобы перейти в верхнее меню. Переключайтесь стрелками
влево и вправо. В [боковом меню](menus-vertical.png) используйте стрелки
вверх и вниз. Enter или пробел открывает ветку либо выбирает команду.
Стрелка вправо открывает следующий уровень. Escape возвращает на один
уровень. На [узком экране](menus-touch.png) для возврата можно нажать
на стрелку у названия родителя.
`.checked(true)` показывает галочку. `.hint("Ctrl+S")` выводит подсказку,
а само сочетание назначается через `Shortcut`.

Если приложение рисует интерфейс в своём проходе wgpu, используйте
[меню `zest-immediate`](ru/reference.md#выбор-api-для-меню). Внутри
`ui.menu_bar` и `ui.vertical_menu` можно вкладывать вызовы `ui.menu`
и обрабатывать выбор через `ui.menu_item`.

[Исходный код Gallery](../demos/gallery/src/menus.rs) и
[проверка меню без окна](ru/widgets.md#вложенные-меню).

### Градиенты

В галерее нажмите **Ctrl+9**.
Перетащите маркер или выберите его и коснитесь нового места на шкале.
Щелчок с Shift добавляет точку с цветом под курсором. Клавиши Page Up и
Page Down переключают точки, стрелки сдвигают их на 1%, а с Shift — на 10%.
Отключите **Layers**, чтобы увидеть заливку без кругов поверх неё.

Кнопка **Copy Rust** копирует объявление `let fill = …`. Чтобы применить
заливку к панели, вставьте его в обработчик окна перед `ui.gradient_panel`.
Например, так можно задать линейный градиент с тремя цветами.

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

В [примере с GradientEditor](ru/widgets.md#редактирование-градиентов) показано, как
добавить в своё приложение шкалу и редактор цвета выбранной точки.

### Слои и прозрачность

Нажмите **Ctrl+0** в галерее. Выберите **Scene** для всего пейзажа или
**Sky**, **Peaks**, **Boats** для отдельной группы фигур. Измените
непрозрачность, насыщенность, яркость и контраст. Переключатель
**Original** показывает исходный вид, сохраняя ваши настройки. Кнопка
**Copy Rust** копирует параметры выбранного слоя.

Чтобы приглушить панель с текстом и кнопками, примените эффект к группе.
Перекрывающиеся элементы сначала рисуются вместе. Затем Zest накладывает
готовое изображение с указанной непрозрачностью.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let layer = Layer::opacity(0.7).saturation(0.3);
    let panel = Panel::column().padding(16.).background(Color::rgb(0x31498a));
    ui.layer_panel(panel, layer, |ui| {
        ui.add(Label::new("Предпросмотр").color(Color::WHITE));
    });
}
```

Для существующего виджета используйте `ui.set_layer(&response.id, layer)`.
Внутри холста доступны `p.with_layer(layer, |p| …)` и
`p.with_opacity(0.5, |p| …)`. Непрозрачность задаётся от 0 до 1. Даже при
нуле виджеты сохраняют место, фокус и обработку ввода. Чтобы отключить
управление, оберните их в `ui.enabled(false, |ui| …)`.

### Системное оформление

По умолчанию Zest сохраняет тему приложения. Чтобы использовать цвета,
шрифты и размеры элементов управления платформы, включите опцию у окна. В пакете с crates.io версии 0.3.0 используйте
`.with_native_theme(true)`. В примере ниже показан новый API локальной сборки.
Если системный шрифт недоступен, Zest использует встроенные шрифты.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Заметки").with_platform_style(PlatformStyle::Native);
    run_with(options, Context::new(), |ui| {
        ui.heading("Заметки");
        if ui.button("Закрыть").clicked() {
            ui.close();
        }
    })
}
```

На macOS окно использует системную рамку. Zest получает от AppKit цвета,
размер шрифта и параметры доступности, а виджеты рисует на GPU. Для
предпросмотра на любой платформе задайте `ctx.theme = Theme::macos(false)`
для светлого оформления или `Theme::macos(true)` для тёмного.

В [примере настроек](../demos/gallery/examples/settings.rs) нажмите ⌘F,
введите «шрифт» и нажмите Enter. Сочетания ⌘1–⌘5 открывают разделы.
Изменения действуют только в окне примера до его закрытия.

Метод `.with_native_theme(true)` по-прежнему включает системное оформление.
Studio включает системное оформление при запуске. На macOS оно сохраняет
системную строку заголовка и кнопки окна. Добавьте `-- --classic`, чтобы
сравнить с базовой темой и заголовком Zest. Подробности есть в [руководстве](ru/themes.md).

### Запуск в Windows

Для запуска двойным щелчком в Проводнике Windows можно собрать три основных
демо без консольного окна. Файлы `.exe` появятся в `target/release` при
стандартных настройках Cargo.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## Создать своё окно

Вне репозитория выполните `cargo new hello-zest` и перейдите в каталог `hello-zest`.
В раздел `[dependencies]` файла `Cargo.toml` добавьте
[`zest-ui` с crates.io](https://crates.io/crates/zest-ui).

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Для разработки с локальной копией репозитория рядом с `hello-zest`
используйте вместо этого путь к библиотеке.

```toml
zest = { path = "../zest", features = ["desktop"] }
```

Замените содержимое `src/main.rs` следующим кодом. Если меняете язык
надписей, проверьте [поддержку символов](ru/fonts.md). Используйте
`Context::with_fonts(&[font_bytes, fallback_bytes])` и `run_with` для своих шрифтов.

```rust
use zest::prelude::*;

#[derive(Default)]
struct Form {
    name: TextBuffer,
    greeting: String,
}

impl Form {
    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Знакомство");
        let field = ui.add(
            TextEdit::new(&mut self.name)
                .named("Имя")
                .placeholder("Как вас зовут?"),
        );
        let name = self.name.text().trim();
        let greet = ui.add_enabled(!name.is_empty(), Button::new("Поздороваться").primary());
        if !name.is_empty() && (field.submitted() || greet.clicked()) {
            self.greeting = format!("Привет, {name}!");
        }
        ui.label(&self.greeting);
    }
}

fn main() -> zest::desktop::Result {
    let mut form = Form::default();
    run("Моё приложение", move |ui| form.show(ui))
}
```

Выполните `cargo run`. Введите имя и нажмите Enter или кнопку. Пока поле
пустое, кнопка недоступна. Данные живут в `Form` между кадрами. Zest
сохраняет состояние виджетов, фокус, прокрутку и результаты раскладки.
Для строк, которые можно переставлять или фильтровать, передавайте
стабильный ключ через `ui.add_keyed` или `ui.push_id`.

## Проверить сценарий без окна

В конец того же файла добавьте тест и запустите `cargo test`. Проверка
использует те же элементы управления и работает без графического устройства.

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
    app.find(Query::new().named("Имя"))?.type_text("Лена")?;
    app.find_visible(Query::new().named("Поздороваться"))?.tap()?;
    assert_eq!(app.state.greeting, "Привет, Лена!");
    Ok(())
}
```

## Встроить в существующий рендерер

Подключите `features = ["widgets", "gpu"]` и используйте
`zest::gpu::wgpu`. Создайте `Renderer::from_device` с устройством,
очередью и форматом вашего цветового буфера. Передайте его в
`FrameRenderer::new`. Соберите кадр через `Context::frame`, вызовите
`FrameRenderer::bundle` и выполните полученный `RenderBundle` в своём
проходе отрисовки. Пример есть в [руководстве по интеграции](ru/widgets.md#встраивание-в-приложение-на-wgpu)
и [проверке на GPU](../demos/gallery/src/gpu_checks.rs).

Если текстура внутри слоя меняется каждый кадр, один раз вызовите
`FrameRenderer::prepare_bundle`. Затем в каждом кадре вызовите
`prepared.encode(&mut encoder)` после обновления текстуры, до открытия
основного прохода. Внутри прохода выполните возвращённый пакет команд
через `pass.execute_bundles([bundle])`. В варианте с `FrameRenderer::bundle`
содержимое слоёв фиксируется при записи.

Во встраиваемом модуле `zest-immediate` методы `with_layer` и
`with_opacity` есть у `Ui` и `DrawListMut`. Эффект действует на команды
выбранного списка. Для обновляемых текстур в составе группы доступен
`WgpuRenderer::prepare_draw_data`.

Шейдеры интерфейса находятся в [модулях WESL](../crates/zest-gpu/src/shaders).
Связанные модули собираются в WGSL в каталоге Cargo `OUT_DIR`. Для
собственного прохода посмотрите [шейдер материала](../demos/workbench/src/shaders)
и [код создания конвейера](../demos/workbench/src/gpu.rs).

## Справочники

- [Виджеты, анимация, ввод и виртуальные списки](ru/widgets.md)
- [Темы и автоматическое обновление из JSON](ru/themes.md)
- [Векторная графика и преобразования](ru/paths.md)
- [Команды, история правок, таблицы и панели](ru/extras.md)
- [Измерение производительности](ru/performance.md)
- [Доступность на компьютере](ru/accessibility.md)
- [Android](ru/android.md) и [экспериментальная поддержка iOS](ru/ios.md)
