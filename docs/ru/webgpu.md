# Ink study на Zest, WebAssembly и WebGPU

[Zest](README.md) · [Документация](index.md) · [English](../../demos/webgpu/README.md) · **Русский** · [简体中文](../zh-CN/webgpu.md) · [Español](../es/webgpu.md) · [日本語](../ja/webgpu.md) · [Português (Brasil)](../pt-BR/webgpu.md)

[Представление](../../demos/webgpu/src/lib.rs) использует виджеты Zest для выбора цвета, предпросмотра и экспорта CSS. [Браузерный хост](../../demos/webgpu/src/browser.rs) рисует на холсте WebGPU. [Страница](../../demos/webgpu/main.js) передаёт события указателя, касания, клавиатуры и изменения размера. Для системного редактирования она синхронизирует активное поле с элементом ввода HTML.

![Двухцветный отпечаток и настройки чернил в Ink study](../webgpu.png)

## Сборка из корня репозитория

Версия утилиты wasm-bindgen должна совпадать с версией из файла блокировки зависимостей. В Windows выполните команды в PowerShell.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

При нескольких версиях CLI укажите `-Bindgen path\to\wasm-bindgen.exe`. На других платформах со стандартным каталогом сборки Cargo выполните следующие команды.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Откройте [локальное приложение](http://127.0.0.1:8000) в браузере с WebGPU. Чтобы использовать цвета системы, выберите [системную тему](http://127.0.0.1:8000/?theme=system). Она реагирует на смену цветовой схемы и принудительных цветов. Поле ввода использует системный шрифт, а подписи на холсте — встроенные шрифты Zest. Цвета бумаги и чернил при смене темы сохраняются.

Для публикации отдавайте HTML, JS и созданный каталог `pkg` по HTTPS с правильным MIME-типом WebAssembly. Для работы примера требуется WebGPU.

## Регрессионный тест в браузере

После сборки установите Playwright для Python и его Chromium либо укажите в `CHROMIUM` путь к установленному Chromium. Тест запускает временный локальный сервер, проверяет обновление предпросмотра при редактировании, экспорт CSS и сброс настроек. Затем он прокручивает узкое окно с сенсорным вводом. Запись в буфер обмена перехватывается.

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
