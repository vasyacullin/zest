# Запуск Zest на Android

[Zest](README.md) · [Документация](index.md) · [English](../android.md) · **Русский** · [简体中文](../zh-CN/android.md) · [Español](../es/android.md) · [日本語](../ja/android.md) · [Português (Brasil)](../pt-BR/android.md)

**На этой странице** · [Сборка примера](#сборка-примера) · [Использование хоста в своём приложении](#использование-хоста-в-своём-приложении) · [Повторная проверка на эмуляторе](#повторная-проверка-на-эмуляторе)

[Точка входа Android](../../demos/android/src/lib.rs) запускает тот же [дневник](../../demos/adaptive/src/app.rs), что и настольное демо. Заметки хранятся в памяти. Разрешения на доступ к сети и хранилищу не требуются.

<img src="../android.png" width="300" alt="Дневник с иллюстрациями, поиском, фильтрами, заметками и кнопкой создания записи на Android 15">

## Сборка примера

Установите Rust 1.95 или новее, JDK, Android SDK Platform 35, Build Tools 35, platform-tools и Android NDK. В `ANDROID_HOME` укажите каталог SDK, в `ANDROID_NDK_ROOT` — выбранный каталог NDK. Добавьте `adb` в `PATH`. Из корня репозитория можно собрать вариант с системным вводом и поддержкой доступности или стандартной NativeActivity.

### Системный редактор и TalkBack

В Windows задайте в `JAVA_HOME` путь к JDK. [Скрипт сборки отладочного пакета](../../demos/android/build-native.ps1) использует `cargo-ndk`, SDK Build Tools 35.0.0 и локальный ключ отладочной подписи. Выберите эмулятор в `adb devices` и подставьте его серийный номер вместо примера.

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

Для телефона выберите `-Abi arm64-v8a` и используйте выведенный путь к APK. Оба способа сборки дают один ID приложения, но разные ключи отладки. Используйте чистое тестовое устройство или подпишите обе сборки одним ключом.

При собственной сборке включите [ZestActivity.java](../../crates/zest-platform/android/org/zestui/ZestActivity.java) в приложение Android и зарегистрируйте `org.zestui.ZestActivity`, как в [манифесте](../../demos/android/AndroidManifest.xml). При оптимизации кода сохраните имя класса и методы `zestPublish`, `zestPoll` и `zestSystemBars`. Имя системной библиотеки должно соответствовать цели `cdylib`. Сохраните `uiMode` и `fontScale` в `android:configChanges`, чтобы текущая Activity получала изменения оформления. Системная тема читает оба параметра из ресурсов Android без пересоздания редактора.

Поле в фокусе использует настоящий `EditText`. IME управляет набираемыми фрагментами, маркерами выделения, лупой и системным меню редактирования. Перед обновлением буфера Zest позиции UTF-16 проверяются и переводятся в байтовые смещения UTF-8. Адаптер отображает видимые семантические узлы в элементы Android для TalkBack. Укажите имена и семантические значения собственных элементов. Модальное окно ограничивает доступное дерево. У действия есть идентификатор цели, поэтому запоздалый запрос не изменит новый элемент с тем же ключом.

Для ручной проверки выберите поле поиска, введите слово на экранной клавиатуре, выделите долгим нажатием, вырежьте и вставьте. Проверьте обновление списка. С `-NativeTheme` введите текст в поиск, увеличьте системный шрифт, включите тёмную тему и поверните эмулятор, пока открыта клавиатура. Продолжите ввод и верните прежние настройки. Поле должно сохранить фокус и текст, а панель подробностей — следовать оформлению в обеих ориентациях.

С включённым TalkBack пройдите по кнопкам фильтров, активируйте одну и снова проверьте список. Команда `adb shell uiautomator dump` позволяет изучить системные узлы независимо от озвучивания.

Для [инструментального теста](../../demos/android/tests/TestJournal.java) сначала установите отладочный APK с системным редактором. Команды запустят новый процесс дневника в отдельном тестовом эмуляторе. Тест проверяет прокрутку, включение фильтра, системное редактирование текста и выделение UTF-16, захватывающее эмодзи. Он работает и с включённым TalkBack.

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

При успехе появятся `PASS` и `INSTRUMENTATION_CODE: -1`.

### Стандартная NativeActivity

Для компактного хоста только на Rust используйте [cargo-apk](https://github.com/rust-mobile/cargo-apk). Этот вариант поддерживает базовую работу с клавишами и буфером обмена и обходится без Java-моста.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

При стандартных настройках Cargo отладочный APK находится в `target/debug/apk/zest-journal.apk` относительно корня репозитория. Он содержит библиотеки `arm64-v8a` и `x86_64`, а также [уведомления о шрифтах](../../assets/fonts/licenses) в каталоге `assets`. Для сборки только под эмулятор добавьте `--target x86_64-linux-android`. В [манифесте](../../demos/android/Cargo.toml) минимальная версия API — 26, целевая — 35. Устройству нужен совместимый драйвер Vulkan.

Найдите серийный номер эмулятора через `adb devices`. В примере используется `emulator-5554`.

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

[Скрипт сборки](../../demos/android/build.rs) задаёт выравнивание ELF в 16 КиБ для динамической библиотеки демо, включая сборки с NDK r27. Для другого приложения проверьте выравнивание и ELF, и APK по [руководству Android о размере страниц](https://developer.android.com/guide/practices/page-sizes). Для распространения используйте собственные идентификатор приложения и подпись.

## Использование хоста в своём приложении

В Android-библиотеке `cdylib` подключите `zest` с функцией `android`. Возьмите за основу точку входа `android_main` из примера. Она принимает [AndroidApp из winit](https://docs.rs/winit/0.30.13/winit/platform/android/) и сохраняет глобальную ссылку на Activity для сервисов Java. Небезопасное заимствование указателя остаётся внутри точки входа приложения. Библиотеки используют безопасный Rust. Избегайте второй версии [android-activity](https://docs.rs/android-activity/0.6.1/android_activity/) в зависимостях.

Передайте приложение, Activity, `WindowOptions`, `Context` и замыкание представления в `zest::android::run`. Модель храните в этом замыкании. При приостановке хост освобождает поверхность и ресурсы GPU, а при возобновлении создаёт их заново. Приостановка также [освобождает кэш растеризованного текста](widgets.md#нехватка-памяти). То же происходит по предупреждениям о памяти от winit, если они доступны. Начиная с [Android API 34](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29) NativeActivity больше не получает `onLowMemory`. Хост освобождает фоновые поверхности и кэши независимо от этого вызова. При перезапуске процесса данные в памяти теряются. Долговременное хранение организуйте в приложении.

- [Отступы окна](https://developer.android.com/develop/ui/views/layout/edge-to-edge) оставляют место для системных панелей, вырезов и экранной клавиатуры. Выбирайте раскладку по `ui.viewport()`, а положение в координатах окна по `ui.content_rect()`. Хост проверяет, не скрылась ли клавиатура по кнопке «Назад», и не перерисовывает окно, если отступы прежние.
- При фокусе поле запрашивает экранную клавиатуру. [Системный редактор](#системный-редактор-и-talkback) добавляет к общим функциям касания и буфера обмена системное выделение, IME и TalkBack.
- После скрытия клавиатуры кнопка «Назад» соответствует `ui.escape_pressed()`. Демо закрывает всплывающие окна, спрашивает о несохранённых правках, возвращается к списку или вызывает `ui.minimize()` на корневом экране.

## Повторная проверка на эмуляторе

Через `cargo-ndk` запустите GPU-тесты настольного демо прямо в оболочке Android. Бинарный файл обходится без Activity и установки APK. Он проверяет сенсорную навигацию, повтор кадров и чтение пикселей при масштабе 150% через Vulkan. Команды рассчитаны на отдельный эмулятор x86_64 с API 26 или новее. Подставьте серийный номер своего тестового устройства.

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

Для кросс-проверки только кода Rust выполните `cargo check -p zest-android --target aarch64-linux-android --locked`. Чтобы проверить отрисованный интерфейс в Windows, используйте отдельный разблокированный эмулятор Android 15 x86_64 с навигацией жестами и стандартной светлой клавиатурой. [Тест PowerShell](../../demos/android/emulator-smoke.ps1) перезапускает демо со стандартной NativeActivity, вводит текст в черновик, сворачивает Activity и продолжает редактирование. Он проверяет состояние сохранения, запрос отмены, поворот, кнопку «Назад» и сохранение процесса при возврате. До отправки ввода он проверяет серийный номер и имя AVD. Пример ниже рассчитан на временное устройство `zest_test`. Изменения экрана и клавиатуры сохраняются на нём.

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

Скрипт читает сплошные цвета на снимках экрана в памяти. На телефоне он не запускается. [Тесты без окна](../../demos/adaptive/src/tests.rs) проверяют ту же модель при других размерах независимо от темы устройства.
