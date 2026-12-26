# Seu primeiro aplicativo em Rust com o Zest

[Zest](README.md) · [Documentação](index.md) · [English](../quickstart.md) · [Русский](../quickstart-ru.md) · [简体中文](../zh-CN/quickstart.md) · [Español](../es/quickstart.md) · [日本語](../ja/quickstart.md) · **Português (Brasil)**

**Nesta página** · [Experimentar a biblioteca](#experimentar-a-biblioteca) · [Criar uma janela](#criar-uma-janela) · [Testar o formulário sem janela](#testar-o-formulário-sem-janela) · [Integrar a um renderizador existente](#integrar-a-um-renderizador-existente) · [Leitura complementar](#leitura-complementar)

## Experimentar a biblioteca

[Metal em Macs com Intel](#metal-em-macs-com-intel) · [Inspetor e medições](#inspetor-e-medições) · [Menus aninhados](#menus-aninhados) · [Gradientes](#gradientes) · [Camadas e opacidade](#camadas-e-opacidade) · [Aparência do sistema](#aparência-do-sistema) · [Iniciar no Windows](#iniciar-no-windows)

Com Rust 1.95 ou posterior, execute um dos aplicativos abaixo na raiz do repositório.

| Comando | O que experimentar |
| --- | --- |
| `cargo run -p zest-gallery --locked` | Abra **Colors**, altere uma cor do pôr do sol e clique em **Source** para ver o código da página. |
| `cargo run -p zest-gallery --example settings --locked` | Nas configurações do Zest, escolha um tema [claro](../settings-light.png) ou [escuro](../settings-dark.png), a cor de destaque e o tamanho dos controles. |
| `cargo run -p zest-gallery --locked -- --page menus` | Abra um [menu aninhado](../menus.png) e altere o desenho pela barra superior ou pela lista lateral. |
| `cargo run -p zest-gallery --locked -- --page gradients` | Edite um [gradiente](../gradients.png) e escolha **Copy Rust** para copiar o código do preenchimento. |
| `cargo run -p zest-gallery --locked -- --page layers --samples 4` | No [misturador de camadas](../layers.png), escolha **Boats** e reduza a opacidade dos veleiros. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Edite uma célula em **Editions**, teste a conclusão de código em **Source**, ajuste o tema em **Appearance** e salve-o em JSON. |
| `cargo run -p zest-workbench --locked` | Gire o modelo em **Viewport**, edite um material e arraste uma aba até a borda do painel vizinho. |
| `cargo run -p zest-adaptive --locked` | Crie uma entrada no diário e redimensione a janela. Abaixo de 780 pixels lógicos de largura, a lista e a entrada aparecem separadamente. |

Na galeria, Ctrl+K abre os comandos, Ctrl+Shift+T o editor de temas e Ctrl+Shift+I o inspetor de widgets. No macOS, use Command no lugar de Ctrl. O diário mantém as alterações até o processo terminar.

### Metal em Macs com Intel

Em alguns Macs Intel com macOS 15, a criação do dispositivo Metal falha com `Parent device is lost`. Se o log de `wgpu` incluir `invalid value 'metal3.2'`, inicie a galeria pela raiz do repositório com Python 3.

```sh
python3 tools/metal31.py run -p zest-gallery --locked
python3 tools/metal31.py run -p zest-gallery --example settings --locked
```

O [script](../../tools/metal31.py) seleciona Metal Shading Language 3.1 para Macs Intel com macOS 15 em uma cópia local de `wgpu-hal 30.0.1` em `target`. A alteração vale só para essa execução do Cargo. A galeria funciona na Radeon R9 M370X, mas a prévia 3D do Workbench pode reiniciar a GPU. Na Intel Iris Pro pode ocorrer outro erro do compilador Metal.

### Inspetor e medições

Pressione **F12** em qualquer janela do hospedeiro padrão do Zest para abrir o [inspetor](devtools.md). Ative a seleção com o mouse e clique em um widget. Para testar no navegador, veja o [exemplo de WebGPU](webgpu.md).

A [tabela de medições](README.md#testes-de-tempo-de-cpu-por-quadro) compara Zest, GPUI, gpui-fast e dear-imgui-rs nas mesmas cinco cenas. Ela mostra o tempo de CPU em microssegundos para preparar um quadro. Use o [método e os comandos](benchmarks.md) para repetir o teste na sua máquina.

### Menus aninhados

Pressione Ctrl+M para abrir **Menus**. Na barra superior, escolha **Design → Petals → Count → 8 petals**. No menu vertical, selecione **Palette → Cool → Tide**. Também é possível clicar com o botão direito no desenho para acessar os comandos.

Use `ui.menu_bar` na barra horizontal e `ui.vertical_menu` na lista vertical. Ambos aceitam a mesma árvore de `MenuItem`. Os submenus também funcionam em `ui.menu_button` e `ui.context_menu`.

```rust
use zest::prelude::*;

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").hint("Ctrl+S"),
        ]),
        MenuItem::new("Help", "help"),
    ]
}

fn menus(ui: &mut Ui<'_>) -> Option<&'static str> {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(200.), |ui| ui.vertical_menu(commands()));
    top.or(side)
}
```

Pressione F10 para focar o menu superior e navegue com as setas esquerda e direita. No [menu lateral](../menus-vertical.png), use as setas para cima e para baixo. Enter ou Espaço abre um ramo ou seleciona um comando. A seta direita abre o próximo nível e Esc volta um nível. Em [telas estreitas](../menus-touch.png), toque na seta ao lado do nome do menu pai para voltar. `.checked(true)` exibe uma marca e `.hint("Ctrl+S")` uma dica. Registre o atalho com `Shortcut`.

Se o aplicativo desenha a interface na própria passagem wgpu, experimente os [menus de `zest-immediate`](reference.md#escolha-da-api-de-menus). Aninhe chamadas a `ui.menu` dentro de `ui.menu_bar` e `ui.vertical_menu` e trate as seleções com `ui.menu_item`.

[Código da galeria](../../demos/gallery/src/menus.rs) · [Teste de menus sem janela](widgets.md#menus-aninhados)

### Gradientes

Pressione **Ctrl+9** na galeria. Arraste uma parada ou selecione-a e toque na nova posição na barra. Shift+clique adiciona uma parada com a cor sob o cursor. Page Up e Page Down alternam entre paradas. As setas movem 1% ou 10% com Shift. Desative **Layers** para ver o preenchimento sem os círculos.

**Copy Rust** copia a declaração `let fill = …`. Cole-a na função da janela antes de `ui.gradient_panel` para preencher o painel. Veja um gradiente linear de três cores.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let fill = Gradient::angled(35_f32.to_radians(), [
        (0., Color::rgb(0x2a166c)),
        (0.4, Color::rgb(0x11d6d1)),
        (1., Color::rgb(0xffec99)),
    ]);
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, &fill, |_| {});
}
```

O [exemplo de GradientEditor](widgets.md#edição-de-gradientes) mostra como adicionar uma barra e um seletor de cor para a parada ativa.

### Camadas e opacidade

Pressione **Ctrl+0** na galeria. Selecione **Scene** para ajustar a paisagem inteira ou **Sky**, **Peaks** ou **Boats** para um grupo. Altere opacidade, saturação, brilho e contraste. Ative **Original** para ver a imagem inicial sem perder os ajustes. **Copy Rust** copia os parâmetros da camada selecionada.

Para atenuar um painel com texto e botões, aplique o efeito ao grupo. O Zest desenha primeiro os elementos sobrepostos juntos e depois compõe a imagem com a opacidade escolhida.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>) {
    let layer = Layer::opacity(0.7).saturation(0.3);
    let panel = Panel::column().padding(16.).background(Color::rgb(0x31498a));
    ui.layer_panel(panel, layer, |ui| {
        ui.add(Label::new("Preview").color(Color::WHITE));
    });
}
```

Use `ui.set_layer(&response.id, layer)` em um widget existente. Em um canvas, use `p.with_layer(layer, |p| …)` ou `p.with_opacity(0.5, |p| …)`. A opacidade varia de 0 a 1. Mesmo com zero, os widgets mantêm espaço, foco e tratamento de entrada. Envolva-os em `ui.enabled(false, |ui| …)` para desativar a interação.

### Aparência do sistema

O Zest mantém o tema do aplicativo por padrão. Ative a opção por janela para usar as cores, as fontes e as dimensões da plataforma. Na versão 0.3.0 do crates.io, use `.with_native_theme(true)`. O exemplo a seguir usa a nova API do repositório local. Se a fonte do sistema estiver indisponível, o Zest usa as fontes incluídas.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
    run_with(options, Context::new(), |ui| {
        ui.heading("Notes");
        if ui.button("Close").clicked() {
            ui.close();
        }
    })
}
```

No macOS, a janela usa a moldura do sistema. O Zest obtém as cores, o tamanho da fonte e as preferências de acessibilidade do AppKit e desenha os widgets na GPU. Em qualquer plataforma, defina `ctx.theme = Theme::macos(false)` para a prévia clara ou use `Theme::macos(true)` para a escura.

No [exemplo de configurações](../../demos/gallery/examples/settings.rs), pressione ⌘F, digite “шрифт” e pressione Enter. Use ⌘1–⌘5 para alternar as seções. As alterações só valem para essa janela até ela ser fechada.

`.with_native_theme(true)` continua ativando a aparência do sistema. O Studio inicia nesse modo e mantém a barra de título e os botões do sistema no macOS. Acrescente `-- --classic` para comparar com o tema e a barra de título padrão do Zest. Veja o [guia de temas](themes.md).

### Iniciar no Windows

Compile as três demonstrações principais sem console para iniciá-las com um clique duplo no Explorador do Windows. Por padrão, o Cargo grava os arquivos `.exe` em `target/release`.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

## Criar uma janela

Fora do repositório, execute `cargo new hello-zest` e entre na pasta `hello-zest`. Adicione [`zest-ui` do crates.io](https://crates.io/crates/zest-ui) à seção `[dependencies]` de `Cargo.toml`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Para desenvolver com uma cópia local do repositório ao lado de `hello-zest`, use uma dependência por caminho.

```toml
zest = { path = "../zest", features = ["desktop"] }
```

Substitua o conteúdo de `src/main.rs` pelo código abaixo. Se traduzir os rótulos, confira a [cobertura das fontes](fonts.md). Use `Context::with_fonts(&[font_bytes, fallback_bytes])` com `run_with` para fornecer suas próprias fontes.

```rust
use zest::prelude::*;

#[derive(Default)]
struct Form {
    name: TextBuffer,
    greeting: String,
}

impl Form {
    fn show(&mut self, ui: &mut Ui<'_>) {
        ui.heading("Welcome");
        let field = ui.add(
            TextEdit::new(&mut self.name)
                .named("Name")
                .placeholder("What is your name?"),
        );
        let name = self.name.text().trim();
        let greet = ui.add_enabled(!name.is_empty(), Button::new("Say hello").primary());
        if !name.is_empty() && (field.submitted() || greet.clicked()) {
            self.greeting = format!("Hello, {name}!");
        }
        ui.label(&self.greeting);
    }
}

fn main() -> zest::desktop::Result {
    let mut form = Form::default();
    run("My app", move |ui| form.show(ui))
}
```

Execute `cargo run`. Digite um nome e pressione Enter ou clique no botão. O botão fica desativado enquanto o campo está vazio. `Form` mantém os dados entre quadros. O Zest preserva o estado dos widgets, o foco, a rolagem e o layout. Use `ui.add_keyed` ou `ui.push_id` para dar chaves estáveis às linhas que podem ser reordenadas ou filtradas.

## Testar o formulário sem janela

Adicione o teste ao fim do mesmo arquivo e execute `cargo test`. Ele usa os mesmos controles sem precisar de um dispositivo gráfico.

```rust
#[test]
fn greeting() -> Result<(), zest::widgets::testing::TestError> {
    use zest::widgets::testing::{Harness, Query};

    let mut app = Harness::new(
        Context::new(),
        FrameInput::new(360., 300.),
        Form::default(),
        Form::show,
    )?;
    app.find(Query::new().named("Name"))?.type_text("Lena")?;
    app.find_visible(Query::new().named("Say hello"))?.tap()?;
    assert_eq!(app.state.greeting, "Hello, Lena!");
    Ok(())
}
```

## Integrar a um renderizador existente

Ative `features = ["widgets", "gpu"]` e use `zest::gpu::wgpu`. Chame `Renderer::from_device` com o dispositivo, a fila e o formato do buffer de cor. Passe o renderizador para `FrameRenderer::new`. Crie o quadro com `Context::frame`, chame `FrameRenderer::bundle` e execute o `RenderBundle` resultante na sua passagem de renderização. Consulte o [guia de integração](widgets.md#integração-com-um-aplicativo-wgpu) e o [teste de GPU](../../demos/gallery/src/gpu_checks.rs).

Se uma textura na camada mudar a cada quadro, chame `FrameRenderer::prepare_bundle` uma vez. Em cada quadro, chame `prepared.encode(&mut encoder)` após atualizar a textura e antes de abrir a passagem principal. Nela, execute o pacote retornado com `pass.execute_bundles([bundle])`. Com `FrameRenderer::bundle`, o conteúdo das camadas fica fixo no momento da gravação.

No módulo incorporado `zest-immediate`, tanto `Ui` quanto `DrawListMut` oferecem `with_layer` e `with_opacity`. O efeito se aplica aos comandos da lista selecionada. Use `WgpuRenderer::prepare_draw_data` para texturas dinâmicas em um grupo.

Os shaders da interface ficam nos [módulos WESL](../../crates/zest-gpu/src/shaders). Os módulos vinculados são compilados para WGSL em `OUT_DIR` do Cargo. Para uma passagem própria, veja o [shader do material](../../demos/workbench/src/shaders) e a [criação do pipeline](../../demos/workbench/src/gpu.rs).

## Leitura complementar

- [Widgets, animação, entrada e listas virtuais](widgets.md)
- [Temas e recarga automática de JSON](themes.md)
- [Gráficos vetoriais e transformações](paths.md)
- [Comandos, histórico, tabelas e painéis](extras.md)
- [Medição de desempenho](performance.md)
- [Acessibilidade no desktop](accessibility.md)
- [Android](android.md) e [suporte experimental ao iOS](ios.md)
