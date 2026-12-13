# Первое приложение на Zest

## Попробовать библиотеку

Из корня репозитория с Rust 1.95 или новее запустите одно из приложений.

| Команда | Что попробовать |
| --- | --- |
| `cargo run -p zest-gallery --locked` | Откройте **Colors**, измените цвет заката и нажмите **Source**, чтобы посмотреть код этой страницы. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | В **Editions** измените ячейку, в **Source** проверьте автодополнение, в **Appearance** настройте тему и сохраните её в JSON. |
| `cargo run -p zest-workbench --locked` | Покрутите модель в **Viewport**, измените материал, перетащите вкладку к краю соседней панели. |
| `cargo run -p zest-adaptive --locked` | Создайте запись в дневнике и измените ширину окна. При ширине меньше 780 логических пикселей список и карточка открываются по отдельности. |

В галерее Ctrl+K открывает команды, Ctrl+Shift+T — редактор темы, а Ctrl+Shift+I
— инспектор виджетов. На macOS вместо Ctrl используйте Command. Изменения
в дневнике хранятся до завершения процесса.

В любом окне стандартного хоста Zest нажмите **F12**, чтобы открыть
[инспектор](devtools.md). Включите выбор мышью и щёлкните по виджету.
Для проверки в браузере есть [пример WebGPU](../demos/webgpu).

### Системное оформление

По умолчанию Zest сохраняет тему приложения. Чтобы использовать цвета,
шрифты и размеры элементов управления платформы, включите опцию у окна.
Если системный шрифт недоступен, Zest использует встроенные шрифты.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Заметки").with_native_theme(true);
    run_with(options, Context::new(), |ui| {
        ui.heading("Заметки");
        if ui.button("Закрыть").clicked() {
            ui.close();
        }
    })
}
```

Studio включает эту опцию при запуске. Добавьте `-- --classic`, чтобы
сравнить с базовой темой Zest. Подробности есть в [руководстве](themes.md).

### Запуск в Windows

Для запуска двойным щелчком в Проводнике Windows можно собрать три основных
демо без консольного окна. Файлы `.exe` появятся в `target/release` при
стандартных настройках Cargo.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## Создать своё окно

Выполните `cargo new hello-zest` и перейдите в каталог `hello-zest`.
В раздел `[dependencies]` файла `Cargo.toml` добавьте
[`zest-ui` с crates.io](https://crates.io/crates/zest-ui).

```toml
zest = { package = "zest-ui", version = "0.2.0", features = ["desktop"] }
```

Для разработки с локальной копией репозитория рядом с `hello-zest`
используйте вместо этого путь к библиотеке.

```toml
zest = { path = "../zest", features = ["desktop"] }
```

Замените содержимое `src/main.rs` следующим кодом.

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
проходе отрисовки. Пример есть в [руководстве по интеграции](widgets.md#embed-in-a-wgpu-application)
и [проверке на GPU](../demos/gallery/src/gpu_checks.rs).

Шейдеры интерфейса находятся в [модулях WESL](../crates/zest-gpu/src/shaders).
Связанные модули собираются в WGSL в каталоге Cargo `OUT_DIR`. Для
собственного прохода посмотрите [шейдер материала](../demos/workbench/src/shaders)
и [код создания конвейера](../demos/workbench/src/gpu.rs).

## Справочники

- [Виджеты, анимация, ввод и виртуальные списки](widgets.md)
- [Темы и автоматическое обновление из JSON](themes.md)
- [Векторная графика и преобразования](paths.md)
- [Команды, история правок, таблицы и панели](extras.md)
- [Измерение производительности](performance.md)
- [Доступность на компьютере](accessibility.md)
- [Android](android.md) и [экспериментальная поддержка iOS](ios.md)
