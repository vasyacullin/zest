# Componentes de edição, grades de dados e painéis acopláveis no Zest

[Zest](README.md) · [Documentação](index.md) · [English](../extras.md) · [Русский](../ru/extras.md) · [简体中文](../zh-CN/extras.md) · [Español](../es/extras.md) · [日本語](../ja/extras.md) · **Português (Brasil)**

**Nesta página** · [Compartilhar ações entre botões, atalhos e pesquisa](#compartilhar-ações-entre-botões-atalhos-e-pesquisa) · [Desfazer e refazer](#desfazer-e-refazer) · [Tabelas e árvores virtuais](#tabelas-e-árvores-virtuais) · [Divisão e acoplamento de painéis](#divisão-e-acoplamento-de-painéis) · [Grades editáveis e datas](#grades-editáveis-e-datas) · [Inspecionar dados e editar código](#inspecionar-dados-e-editar-código) · [Texto rico, notificações e arrastar e soltar](#texto-rico-notificações-e-arrastar-e-soltar)

Ative `extras` na fachada `zest`. O recurso inclui `widgets` e funciona em testes sem janela. Ative também `desktop` para janelas nativas. Guarde cada controlador na estrutura do aplicativo que possui os dados exibidos por ele.

## Compartilhar ações entre botões, atalhos e pesquisa

Um comando armazena ação tipada, rótulo, atalho opcional, palavras-chave e papel de foco. O registro rejeita ações duplicadas e atalhos com escopos sobrepostos. `set_enabled` afeta ao mesmo tempo o atalho, o botão, os menus e a paleta.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```rust
use zest::{extras::{Command, CommandPalette, CommandRegistry}, prelude::*};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Action { ToggleGrid, Reset }
let mut registry = CommandRegistry::new([
    Command::new(Action::ToggleGrid, "Toggle grid")
        .keywords("guides сетка").shortcut(Shortcut::command('G')),
    Command::new(Action::Reset, "Reset view")
        .shortcut(Shortcut::function(4))
        .when_focused(SemanticRole::InteractiveCanvas),
])?;
registry.set_enabled(&Action::Reset, false);
let mut palette = CommandPalette::default();
let mut grid = false;
let mut ctx = Context::new();
let mut show = |ui: &mut Ui<'_>| {
    if ui.take_shortcut(Shortcut::command('K')) {
        palette.open(ui);
    }
    let button = registry.button(ui, &Action::ToggleGrid).unwrap();
    let menu = ui.context_menu(&button, registry.commands().iter()
        .map(|command| command.menu_item(Some(&button.id)))).copied();
    let shortcut = registry.take_shortcut(ui).copied();
    let chosen = palette.show(ui, &registry).copied();
    for action in [button.clicked().then_some(Action::ToggleGrid), menu, shortcut, chosen]
        .into_iter().flatten()
    {
        match action {
            Action::ToggleGrid => grid = !grid,
            Action::Reset => {}
        }
    }
};
let viewport = Size::new(680.0, 520.0);
ctx.frame(viewport, &mut show)?;
ctx.handle_event(Event::Shortcut(Shortcut::command('G')));
ctx.frame(viewport, show)?;
assert!(grid);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Passe o ID do proprietário original a `Command::menu_item` para manter disponível um comando restrito ao foco quando o foco estiver no menu. Veja o [menu da área de visualização do Material Lab](../../demos/workbench/src/app.rs).

A paleta lembra onde estava o foco antes de ir para a busca. Alvos desativados ou removidos perdem os comandos locais. Selecione com as setas para cima e para baixo ou Page Up e Page Down. Enter executa e Esc fecha. Clicar fora também fecha a paleta. Chame `show` na tela a cada quadro.

## Desfazer e refazer

Use `History::execute` para uma edição preparada. Durante o arraste, aplique as atualizações imediatamente e chame `record` uma única vez ao soltar. Os dois métodos da transação devem preservar as entradas em caso de erro. Uma etapa com falha permanece na pilha original. Registrar uma edição descarta o ramo anterior de refazer.

```rust
use zest::extras::{History, Transaction};

struct SetZoom { from: u8, to: u8 }
impl Transaction<u8> for SetZoom {
    type Error = &'static str;
    fn apply(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.from { return Err("zoom changed"); }
        *zoom = self.to;
        Ok(())
    }
    fn revert(&mut self, zoom: &mut u8) -> Result<(), Self::Error> {
        if *zoom != self.to { return Err("zoom changed"); }
        *zoom = self.from;
        Ok(())
    }
}

let mut zoom = 100;
let mut history = History::new(64);
history.execute(&mut zoom, SetZoom { from: 100, to: 125 }).unwrap();
assert!(history.undo(&mut zoom).unwrap());
assert_eq!(zoom, 100);
assert!(history.redo(&mut zoom).unwrap());
assert_eq!(zoom, 125);
```

## Tabelas e árvores virtuais

A tabela recebe uma função de índice para chave e só cria células nas linhas montadas. Use chaves cuja representação em texto permaneça única após ordenar. O cabeçalho é fixo. O pedido de ordenação informa a coluna e a direção para o aplicativo reordenar o índice ou buscar outra página. A seleção acompanha a chave. Controles dentro da célula podem tratar a própria entrada.

```rust
use zest::{extras::{Column, SortDirection, Table}, prelude::*};

let mut ctx = Context::new();
let mut ids = vec![23, 8, 17];
let mut rows = ListLayout::fixed(ids.len(), 42.0).unwrap();
let mut table = Table::new("Materials", [
    Column::new("Number").width(100.0).sortable(),
    Column::new("Name").weight(2.0),
]);
table.select(Some(8));
ctx.frame(Size::new(440.0, 280.0), |ui| {
    let result = table.show(ui, "materials", 220.0, &mut rows, |i| ids[i],
        |ui, id, column| {
            ui.label(if column == 0 { id.to_string() } else { format!("Sample {id}") });
        });
    if let Some(sort) = result.sort_changed {
        ids.sort_unstable();
        if sort.direction == SortDirection::Descending { ids.reverse(); }
        ui.request_repaint();
    }
})?;
assert_eq!(table.selected(), Some(&8));
# Ok::<(), UiError>(())
```

As árvores usam percurso em pré-ordem, com as raízes na profundidade zero. A ausência de um pai ou uma chave duplicada impede a validação. `replace` verifica a estrutura antes de publicá-la. `reveal` expande os ancestrais, seleciona a chave e rola até ela. O segundo argumento decide se o foco do teclado também se move.

```rust
use zest::{extras::{Tree, TreeItem}, prelude::*};

let mut files = Tree::new("Files", [
    TreeItem::new(10, 0, "Shaders"),
    TreeItem::new(11, 1, "preview.wesl"),
    TreeItem::new(12, 1, "surface.wesl"),
])?;
assert_eq!(files.visible_count(), 1);
assert!(files.reveal(&12, true));
let mut ctx = Context::new();
ctx.frame(Size::new(350.0, 280.0), |ui| {
    files.show(ui, "files", 220.0);
})?;
assert_eq!(files.selected(), Some(&12));
assert_eq!(files.visible_count(), 3);
# Ok::<(), Box<dyn std::error::Error>>(())
```

## Divisão e acoplamento de painéis

`SplitPane::new(Axis::Row, 0.3)` divide a área em esquerda e direita e reserva 30% para o primeiro lado. `Axis::Column` divide em cima e embaixo. A função de `show` recebe `Side` e o tamanho lógico real. Defina `min_lengths` para proteger o conteúdo. Arraste ou use as setas para redimensionar e clique duas vezes para redefinir.

`Dock` gerencia divisões e grupos de abas da janela. Dê a cada aba um ID exclusivo e estável. Sua representação em texto serve de rótulo. A função só roda para a aba ativa de cada painel, por isso mantenha os dados persistentes do editor fora dela.

```rust
use zest::{extras::{Dock, Edge}, prelude::*};

let mut dock = Dock::new(["Preview", "Source"])?;
let main = dock.first_pane();
let inspector = dock.split(main, Edge::Right, 0.32, ["Inspector"])?;
let mut ctx = Context::new();
ctx.root = Panel::column().fill();
ctx.frame(Size::new(860.0, 520.0), |ui| {
    dock.show(ui, "workspace", ui.viewport(), |ui, tab, size| {
        ui.heading(*tab);
        ui.caption(format!("{:.0} × {:.0}", size.width, size.height));
    });
})?;
assert_eq!(dock.active(inspector), Some(&"Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Arraste a aba até a barra para inseri-la, ao centro para agrupá-la ou à borda para dividir o painel. Esc cancela. No código, use `select`, `move_tab`, `split_tab` ou `close`. Remover a última aba de um painel recolhe o ramo vazio. Pelo menos uma aba deve permanecer no workspace.

Veja no [Material Lab](../../demos/workbench/src/app.rs) como integrar essas peças com uma prévia ao vivo na GPU, um modelo de dados e uma paleta de comandos por teclado.

### Salvar um workspace

Salve a disposição dos painéis separadamente dos dados. Escolha identificadores de aba duráveis com serialização e desserialização via Serde. O layout armazena a árvore de divisões, tamanhos, IDs dos painéis, ordem e abas selecionadas.

```rust
use zest::extras::{Dock, Edge};

let mut dock = Dock::new(["Map", "History"])?;
let inspector = dock.split(dock.first_pane(), Edge::Right, 0.30, ["Inspector"])?;
let saved = dock.save_layout()?;
let restored = Dock::<String>::load_layout(&saved)?;
assert_eq!(restored.active(inspector).map(String::as_str), Some("Inspector"));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Carregue em um valor temporário antes de substituir o workspace ativo. `load_layout` verifica versão, árvore, proporções, identificadores e índices ativos. A nova sessão começa sem arrastes pendentes.

Para compartilhar abas entre janelas nativas, crie um `DockWindows<T>` e insira um dock por janela com uma chave `u64` exclusiva. Compartilhe-o entre as closures e chame `show(ui, key, ui.viewport(), render)` em cada uma. O hospedeiro fornece a origem física da área cliente e a escala. Ao soltar, são considerados rotação, escala e recortes de cada painel, inclusive entre telas com DPI diferentes. A transferência desperta as duas telas. Mover a última aba fecha a janela vazia. Remova as janelas fechadas com `remove(key)`. Se o compositor ocultar as posições globais, o arraste fica restrito à janela atual. Veja o [exemplo com duas janelas](demos.md#acoplar-abas-entre-duas-janelas) e os [testes com várias janelas](../../crates/zest-extras/tests/windows.rs).

## Grades editáveis e datas

`DataGrid` armazena células de texto. Editar, ordenar, filtrar e mover colunas preserva os índices de origem. Enter salva a célula, Esc cancela e sair dela confirma a edição. `visible_rows` retorna os índices de origem em ordem de exibição. A tabela só cria linhas visíveis.

```rust
use zest::{extras::{Column, DataGrid, Date, DatePicker, Plot}, prelude::*};

let mut grid = DataGrid::new("Orders", [Column::new("Stock").sortable(), Column::new("Run")]);
grid.push(["Linen", "120"]);
grid.push(["Hemp", "80"]);
let mut picker = DatePicker::new(Date::from_ymd_opt(2026, 12, 1).unwrap()).range();
let mut plot = Plot::new(vec![120., 80.]).bars();
let mut ctx = Context::new();
ctx.frame(FrameInput::new(720., 850.), |ui| {
    grid.show(ui, "orders", 220.);
    if picker.show(ui, "ship") && let Some((start, end)) = picker.selection() {
        ui.label(format!("{start} to {end}"));
    }
    plot.show(ui, "Copies", 120.);
})?;
# Ok::<(), UiError>(())
```

Omita `.range()` para um único dia e `.bars()` para um gráfico de linhas. Selecione uma amostra com o ponteiro ou as setas e leia `plot.selection()`. Valores não finitos deixam lacunas que as setas ignoram.

## Inspecionar dados e editar código

O recurso `widgets` inclui `Inspect` e `CodeEditor`. Os controles derivados usam nomes de campo como chaves estáveis. Use `#[inspect(name = "...")]` para trocar o rótulo ou `#[inspect(skip)]` para excluir campos do inspetor. Há implementações para booleanos, números, cores, strings e buffers de texto. Campos de string preservam a seleção e o histórico de desfazer enquanto visíveis. Estruturas aninhadas podem implementar ou derivar a mesma trait.

```rust
use zest::prelude::*;

#[derive(Inspect)]
struct Material {
    color: Color,
    #[inspect(name = "Surface roughness")]
    roughness: f32,
    enabled: bool,
}

fn properties(ui: &mut Ui<'_>, material: &mut Material, source: &mut TextBuffer) {
    if ui.inspect(material) {
        ui.request_repaint();
    }
    ui.add(CodeEditor::new(source).height(280.).completions(["Color", "Material"]));
}
```

O editor exibe números de linha e realce de sintaxe de Rust. As sugestões por prefixo vêm de palavras-chave, nomes do documento e símbolos fornecidos pelo aplicativo. A edição e o desfazer usam o buffer de texto comum.

## Texto rico, notificações e arrastar e soltar

```rust
use std::time::Duration;
use zest::{extras::{DragDrop, RichText, Toast}, prelude::*};

fn view(ui: &mut Ui<'_>, drag: &mut DragDrop<u32, u32>, toast: &mut Toast) {
    let source = ui.button("Invoice 42");
    drag.source(&source, || 42);
    let target = ui.button("Archive");
    drag.target(ui, &target, 1);
    if let Some((folder, item)) = drag.finish(ui) {
        toast.push(format!("Moved {item} to folder {folder}"), Duration::from_secs(3));
    }
    let help = RichText::new()
        .styled("Tip ", Font::new(14., 600), ui.theme().colors.accent)
        .text("Drag an invoice or ").link("open help", "help");
    if help.show(ui, "tip") == Some("help") {
        toast.push("Drop on Archive to move an invoice", Duration::from_secs(4));
    }
    toast.show(ui, "notifications");
}
```

Preserve o estado do arraste e a fila de avisos entre quadros. Registre destinos e origens em qualquer ordem e chame `finish` uma vez. Esc cancela o arraste. Links no texto rico retornam o destino ao aplicativo para tratamento. Avisos temporários ficam dentro da janela. Para solicitar uma notificação do sistema, use os [serviços de desktop](widgets.md#decoração-de-janelas-e-serviços-do-desktop).

O recurso opcional `dialogs` reexporta `zest::extras::FileDialog` e `AsyncFileDialog` no Windows, macOS e Linux. Por exemplo, chame `FileDialog::new().pick_folder()` após o clique de um botão. O cancelamento retorna `None`. O [exemplo do Studio](../../demos/gallery/examples/studio.rs) usa filtros de arquivo e ações explícitas para abrir e salvar.
