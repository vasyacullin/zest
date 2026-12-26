# Публикация Zest

[Zest](README.md) · [Документация](index.md) · [English](../publishing.md) · **Русский** · [简体中文](../zh-CN/publishing.md) · [Español](../es/publishing.md) · [日本語](../ja/publishing.md) · [Português (Brasil)](../pt-BR/publishing.md)

В репозитории Zest разбит на внутренние крейты и демо. Приложения устанавливают `zest-ui` и импортируют его как `zest`. Функция `widgets` подключает соответствующий процедурный макрос `zest-ui-derive`. Оба пакета используют версию рабочего пространства.

## Подготовка релиза

Обновите версию рабочего пространства, файл блокировки зависимостей и примеры установки в [README](README.md), [справочнике](reference.md) и [быстром старте](../quickstart-ru.md). Проверьте все переводы в [указателе документации](index.md). В английском README сохраните заголовки `Run a demo`, `Build an app` и `Platform examples` в этом порядке. По ним скрипт экспорта переносит установку на первое место на crates.io. Выполните `python3 -B benchmarks/test_report.py`, проверьте примеры и зафиксируйте изменения.

Нужны Python 3.11 или новее, Git, rustfmt и свежая стабильная версия Cargo с поддержкой `cargo publish --workspace`. Выберите новый каталог за пределами репозитория. [Скрипт экспорта](../../tools/prepare_release.py) читает выбранный коммит Git, объединяет модули и копирует тесты, документацию, шейдеры, платформенные файлы, шрифты и лицензии. Он один раз компилирует встроенный шейдер, поэтому приложениям компилятор WESL требуется только для своих материалов. Рабочая копия не меняется.

```sh
python tools/prepare_release.py ../zest-export --rev HEAD
cd ../zest-export
cargo test --workspace --all-features --locked
cargo check -p zest-ui --no-default-features --locked
cargo check -p zest-ui --features desktop --locked
cargo publish --registry crates-io --workspace --all-features --locked --dry-run
```

Если проверка не прошла, исправьте исходный код или скрипт, зафиксируйте правку и повторите экспорт в новый каталог. Перед публикацией отправьте проверенный коммит на GitHub. README и документация ссылаются именно на него.

## Публикация обоих пакетов

В каталоге проверенного экспорта запустите Cargo с правами на публикацию обоих крейтов.

```sh
cargo publish --registry crates-io --workspace --all-features --locked
```

Сверьте версии [zest-ui](https://crates.io/crates/zest-ui) и [zest-ui-derive](https://crates.io/crates/zest-ui-derive). В отдельном приложении соберите [пример из README](README.md#создание-приложения) с зависимостью из реестра и попробуйте [вывести Inspect](extras.md#инспектор-данных-и-редактор-кода).
