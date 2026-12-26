# 用 Zest、WebAssembly 和 WebGPU 构建 Ink study

[Zest](README.md) · [文档](index.md) · [English](../../demos/webgpu/README.md) · [Русский](../ru/webgpu.md) · **简体中文** · [Español](../es/webgpu.md) · [日本語](../ja/webgpu.md) · [Português (Brasil)](../pt-BR/webgpu.md)

[视图](../../demos/webgpu/src/lib.rs)使用 Zest 控件实现颜色选择、预览和 CSS 导出。[浏览器宿主](../../demos/webgpu/src/browser.rs)将内容渲染到 WebGPU 画布。[页面](../../demos/webgpu/main.js)转发指针、触摸、键盘和尺寸变化事件，并将活动文本框与 HTML 输入框同步以支持原生编辑。

![Ink study 中的双色印刷效果和油墨控件](../webgpu.png)

## 从仓库根目录构建

请使用与工作区锁文件匹配的 wasm-bindgen 命令行工具版本。在 Windows 上用 PowerShell 运行以下命令。

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

若安装了多个 CLI 版本，可用 `-Bindgen path\to\wasm-bindgen.exe` 指定路径。在其他平台上使用 Cargo 默认构建目录，运行下列命令。

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

在启用 WebGPU 的浏览器中打开[本地应用](http://127.0.0.1:8000)。要跟随浏览器配色，打开[系统主题版本](http://127.0.0.1:8000/?theme=system)。它会监听配色方案和强制颜色模式的变化。原生输入框使用系统界面字体，画布标签使用 Zest 内置字体。切换外观不会改变纸张和油墨的颜色。

部署时通过 HTTPS 提供 HTML、JS 和生成的 `pkg` 目录，并为 WebAssembly 设置正确的 MIME 类型。本示例需要 WebGPU。

## 浏览器回归测试

构建后安装 Python 版 Playwright 和配套 Chromium，或将 `CHROMIUM` 设为已有 Chromium 可执行文件路径。测试启动临时回环服务器，验证编辑能否更新渲染预览、导出的 CSS 和重置行为，随后在窄触摸视口中滚动。测试会拦截剪贴板写入。

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
