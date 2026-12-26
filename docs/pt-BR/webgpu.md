# Ink study com Zest, WebAssembly e WebGPU

[Zest](README.md) · [Documentação](index.md) · [English](../../demos/webgpu/README.md) · [Русский](../ru/webgpu.md) · [简体中文](../zh-CN/webgpu.md) · [Español](../es/webgpu.md) · [日本語](../ja/webgpu.md) · **Português (Brasil)**

[A tela](../../demos/webgpu/src/lib.rs) usa widgets do Zest para seleção de cor, prévia e exportação de CSS. [O hospedeiro do navegador](../../demos/webgpu/src/browser.rs) renderiza em um canvas WebGPU. [A página](../../demos/webgpu/main.js) encaminha eventos de ponteiro, toque, teclado e redimensionamento e sincroniza o campo ativo com um campo HTML para edição nativa.

![Impressão em duas cores e controles de tinta no Ink study](../webgpu.png)

## Compilar na raiz do repositório

Use a versão da CLI do wasm-bindgen que corresponda ao arquivo de bloqueio do workspace. No Windows, execute os comandos a seguir no PowerShell.

```powershell
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
.\demos\webgpu\build.ps1 -Release
python -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Se tiver várias versões da CLI, use `-Bindgen path\to\wasm-bindgen.exe`. Nas demais plataformas, use o diretório de compilação padrão do Cargo e execute os comandos abaixo.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked
cargo build --locked -p zest-browser --target wasm32-unknown-unknown --release
wasm-bindgen target/wasm32-unknown-unknown/release/zest_browser.wasm --target web --out-dir demos/webgpu/pkg
python3 -m http.server 8000 --bind 127.0.0.1 --directory demos/webgpu
```

Abra o [aplicativo local](http://127.0.0.1:8000) em um navegador com WebGPU ativo. Para acompanhar as cores do navegador, abra a versão com [tema do sistema](http://127.0.0.1:8000/?theme=system). Ela detecta mudanças no esquema de cores e no modo de cores forçadas. O campo nativo usa a fonte do sistema e o canvas usa as fontes do Zest. A troca de tema preserva as cores do papel e da tinta.

Na implantação, sirva o HTML, o JS e o diretório `pkg` gerado via HTTPS com o tipo MIME do WebAssembly. O exemplo requer WebGPU.

## Teste de regressão no navegador

Após a compilação, instale o Playwright para Python e o Chromium correspondente ou indique em `CHROMIUM` o executável de um Chromium já instalado. O teste inicia um servidor local temporário, verifica a atualização da prévia durante a edição, o CSS exportado e a redefinição, depois rola uma tela estreita com toque. As gravações na área de transferência são interceptadas.

```sh
python -m pip install playwright
python -m playwright install chromium
python demos/webgpu/tests/browser.py
```
