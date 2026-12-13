# Ink study on WebGPU

[The view](src/lib.rs) uses Zest widgets for a color picker, a preview and
CSS export. [The browser host](src/browser.rs) renders to a WebGPU canvas.
[The page](main.js) forwards pointer, touch, keyboard and resize events
and synchronizes the active text field with an HTML input for native editing.

![Ink study with a two-color print and the ink controls](../../docs/webgpu.png)

## Build from the repository root

Use the wasm-bindgen CLI version that matches the workspace lockfile.
On Windows run the following in PowerShell.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Use `-Bindgen path\to\wasm-bindgen.exe` if you have several CLI versions.
On other platforms the equivalent build with Cargo's default target directory is

```sh
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Open [the local app](http://127.0.0.1:8000) in a browser with WebGPU enabled.
To follow browser system colors, open [the system theme](http://127.0.0.1:8000/?theme=system).
It listens for color scheme and forced-color changes. The native input uses
the system UI font. Canvas labels use Zest's bundled fonts. Switching
appearance leaves the ink and paper colors unchanged.

For deployment, serve the HTML, JS and generated `pkg` directory over HTTPS
with the WebAssembly MIME type. This example requires WebGPU.

## Browser regression test

After the build, install Python Playwright and its Chromium binary, or set
`CHROMIUM` to an installed Chromium executable. The test starts a temporary
loopback server, verifies that editing updates the rendered preview, checks
the exported CSS and reset behavior, then scrolls a narrow touch viewport.
It intercepts clipboard writes.

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
