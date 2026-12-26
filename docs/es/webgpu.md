# Ink study con Zest, WebAssembly y WebGPU

[Zest](README.md) · [Documentación](index.md) · [English](../../demos/webgpu/README.md) · [Русский](../ru/webgpu.md) · [简体中文](../zh-CN/webgpu.md) · **Español** · [日本語](../ja/webgpu.md) · [Português (Brasil)](../pt-BR/webgpu.md)

[La vista](../../demos/webgpu/src/lib.rs) usa widgets de Zest para seleccionar colores, previsualizar y exportar CSS. [El anfitrión del navegador](../../demos/webgpu/src/browser.rs) dibuja en un lienzo WebGPU. [La página](../../demos/webgpu/main.js) reenvía los eventos de puntero, tacto, teclado y cambio de tamaño. Sincroniza el campo activo con una entrada HTML para la edición nativa.

![Impresión a dos colores y controles de tinta en Ink study](../webgpu.png)

## Compilar desde la raíz del repositorio

Usa la versión de la CLI de wasm-bindgen que coincida con el archivo de bloqueo del espacio de trabajo. En Windows, ejecuta estos comandos en PowerShell.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Si tienes varias versiones de la CLI, usa `-Bindgen path\to\wasm-bindgen.exe`. En otras plataformas, usa el directorio de compilación predeterminado de Cargo y ejecuta estos comandos.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Abre la [aplicación local](http://127.0.0.1:8000) en un navegador con WebGPU. Para seguir los colores del navegador, abre el [tema del sistema](http://127.0.0.1:8000/?theme=system). Detecta los cambios de esquema y de colores forzados. El campo nativo usa la fuente del sistema y el lienzo usa las fuentes incluidas en Zest. Al cambiar de tema se mantienen los colores de tinta y papel.

Para publicar, sirve el HTML, el JS y el directorio `pkg` generado por HTTPS con el tipo MIME de WebAssembly. Este ejemplo necesita WebGPU.

## Prueba de regresión en el navegador

Tras compilar, instala Playwright para Python y su Chromium o indica en `CHROMIUM` la ruta de un ejecutable de Chromium instalado. La prueba inicia un servidor local temporal, comprueba que la edición actualiza la vista previa, verifica el CSS exportado y el restablecimiento, y desplaza una vista táctil estrecha. Intercepta las escrituras en el portapapeles.

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
