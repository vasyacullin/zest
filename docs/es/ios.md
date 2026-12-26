# Compilar el anfitrión experimental de Zest para iOS

[Zest](README.md) · [Documentación](index.md) · [English](../ios.md) · [Русский](../ru/ios.md) · [简体中文](../zh-CN/ios.md) · **Español** · [日本語](../ja/ios.md) · [Português (Brasil)](../pt-BR/ios.md)

El [diario de campo](../../demos/adaptive/src/main.rs) usa la misma vista en Rust en iOS. La biblioteca y la demo han pasado las comprobaciones de compilación cruzada para iPhone de 64 bits y el simulador de Apple Silicon. El enlace final con el SDK de Xcode y las pruebas de UIKit y Metal requieren un Mac. Quedan por verificar la ejecución en un dispositivo y la compilación para App Store.

## Compilar para el simulador

En macOS, selecciona Xcode como directorio de desarrollo e instala un entorno reciente del simulador de iOS. En Apple Silicon, ejecuta estos comandos desde la raíz del repositorio.

```sh
rustup target add aarch64-apple-ios-sim
bash demos/adaptive/ios/build-simulator.sh
```

En un Mac con Intel usa `x86_64-apple-ios` en el destino y en la ruta del paquete. Consulta la [guía de Rust para iOS](https://doc.rust-lang.org/rustc/platform-support/apple-ios.html). El [script](../../demos/adaptive/ios/build-simulator.sh) genera un binario de depuración, copia la [configuración del paquete](../../demos/adaptive/ios/Info.plist), firma la aplicación local para el simulador con una firma ad hoc e imprime la ruta. Arranca el simulador, busca su UDID con `xcrun simctl list devices booted` y sustituye `SIMULATOR_UDID` por ese identificador.

```sh
xcrun simctl install SIMULATOR_UDID target/aarch64-apple-ios-sim/debug/ZestJournal.app
xcrun simctl launch SIMULATOR_UDID org.zestui.journal
```

Añade el destino de Rust con `rustup target add aarch64-apple-ios` y ejecuta `cargo check -p zest-adaptive --target aarch64-apple-ios --locked` para verificar la compilación para el dispositivo. La compilación para un dispositivo real también requiere un perfil de aprovisionamiento y una identidad de firma. El ejemplo requiere iOS 15 o posterior.

## Qué comprobar en el dispositivo

Activa la característica `ios` en la fachada `zest`. Llama a `zest::ios::run` en el hilo principal con `WindowOptions`, un `Context` y la vista. El anfitrión usa una ventana y el ciclo de vida de aplicaciones de winit.

- Comprueba los cuatro bordes en vertical y horizontal. La superficie de Metal cubre la ventana. `ui.viewport()` descuenta los márgenes del sistema y el teclado acoplado, medido con la [guía de diseño del teclado de UIKit](https://developer.apple.com/documentation/uikit/uiview/keyboardlayoutguide).
- Escribe en un borrador, gira el dispositivo y vuelve desde segundo plano. Comprueba el cursor, el campo visible y el botón de guardar. El editor enfocado usa un `UITextView` de UIKit sobre los límites lógicos del campo. Selecciona una palabra, mueve los tiradores y prueba el menú nativo. Incluye un carácter fuera del BMP para probar la conversión entre posiciones UTF-16 y desplazamientos en bytes de Rust.
- Activa y desactiva VoiceOver con la aplicación abierta. El anfitrión convierte los nodos visibles de Zest en etiquetas y controles UIKit con nombres, valores y estados de habilitación. Desliza para cambiar de elemento, activa una nota, abre un modal y comprueba que el foco permanece dentro. El editor es un elemento accesible de UIKit. La selección y VoiceOver han pasado la compilación cruzada y aún requieren pruebas físicas.
- Simula un [aviso de memoria](widgets.md#presión-de-memoria) al editar. Sigue escribiendo y comprueba que se mantienen el borrador y el punto de inserción.
- Prueba **Копировать** (Copiar) en una nota en cirílico. El [portapapeles](https://developer.apple.com/documentation/uikit/uipasteboard/setdata%28_%3Aforpasteboardtype%3A%29) usa texto sin formato en UTF-8. Los cambios se guardan en la memoria del proceso y se pierden al reiniciarlo.
