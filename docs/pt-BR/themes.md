# Temas do Zest, aparência do sistema e edição de JSON em tempo real

[Zest](README.md) · [Documentação](index.md) · [English](../themes.md) · [Русский](../ru/themes.md) · [简体中文](../zh-CN/themes.md) · [Español](../es/themes.md) · [日本語](../ja/themes.md) · **Português (Brasil)**

**Nesta página** · [Aparência da plataforma](#aparência-da-plataforma) · [Formato do arquivo](#formato-do-arquivo) · [Recarga automática](#recarga-automática) · [Edição visual](#edição-visual)

O recurso opcional `theme-files` permite importar e exportar JSON em `Theme`. Adicione `desktop` para uma janela nativa. Para testar a edição em tempo real, inicie a galeria com a [predefinição Orchard](../../demos/gallery/themes/orchard.json).

```sh
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
```

Salve as alterações com a galeria aberta ou arraste um JSON local para a janela. Escolha um esquema incluído para parar de monitorar o arquivo. **Edit** abre uma prévia ao vivo. Escolha uma cor de destaque ou expanda **Custom color** para editar saturação, valor, matiz e código hexadecimal. O editor escolhe texto claro ou escuro para os botões conforme a luminância do destaque. **Copy JSON** copia o tema inteiro. Esc descarta a prévia e **Apply** mantém as alterações na memória. O arquivo original fica intacto.

## Aparência da plataforma

Os exemplos com `PlatformStyle`, `apply_native_theme` e controles do macOS exigem uma cópia local do repositório. Com `zest-ui` 0.3.0 do crates.io, use `WindowOptions::new("Notes").with_native_theme(true)` para o estilo do sistema.

O estilo da plataforma é ativado por janela. Por padrão, o tema e as fontes do contexto são mantidos. Com o recurso de desktop, abra uma janela assim.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```no_run
# #[cfg(feature = "desktop")] {
use zest::prelude::*;

let options = WindowOptions::new("Notes").with_platform_style(PlatformStyle::Native);
run_with(options, Context::new(), |ui| {
    ui.heading("Notes");
    ui.primary_button("Create");
})?;
# }
# Ok::<(), Box<dyn std::error::Error>>(())
```

O método existente `.with_native_theme(true)` ativa a mesma opção. `PlatformStyle::Classic` mantém o contexto intacto. O hospedeiro lê a aparência ao abrir a janela e atualiza o tema nas mudanças compatíveis. O Zest desenha os controles com as cores, fontes, espaçamentos e raios obtidos. No Windows, usa UISettings e procura Segoe UI. No macOS, usa as cores e o tamanho da fonte do AppKit. No Linux, consulta as configurações do GNOME e o fontconfig quando disponíveis. O Android usa a escala de fonte do sistema e, a partir da API 31, os recursos da paleta do sistema. No iOS, o UIKit fornece os dados. Se a fonte do sistema estiver indisponível, mantém as fontes alternativas incluídas.

Para obter o tema uma vez sem alterar as fontes, chame `zest::desktop::native_theme(dark)`. Use `zest::desktop::apply_native_theme(&mut ctx, dark)` para tentar carregar também a fonte do sistema em uma tela incorporada ou fora da tela. Estilos explícitos de um botão têm prioridade sobre os padrões do componente. Execute o [Studio](demos.md#studio) para testar o editor e comparar os dois modos de início.

O [diário no Android](android.md) com `-NativeTheme` altera a paleta e os ícones das barras do sistema quando o Android muda de modo.

<p align="center">
  <img src="../android-native-light.png" width="32%" alt="Diário com o tema claro do Android">
  <img src="../android-native-dark.png" width="32%" alt="O mesmo diário após o Android mudar para o modo escuro">
</p>

### Controles do macOS

No macOS, o [exemplo de configurações](demos.md#configurações-do-macos) usa a moldura do sistema e lê as cores e métricas de fontes do AppKit e as opções Aumentar Contraste e Reduzir Movimento. O hospedeiro verifica mudanças quando a janela recupera o foco. O Zest desenha os controles e gerencia entrada, foco e árvore de acessibilidade sem precisar de uma hierarquia de telas SwiftUI.

Use `Theme::macos(false)` para uma prévia clara em qualquer plataforma ou `Theme::macos(true)` para a escura. Há botões compactos, interruptores no fim da linha, caixas de seleção, botões de opção, controles deslizantes, caixas de combinação e campos de texto. Chame `theme.with_accent(Color::rgb(0x0069da))` para trocar a cor de destaque e atualizar juntas as cores de seleção, foco e primeiro plano.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.theme = Theme::macos(false);
let mut query = TextBuffer::new("");
let mut size = 1;
let mut icons = true;
ctx.frame(FrameInput::new(420., 220.), |ui| {
    ui.add(TextEdit::search(&mut query).named("Search").placeholder("Search"));
    ui.segmented("Size", &mut size, &["Small", "Medium", "Large"]);
    ui.switch(&mut icons, "Show icons");
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`TextEdit::search` usa o editor comum e informa `submitted()` ao pressionar Enter. `ui.segmented` informa `changed()` quando o índice vinculado muda. Com um segmento em foco, use as setas esquerda e direita, Home ou End para mover a seleção. Os dois widgets também funcionam com temas clássicos.

## Formato do arquivo

Cada arquivo exige `"version": 1`. Os valores omitidos são herdados de `base`. Escolha `light` (padrão), `dark` ou `contrast`. A versão 1 aceita arquivos UTF-8 de até 64 KiB. Um campo desconhecido ou valor inválido gera erro.

```rust
use zest::prelude::*;

let theme = Theme::from_json(r##"{
    "version": 1,
    "base": "dark",
    "colors": {
        "accent": "#74f0d4",
        "selection": "#369e8760",
        "on_accent": "#112921"
    },
    "components": {
        "button_background": "#305f53",
        "button_text": "#ffffff",
        "button_radius": 9,
        "button_padding": 12
    },
    "body": { "size": 15, "weight": 520 },
    "radius": 12,
    "transition_ms": 0
}"##)?;
assert_eq!(theme.colors.background, Theme::dark().colors.background);
assert_eq!(theme.colors.selection.0, [0x36, 0x9e, 0x87, 0x60]);
let export = theme.to_json()?;
assert_eq!(Theme::from_json(&export)?, theme);
# Ok::<(), zest::widgets::ThemeError>(())
```

| Parâmetro | Valores |
| --- | --- |
| `colors` | Strings sRGB `#RRGGBB` ou `#RRGGBBAA`, com o canal alfa no fim |
| `body`, `heading`, `caption` | Fonte com `size` de 1 a 128 pixels lógicos e `weight` inteiro de 1 a 1000 |
| `control_height` | De 1 a 512 pixels lógicos |
| `gap` e `radius` | De 0 a 512 pixels lógicos |
| `transition_ms` | De 0 a 60.000 milissegundos, zero desativa as transições |

Os campos de cor são `background`, `surface`, `raised`, `text`, `muted`, `border`, `control`, `accent`, `on_accent`, `selection`, `focus` e `danger`. O objeto opcional `components` aceita `button_background`, `button_text`, `label_text` e `heading_text` em hexadecimal, além de `button_radius` e `button_padding` de 0 a 512 pixels lógicos e `editor_height` de 1 a 512. Defina `control_style` como `"macos"` para combinar a geometria e o desenho do macOS com a sua paleta ou `"classic"` para o padrão. Arquivos antigos usam `"classic"`. Omita o campo para manter o estilo normal do componente. Os equivalentes em Rust estão em `Theme::components`.

Teste os tamanhos de fonte com as escalas, o layout e as fontes alternativas do aplicativo.

## Recarga automática

Para uma leitura única, use `Theme::read_json(path)`. Para monitorar o arquivo, mantenha um `ThemeWatcher` junto ao contexto. Só o monitor inicia uma thread de trabalho. Ele lê o arquivo ao iniciar e a cada 350 ms. Uma mudança de conteúdo ou falha de leitura desperta a tela. Chame `poll` entre quadros para publicar o resultado mais recente. O exemplo funciona em qualquer hospedeiro.

```no_run
use zest::prelude::*;

let mut ctx = Context::new();
let mut source = ThemeWatcher::watch("theme.json", ctx.theme, ctx.repaint_signal())?;
# fn render(ctx: &mut Context, source: &mut ThemeWatcher) -> Result<(), UiError> {
if source.poll() {
    ctx.theme = source.theme();
}
ctx.frame(Size::new(640.0, 480.0), |ui| {
    if let Some(message) = source.error() {
        ui.caption(message);
    }
    ui.heading("Live preview");
})?;
# Ok(()) }
# render(&mut ctx, &mut source)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

O monitor mantém o último tema válido se a análise falhar ou o arquivo for removido. Até a primeira leitura válida, usa a alternativa indicada. Descartar o monitor encerra a observação. A [integração da galeria](../../demos/gallery/src/theme.rs) usa `ui.set_theme` ao consultar dentro da tela atual.

## Edição visual

`ThemeEditor::new(theme)` cria um rascunho na memória. O editor oferece seletor de cor, ajustes por componente e controles de espaçamento, tipografia e duração das transições. O método `show` atualiza a janela no próximo quadro. Coloque o editor em um painel com rolagem e preserve-o entre quadros.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut editor = ThemeEditor::new(ctx.theme);
ctx.frame(FrameInput::new(700., 600.), |ui| {
    ui.panel(Panel::column().height(540.).scroll(), |ui| editor.show(ui));
})?;
# Ok::<(), UiError>(())
```

`editor.save_as(path, ctx.repaint_signal())` cria um arquivo novo sem substituir um existente. `ThemeEditor::open(path, ctx.repaint_signal())` abre um arquivo existente. Ambos monitoram alterações externas. Um rascunho sem edições é atualizado automaticamente. Se as duas versões mudarem, o editor mantém o rascunho local e informa o conflito. No Studio, escolha **Reload** para descartar as alterações locais ou **Save as** para salvar uma cópia. Falhas de leitura preservam o rascunho. Só há gravação em disco ao salvar explicitamente.
