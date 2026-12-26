# Zest 🍋 Biblioteca de interfaces gráficas em Rust para desktop, dispositivos móveis e WebGPU

[English](../../README.md) · [Русский](../ru/README.md) · [简体中文](../zh-CN/README.md) · [Español](../es/README.md) · [日本語](../ja/README.md) · **Português (Brasil)**

**Zest** (`zest-ui` no crates.io) combina widgets de modo imediato em Rust, layout persistente e um [renderizador baseado em wgpu](../../crates/zest-gpu). Descreva a tela em uma closure e mantenha os dados do aplicativo em Rust. O Zest preserva o foco, a posição de rolagem e o layout entre quadros.

[Início rápido](quickstart.md) · [Documentação](index.md) · [crates.io](https://crates.io/crates/zest-ui) · [API no docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Quando escolher o Zest](choosing-zest.md)

<p align="center">
  <a href="../gallery.png"><img src="../gallery.png" width="49%" alt="Galeria do Zest com uma forma de onda interativa e controles"></a>
  <a href="../workbench.png"><img src="../workbench.png" width="49%" alt="Material Lab com prévia 3D em tempo real, tabela e inspetor"></a>
  <br>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="Editor de temas do Studio com prévia dos controles"></a>
  <a href="../adaptive.png"><img src="../adaptive.png" width="49%" alt="Diário de campo com lista de notas e uma entrada ilustrada"></a>
</p>

## O que posso criar com o Zest?

- **Um editor com painéis acopláveis.** Combine [grades editáveis, histórico de ações e painéis acopláveis](extras.md) com uma [visualização 3D em tempo real](demos.md#material-lab). Pressione F12 para inspecionar um widget ou [gravar e reproduzir a entrada](devtools.md#gravar-um-cenário).
- **Uma interface sobreposta em um aplicativo wgpu.** Reutilize o dispositivo e a fila para [desenhar a interface na mesma passagem de renderização](widgets.md#integração-com-um-aplicativo-wgpu). Crie materiais com [shaders WESL](devtools.md#materiais-wesl).
- **Um formulário testável na integração contínua.** Use a mesma tela para [digitar, clicar e verificar o resultado sem janela nem GPU](quickstart.md#testar-o-formulário-sem-janela).

## Executar uma demonstração

Instale o **Rust 1.95 ou mais recente**. Clone o Zest e inicie a galeria na raiz do repositório.

```sh
git clone https://github.com/vasyacullin/zest.git
cd zest
cargo run -p zest-gallery --locked
```

Abra **Gradients**, mova uma parada de cor e clique em **Copy Rust**. Cole o preenchimento gerado em [um painel com gradiente](quickstart.md#gradientes). Abra **Source** para ver o código da página. Se o compilador Metal falhar em um Mac Intel, consulte as [notas sobre macOS](quickstart.md#metal-em-macs-com-intel).

| Comando | O que experimentar |
| --- | --- |
| `cargo run -p zest-gallery --locked -- --page menus` | Navegue pelos [menus aninhados](demos.md#menus-aninhados) com o teclado ou por toque. |
| `cargo run -p zest-gallery --locked -- --page gradients` | [Edite e exporte](demos.md#editor-de-gradientes) um gradiente linear, radial ou cônico. |
| `cargo run -p zest-gallery --locked -- --page layers` | [Reduza a opacidade de formas sobrepostas em conjunto](demos.md#misturador-de-camadas) em uma paisagem vetorial. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Experimente a conclusão de código e a prévia de temas no [Studio](demos.md#studio). |
| `cargo run -p zest-gallery --example dock_windows --locked` | [Arraste abas entre janelas](demos.md#acoplar-abas-entre-duas-janelas) e restaure o layout. |
| `cargo run -p zest-workbench --locked` | Pesquise entre 100 mil materiais e edite a prévia 3D em tempo real. |
| `cargo run -p zest-adaptive --locked` | Redimensione o diário para alternar entre os layouts de desktop e [celular](../android.png). |

## Criar um aplicativo

Fora do repositório, execute `cargo new hello-zest` e depois `cd hello-zest`. Adicione a dependência à seção `[dependencies]` já existente em `Cargo.toml`. O pacote se chama `zest-ui` e a importação usa `zest`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Substitua o conteúdo de `src/main.rs` pelo contador abaixo e execute `cargo run`.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut count = 0;
    let window = WindowOptions::new("Counter").with_native_theme(true);
    run_with(window, Context::new(), move |ui| {
        if ui.button("Add one").clicked() {
            count += 1;
        }
        ui.label(format!("Count {count}"));
    })
}
```

Clique em **Add one** para ver **Count 1**. Omita `.with_native_theme(true)` para manter seu [tema](themes.md#aparência-da-plataforma). O Zest desenha os controles com as cores, fontes e dimensões do sistema quando disponíveis.

O recurso `desktop` inclui `widgets` e reexporta [`#[derive(Inspect)]`](extras.md#inspecionar-dados-e-editar-código) pelo prelúdio. Consulte a [compilação local](reference.md#criar-um-aplicativo), os [recursos do Cargo](reference.md#escolha-dos-recursos) e as instruções para atualizar a partir da versão [0.2](reference.md#migração-da-versão-02) ou [0.1](reference.md#migração-da-versão-01).

## Exemplos por plataforma

| Plataforma | O que experimentar |
| --- | --- |
| [Windows, macOS e Linux](demos.md#studio) | Inicie o Studio com `-- --theme` para abrir o editor de temas ou com `-- --classic` para usar o tema padrão do Zest. |
| [Android](android.md#editor-nativo-e-talkback) | Compile o diário com seleção de texto nativa e TalkBack. Adicione `-NativeTheme` para usar as cores e a escala de fonte do sistema. |
| [WebAssembly e WebGPU](webgpu.md) | Misture cores em [Ink study](../webgpu.png), exporte CSS e use `?theme=system` para seguir as cores do navegador. |
| [iOS (experimental)](ios.md) | Compile para o simulador no macOS. A seleção de texto e o VoiceOver ainda precisam de testes em um aparelho físico. |

## Testes de tempo de CPU por quadro

Nas duas cenas com canvas, o tempo mediano de CPU para preparar um quadro foi menor no Zest que no GPUI e no gpui-fast. Os resultados com botões variam conforme a tarefa. O dear-imgui-rs teve o menor p50 nas cinco cenas. Veja [como comparar essas bibliotecas](choosing-zest.md#como-o-zest-se-compara-a-gpui-gpui-fast-e-dear-imgui-rs).

As duas primeiras cenas desenham uma grade no canvas. As outras três posicionam 240 amostras de cor clicáveis. Cada célula mostra **p50 / p95 em microssegundos** para preparar um quadro na CPU. Quanto menor, mais rápido.

| CPU por quadro, µs (p50 / p95) | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| Canvas, 1.200 retângulos | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| Canvas, 4.800 retângulos | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| 240 botões, novas cores | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| 240 botões, alteração da largura | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| 240 botões, avanço de uma linha | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

Usamos builds de produção do Zest 0.3.0, GPUI 0.3.0, gpui-fast 0.1.24 e dear-imgui-rs 0.24.0 com Rust 1.100.1 (x64 MSVC) em um Intel Core i7-6950X com Windows 11 Pro (build 26220, alto desempenho). Cada cena tem 800 × 600 pixels a 100% de escala. Para cada percentil, a tabela mostra a mediana de oito execuções com 80 quadros de aquecimento e 500 medidos.

**A carga da máquina influencia o resultado.** Os quatro programas rodaram em sequência no mesmo processador lógico (CPU 10, prioridade Above Normal) durante outras compilações. O uso médio da CPU foi de 100%. Interprete pequenas diferenças com cautela.

Os adaptadores conferem as mesmas posições, dimensões e cores dos retângulos. As saídas na CPU variam de listas de desenho a dados de triângulos. Os tempos excluem texto, renderização na GPU e apresentação. Eles não permitem prever os FPS.

[Método e comandos](benchmarks.md) · [Tempos de 80 mil quadros](../../benchmarks/windows-x64.csv) · [Zest com texto e entrada](performance.md#quadros-com-widgets)

## Guias

- [Guias por tarefa](index.md) · [Widgets](widgets.md) · [Demonstrações e atalhos](demos.md) · [Inspetor e reprodução](devtools.md)
- [Temas](themes.md) · [Desenho vetorial](paths.md) · [Ferramentas de edição](extras.md) · [Acessibilidade](accessibility.md)
- [Janelas incorporadas](../../crates/zest-immediate) · [Adaptador DOM](../../crates/zest-web) · [Lista de tarefas](checklist.md)

## Compartilhar uma demonstração

Salve um PNG do editor de gradientes sem abrir uma janela. Os [comandos de captura da galeria](demos.md#galeria-de-componentes) também aceitam um arquivo de tema. Compartilhe a imagem com o trecho de Rust ou a configuração JSON e o comando para reproduzi-la. Ao [relatar um erro](https://github.com/vasyacullin/zest/issues/new), informe o sistema operacional, a GPU, a versão do Zest e um exemplo mínimo.

```sh
cargo run -p zest-gallery --locked -- --page gradients --scale 2 --capture target/gradients.png
```

[Apache-2.0](../../LICENSE) · [Licenças das fontes](fonts.md)
