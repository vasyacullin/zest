# Ejecutar Zest en Android

[Zest](README.md) · [Documentación](index.md) · [English](../android.md) · [Русский](../ru/android.md) · [简体中文](../zh-CN/android.md) · **Español** · [日本語](../ja/android.md) · [Português (Brasil)](../pt-BR/android.md)

**En esta página** · [Compilar el ejemplo](#compilar-el-ejemplo) · [Reutilizar el anfitrión](#reutilizar-el-anfitrión) · [Repetir las pruebas del emulador](#repetir-las-pruebas-del-emulador)

El [punto de entrada de Android](../../demos/android/src/lib.rs) ejecuta el mismo [diario](../../demos/adaptive/src/app.rs) que la demo de escritorio. Las notas se guardan en memoria. No necesita permisos de red ni de almacenamiento.

<img src="../android.png" width="300" alt="Diario ilustrado en Android 15 con búsqueda, filtros, notas y botón de nueva entrada">

## Compilar el ejemplo

Instala Rust 1.95 o posterior, un JDK, Android SDK Platform 35, Build Tools 35, platform-tools y Android NDK. Asigna a `ANDROID_HOME` el directorio del SDK y a `ANDROID_NDK_ROOT` el del NDK seleccionado. Añade `adb` a `PATH`. Desde la raíz del espacio de trabajo puedes compilar con el puente nativo de texto y accesibilidad o con la NativeActivity estándar.

### Editor nativo y TalkBack

En Windows asigna a `JAVA_HOME` el directorio del JDK. El [script de empaquetado de depuración](../../demos/android/build-native.ps1) usa `cargo-ndk`, SDK Build Tools 35.0.0 y una clave local de firma de depuración. Elige el emulador en `adb devices` y sustituye el número de serie del ejemplo.

```powershell
rustup target add x86_64-linux-android aarch64-linux-android
cargo install cargo-ndk --version 4.1.2 --locked
.\demos\android\build-native.ps1 -Abi x86_64
# Add -NativeTheme to follow Android colors and type scale.
# Select -Abi arm64-v8a for an ARM64 build.
adb -s emulator-5554 install -r target/android-native/x86_64/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/org.zestui.ZestActivity
```

Para un teléfono, elige `-Abi arm64-v8a` y usa la ruta del APK que se imprime. Ambos métodos usan el mismo ID de aplicación, pero claves de depuración distintas. Usa un dispositivo de prueba limpio o firma ambas compilaciones con la misma clave.

Para una compilación propia, incluye [ZestActivity.java](../../crates/zest-platform/android/org/zestui/ZestActivity.java) y registra `org.zestui.ZestActivity` como en el [manifiesto](../../demos/android/AndroidManifest.xml). Si reduces el código, conserva el nombre de la clase y los métodos `zestPublish`, `zestPoll` y `zestSystemBars`. El nombre de la biblioteca nativa debe coincidir con el destino `cdylib`. Mantén `uiMode` y `fontScale` en `android:configChanges` para que la actividad reciba los cambios de apariencia. El tema nativo lee ambos valores de los recursos de Android sin recrear el editor.

El campo enfocado usa un `EditText` real. El IME gestiona la composición, los tiradores de selección, la lupa y el menú de edición del sistema. Antes de cambiar el búfer de Zest, se validan las posiciones UTF-16 y se convierten a bytes UTF-8. El adaptador refleja los nodos semánticos visibles como vistas de Android para TalkBack. Da nombre y valores semánticos a los controles propios. Abrir un modal limita el árbol expuesto. Las acciones llevan la identidad del destino, por lo que una acción demorada no puede editar un sustituto con la misma clave.

Para la prueba manual, enfoca la búsqueda, escribe una palabra con el teclado virtual, mantenla pulsada para seleccionarla, córtala y pégala. Comprueba que la lista se actualiza. Con `-NativeTheme`, escribe en la búsqueda, aumenta la letra del sistema, activa el modo oscuro y gira el emulador con el teclado visible. Sigue escribiendo y restaura los ajustes anteriores. El campo debe mantener el foco y el texto. El panel de detalle debe adaptarse al aspecto en ambas orientaciones.

Con TalkBack activo, explora los botones de filtro, activa uno y comprueba de nuevo la lista. Con `adb shell uiautomator dump` puedes inspeccionar los nodos nativos al margen de la voz.

Para ejecutar la [prueba de instrumentación](../../demos/android/tests/TestJournal.java), instala primero el APK nativo de depuración. Los comandos inician un proceso nuevo del diario en un emulador desechable. La prueba cubre el desplazamiento, la activación de un filtro, la edición nativa y una selección UTF-16 que abarca un emoji. También funciona con TalkBack activo.

```powershell
.\demos\android\build-native.ps1 -TestOnly
adb -s emulator-5554 install -r target/android-native/tests/zest-test.apk
adb -s emulator-5554 shell am instrument -w -r org.zestui.journal.test/org.zestui.TestJournal
```

Si la prueba pasa, imprime `PASS` y `INSTRUMENTATION_CODE: -1`.

### NativeActivity estándar

Para un anfitrión más pequeño escrito solo en Rust, usa [cargo-apk](https://github.com/rust-mobile/cargo-apk). Esta variante admite las funciones básicas de teclado y portapapeles y prescinde del puente Java.

```sh
rustup target add aarch64-linux-android x86_64-linux-android
cargo install cargo-apk --version 0.10.0 --locked
cargo apk build -p zest-android --lib
```

Con el directorio predeterminado de Cargo, el APK de depuración está en `target/debug/apk/zest-journal.apk` desde la raíz del proyecto. Incluye bibliotecas `arm64-v8a` y `x86_64` y los [avisos de las fuentes](../../assets/fonts/licenses) en `assets`. Para compilar solo la biblioteca del emulador añade `--target x86_64-linux-android`. El [manifiesto](../../demos/android/Cargo.toml) establece la API mínima en 26 y la de destino en 35. El dispositivo necesita un controlador Vulkan compatible.

Elige el número de serie del emulador en `adb devices`. Los comandos usan `emulator-5554` como ejemplo.

```sh
adb -s emulator-5554 install -r target/debug/apk/zest-journal.apk
adb -s emulator-5554 shell am start -n org.zestui.journal/android.app.NativeActivity
```

El [script de compilación](../../demos/android/build.rs) fija la alineación ELF de la biblioteca compartida en 16 KiB, también con NDK r27. Al empaquetar otra aplicación, comprueba la alineación de ELF y del APK con la [guía de tamaños de página de Android](https://developer.android.com/guide/practices/page-sizes). Para distribuir, usa tu propio identificador de aplicación y tu configuración de firma.

## Reutilizar el anfitrión

En una `cdylib` de Android, añade una dependencia de `zest` con la característica `android`. Usa el `android_main` del ejemplo como punto de entrada. Recibe el [AndroidApp de winit](https://docs.rs/winit/0.30.13/winit/platform/android/) y conserva una referencia global a la actividad para los servicios Java. El préstamo inseguro del puntero queda dentro del punto de entrada. Las bibliotecas usan Rust seguro. Evita incorporar una segunda versión de [android-activity](https://docs.rs/android-activity/0.6.1/android_activity/).

Pasa la aplicación, la actividad, `WindowOptions`, `Context` y la clausura de la vista a `zest::android::run`. Conserva el modelo en esa clausura. Al suspenderse, el anfitrión libera la superficie y los recursos de GPU y los recrea al reanudar. También [libera los píxeles de texto en caché](widgets.md#presión-de-memoria). Cuando están disponibles, los avisos de memoria de winit activan la misma limpieza. Desde [Android API 34](https://developer.android.com/reference/android/content/ComponentCallbacks#onLowMemory%28%29), NativeActivity ya no recibe `onLowMemory`. El anfitrión libera superficies y cachés en segundo plano sin depender de esa llamada. Al reiniciar el proceso se pierde el modelo en memoria. Guarda los datos persistentes en la aplicación.

- Los [márgenes de ventana](https://developer.android.com/develop/ui/views/layout/edge-to-edge) reservan espacio para barras, recortes y teclado virtual. Usa `ui.viewport()` para elegir la distribución y `ui.content_rect()` para colocar elementos en coordenadas de ventana. El anfitrión comprueba si Atrás ocultó el teclado y evita redibujar cuando los márgenes no varían.
- El campo solicita el teclado del sistema al recibir el foco. El [editor nativo](#editor-nativo-y-talkback) añade selección del sistema, IME y TalkBack al soporte común de tacto y portapapeles.
- Con el teclado oculto, Atrás equivale a `ui.escape_pressed()`. La demo cierra ventanas emergentes, pregunta por cambios pendientes, vuelve a la lista o llama a `ui.minimize()` en la raíz.

## Repetir las pruebas del emulador

Usa `cargo-ndk` para ejecutar las pruebas de GPU de la demo de escritorio en la consola de Android. El binario no incluye actividad ni instala un APK. Comprueba navegación táctil, reproducción de fotogramas y lectura de píxeles al 150 % de escala con Vulkan. Los comandos usan un emulador x86_64 dedicado con API 26 o posterior. Ajusta el número de serie a tu dispositivo de prueba.

```sh
cargo install cargo-ndk --version 4.1.2 --locked
cargo ndk --platform 26 --target x86_64 rustc -p zest-adaptive --bin zest-adaptive --locked -- -C link-arg=-Wl,-z,max-page-size=16384 -C link-arg=-Wl,-z,common-page-size=16384
adb -s emulator-5554 push target/x86_64-linux-android/debug/zest-adaptive /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell chmod 700 /data/local/tmp/zest-adaptive
adb -s emulator-5554 shell /data/local/tmp/zest-adaptive
```

Para comprobar solo la compilación cruzada de Rust ejecuta `cargo check -p zest-android --target aarch64-linux-android --locked`. Para probar la interfaz en Windows, usa un emulador dedicado y desbloqueado de Android 15 x86_64 con gestos y el teclado claro predeterminado. La [prueba de PowerShell](../../demos/android/emulator-smoke.ps1) reinicia la demo NativeActivity estándar, escribe en un borrador, envía la actividad al fondo y reanuda la edición. Comprueba el estado de guardado, el aviso de cancelación, la rotación, Atrás y la continuidad del proceso. Antes de enviar entradas valida el número de serie y el nombre del AVD. El ejemplo usa un AVD desechable llamado `zest_test`. La configuración de pantalla y teclado persiste en ese AVD.

```powershell
adb -s emulator-5554 shell wm size 540x1200
adb -s emulator-5554 shell wm density 210
adb -s emulator-5554 shell wm user-rotation lock 0
adb -s emulator-5554 shell settings put secure show_ime_with_hard_keyboard 1
.\demos\android\emulator-smoke.ps1 -Serial emulator-5554 -AvdName zest_test
```

El script lee colores planos de capturas en memoria. No se ejecuta en teléfonos. Las [pruebas sin ventana](../../demos/adaptive/src/tests.rs) cubren el mismo modelo con otros tamaños sin suponer un tema concreto.
