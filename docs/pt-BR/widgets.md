# Widgets do Zest, entrada e integração com wgpu

[Zest](README.md) · [Documentação](index.md) · [English](../widgets.md) · [Русский](../ru/widgets.md) · [简体中文](../zh-CN/widgets.md) · [Español](../es/widgets.md) · [日本語](../ja/widgets.md) · **Português (Brasil)**

**Nesta página** · [Como funciona um quadro](#como-funciona-um-quadro) · [Identidade e entrada](#identidade-e-entrada) · [Layout e widgets personalizados](#layout-e-widgets-personalizados) · [Editores, imagens e tarefas em segundo plano](#editores-imagens-e-tarefas-em-segundo-plano) · [Listas e testes sem janela](#listas-e-testes-sem-janela) · [Integração com um aplicativo wgpu](#integração-com-um-aplicativo-wgpu) · [Grade e estilos de controles](#grade-e-estilos-de-controles) · [Painéis, imagens e efeitos](#painéis-imagens-e-efeitos) · [Decoração de janelas e serviços do desktop](#decoração-de-janelas-e-serviços-do-desktop)

Ative `desktop` para uma janela nativa. Use `widgets` para gerar quadros apenas na CPU ou `widgets,gpu` para integrar a interface a um renderizador existente. Adicione os recursos opcionais exigidos pelos exemplos, como `images` e `shell`. Veja a [tabela de recursos do Cargo](reference.md#escolha-dos-recursos).

## Como funciona um quadro

[Várias janelas](#várias-janelas)

Os dados pertencem ao aplicativo. Cada janela mantém um `Context` para entrada, identidades, layout, caches de texto e animações. Um `Ui` existe apenas durante uma declaração da interface. Um `Frame` é dono do snapshot do layout, dos comandos de desenho em ordem e das texturas visíveis na CPU. Por isso ele pode continuar existindo após a próxima declaração.

```no_run
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut name = TextBuffer::new("Zest");
    let mut greeting = String::new();
    run("Hello", move |ui| {
        ui.heading("Welcome");
        let submitted = ui.text_edit(&mut name, "Your name").submitted();
        let clicked = ui.primary_button("Say hello").clicked();
        if submitted || clicked {
            greeting = format!("Hello, {}!", name.text());
        }
        ui.label(&greeting);
    })
}
```

Use `run_with(WindowOptions::new("Title"), context, view)` para ajustar o tamanho inicial, o tamanho mínimo, o backend gráfico e o painel raiz. Para definir o ícone da janela nativa, atribua `Some(zest::desktop::WindowIcon::from_rgba(pixels, width, height)?)` a `options.icon` e passe pixels RGBA8 contíguos com alfa não pré-multiplicado. O Windows também usa o ícone na barra de tarefas. Plataformas com ícone único para o aplicativo usam os metadados do pacote ou do inicializador.

`ui.close()` solicita uma saída normal. `ui.minimize()` minimiza a janela no desktop ou envia a tarefa do Android para segundo plano. Ao incorporar a interface, o host pode ler as duas solicitações em `Frame`. Esses sinalizadores valem por um quadro e o fechamento tem prioridade. O loop no desktop fica suspenso quando ocioso. Para animações ou respostas temporizadas, solicite um quadro futuro com `ui.request_repaint_after(duration)`.

A exibição é executada uma vez por construção. Garanta que a declaração de cada widget seja executada sempre que ele deva existir. Por exemplo, obtenha a resposta do botão antes de combiná-la com outra condição. A avaliação em curto-circuito de `a || ui.button(...).clicked()` pode omitir o botão por um quadro. As alterações nos dados afetam os controles declarados depois na mesma closure. As edições integradas solicitam outro quadro para atualizar os elementos irmãos anteriores. Chame `ui.request_repaint()` quando a sua lógica precisar do mesmo comportamento.

### Várias janelas

Chame `run_windows` uma vez na thread principal. Cada `DesktopWindow` tem contexto, dispositivo de GPU e programação de redesenho próprios. Compartilhe os dados do aplicativo explicitamente. Por exemplo, um botão em uma janela pode reativar outra que esteja ociosa.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```no_run
use std::cell::Cell;
use zest::prelude::*;

let count = Cell::new(0_u32);
let preview = Context::new();
let signal = preview.repaint_signal();
let edit = DesktopWindow::new(WindowOptions::new("Tools"), Context::new(), |ui| {
    if ui.button("Add item").clicked() {
        count.set(count.get() + 1);
        signal.request();
    }
});
let view = DesktopWindow::new(WindowOptions::new("Preview"), preview, |ui| {
    ui.label(format!("Items  {}", count.get()));
});
run_windows([edit, view])?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Ao fechar qualquer uma das janelas, a outra continua funcionando. Um `RepaintSignal` mantém uma referência fraca. Seu método `request()` retorna false quando o contexto deixa de existir. `DesktopWindow::with_gpu` também passa um `&mut FrameRenderer` ao callback. A [prévia de materiais](../../demos/workbench/src/gpu.rs) usa esse recurso para renderizar em uma textura. Use `gpu.renderer().id()` como chave de cache dos objetos de GPU. Quando `RendererId` mudar, recrie os pipelines e registre as texturas novamente, mesmo que o adaptador da GPU seja o mesmo.

Quando o wgpu informa a perda do dispositivo, o gerenciador da janela preserva o estado do aplicativo e dos widgets, substitui o renderizador e reconstrói a interface no novo dispositivo. A entrada já processada pelo quadro é consumida uma única vez. O novo renderizador precisa apresentar um quadro com sucesso antes de outra tentativa de recuperação. Erros retornados pelo aplicativo, inclusive falhas de validação sem perda do dispositivo, são propagados para quem fez a chamada.

## Identidade e entrada

[Menus e atalhos](#menus-e-atalhos) · [Menus aninhados](#menus-aninhados) · [Ponteiro e toque](#ponteiro-e-toque) · [Barras do sistema e teclados virtuais](#barras-do-sistema-e-teclados-virtuais) · [Soltar arquivos](#soltar-arquivos)

Os controles estáticos são identificados pelo local da chamada no código-fonte e pelo caminho de identidades ao redor. Em loops e funções auxiliares chamadas de vários pontos, use `add_keyed` ou `push_id` com identificadores estáveis do modelo de dados. Os rótulos podem mudar sem perder o foco. Repetir um ID sob o mesmo pai faz a reconciliação falhar. A remoção de um nó descarta seu estado de interação. Um `SemanticTarget` obtido antes da remoção não pode atuar sobre outra instância criada depois com a mesma chave.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let entries = [(51, "Olive"), (72, "Lemon")];
let mut selected = 51;
let frame = ctx.frame(Size::new(420.0, 220.0), |ui| {
    for (id, name) in entries {
        let row = Button::new(name).selected(selected == id);
        if ui.add_keyed(id, row).clicked() {
            selected = id;
        }
    }
})?;
assert!(frame.stats.textures > 0);
# Ok::<(), zest::widgets::UiError>(())
```

- `clicked()` abrange a liberação do ponteiro e a ativação por teclado ou por ação semântica. `activations()` preserva as origens quando várias ações chegam juntas.
- `changed()` indica uma alteração no valor associado. `submitted()` informa que Enter foi pressionado em um editor de uma linha. `input_rejected()` indica um limite de tamanho.
- `has_focus()`, `hovered()`, `pressed()` e `rect` refletem a geometria do último processamento de entrada. Para obter o retângulo recém-calculado, use `frame.layout.bounds(&id)`.
- `ui.enabled(false, |ui| ...)` desativa um ramo inteiro. `ui.modal` cria uma caixa de diálogo no nível da janela. Declare-a em cada quadro enquanto estiver aberta e omita a declaração para restaurar o foco anterior. Cada janela pode ter uma caixa de diálogo modal de alto nível aberta. Verifique `ui.pressed_outside()` dentro dela para permitir o fechamento ao pressionar o fundo. Uma caixa de combinação no diálogo tem seu próprio escopo de foco aninhado.
- Use Tab e Shift+Tab para percorrer os controles. Os controles deslizantes aceitam as setas, Page Up, Page Down, Home e End. A camada de plataforma cuida das operações de texto simples na área de transferência e da posição da janela de candidatos do IME.

### Menus e atalhos

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut preset = 1;
let mut saved = None;
let save = Shortcut::command('S');
let mut view = |ui: &mut Ui<'_>| {
    ui.combo_box("Quality", &mut preset, ["Draft", "Normal", "Print"]);
    let button = ui.primary_button("Save");
    ui.tooltip(&button, save.to_string());
    if ui.take_shortcut(save) || button.clicked() {
        saved = Some(preset);
    }
};
let viewport = Size::new(380.0, 240.0);
ctx.frame(viewport, &mut view)?;
assert!(ctx.handle_event(Event::Shortcut(save)));
ctx.frame(viewport, view)?;
assert_eq!(saved, Some(1));
# Ok::<(), UiError>(())
```

`ComboBox::new` recebe o índice de seleção e os rótulos. Defina `.placeholder(...)` para quando não houver um índice selecionado. Com a lista aberta, use as setas para navegar. Enter seleciona e Escape fecha a lista. Ao passar o ponteiro, uma dica aparece acima dos recortes normais dos painéis.

Use `menu_button` para ações e `context_menu` em uma resposta existente. Ambos retornam a ação escolhida uma só vez. Declare o menu com seu proprietário a cada quadro. O clique direito aponta para o ancestral registrado mais próximo. A tecla de menu ou Shift+F10 inicia a busca no controle com foco. As setas para cima e para baixo percorrem as opções em ciclo. Home e End vão para a primeira e a última opção disponíveis. Um clique fora consome o evento de pressionamento e fecha o menu.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

let mut app = Harness::new(Context::new(), FrameInput::new(360., 260.), 0u32, |count, ui| {
    let actions = || [
        MenuItem::new("Add", 1),
        MenuItem::new("Reset", 0).enabled(*count != 0),
    ];
    let selected = ui.menu_button("Edit", actions());
    let counter = ui.button(format!("Count {count}"));
    let context = ui.context_menu(&counter, actions());
    match selected.or(context) {
        Some(0) => *count = 0,
        Some(step) => *count += step,
        None => {}
    }
})?;
app.find(Query::new().named("Count 0"))?.context_menu()?;
app.key(Key::Enter)?;
assert_eq!(app.state, 1);
# Ok::<(), zest::widgets::testing::TestError>(())
```

Alterar os rótulos, a ordem, as dicas ou a disponibilidade dos itens fecha o menu e descarta seleções pendentes. Use `MenuItem::key(document_id)` quando os rótulos puderem permanecer iguais após uma mudança de alvo. `hint` exibe um atalho sem vinculá-lo. Um menu de contexto fechado não consome um iterador preguiçoso de entradas.

`Shortcut::command` usa as posições físicas das letras e dos dígitos com Ctrl no Windows e Linux e Command no macOS. As teclas de atalho continuam as mesmas em um layout cirílico. Use `.shift()` para Shift ou `Shortcut::function(6)` para F6. O escopo ativo consome o atalho correspondente uma única vez. Os editores mantêm seus próprios atalhos de área de transferência, seleção e desfazer. A composição do IME suprime as combinações de teclas do aplicativo.

### Menus aninhados

Passe uma árvore de valores `MenuItem` a `ui.menu_bar` para uma barra horizontal, a `ui.vertical_menu` para uma lista vertical permanente ou a `ui.menu_button` ou `ui.context_menu` para um menu flutuante. Só os itens folha têm ações. O menu retorna `Some(action)` uma vez no ponto de declaração. As ações podem tomar emprestados dados do aplicativo sem implementar `Clone`.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

fn commands() -> [MenuItem<&'static str>; 2] {
    [
        MenuItem::submenu("File", [
            MenuItem::submenu("Export", [
                MenuItem::new("PNG", "png"),
                MenuItem::new("SVG", "svg"),
            ]),
            MenuItem::separator(),
            MenuItem::new("Save", "save").enabled(false),
        ]),
        MenuItem::new("Guides", "guides").checked(true),
    ]
}

let mut app = Harness::new(Context::new(), FrameInput::new(860., 480.), None, |chosen, ui| {
    let top = ui.menu_bar(commands());
    let side = ui.panel(Panel::column().width(180.), |ui| ui.vertical_menu(commands()));
    if let Some(action) = top.or(side) {
        *chosen = Some(action);
    }
})?;
let bar = app.find(Query::new().role(SemanticRole::MenuBar))?.target().id().clone();
app.find(Query::new().within(&bar).named("File"))?.focus()?;
for key in [Key::Down, Key::Right, Key::Down, Key::Enter] {
    app.key(key)?;
}
assert_eq!(app.state, Some("svg"));
# Ok::<(), zest::widgets::testing::TestError>(())
```

| Entrada | Resultado |
| --- | --- |
| F10 | Foca o primeiro título disponível na barra. |
| Esquerda / direita na barra | Foca o título anterior ou seguinte. |
| Para baixo / para cima em um título | Abre o primeiro ou o último item filho disponível. |
| Para cima / para baixo na lista vertical | Percorre os comandos disponíveis em ciclo. |
| Direita em um ramo | Abre o ramo e foca o primeiro comando disponível. |
| Enter, espaço, clique ou toque | Abre um ramo ou executa a ação de uma folha e fecha o menu. |
| Esquerda / Escape em um submenu | Volta um nível e restaura o foco no item pai. |
| Mover o ponteiro sobre a barra aberta | Alterna entre ramos sem clicar. |

Os submenus abrem ao lado do item pai e mudam de lado perto da borda. Quando falta espaço, um único painel mostra o nível atual e uma linha para voltar. Painéis longos rolam de forma independente. A navegação por teclado pula ramos vazios, separadores e linhas desativadas. O valor exibido por `.checked(bool)` pertence ao aplicativo. Use `.key(...)` para alvos dinâmicos, inclusive comandos aninhados. Veja o [exemplo interativo](demos.md#menus-aninhados).

### Ponteiro e toque

O host envia posições em pixels lógicos em `Event`. Em uma tela sensível ao toque, use `Event::Touch { id, phase, position }` com um ID estável por contato. Envie `TouchPhase::Start`, os movimentos e depois `End` ou `Cancel`. O gerenciador de desktop já converte esses eventos. Evite gerar um segundo clique do mouse.

O primeiro contato controla o gesto. Um toque é ativado ao soltar. Um movimento de mais de seis pixels lógicos cancela o toque mesmo no limite da rolagem. Arrastar um controle deslizante na horizontal altera o valor. Na vertical, o gesto rola os contêineres ancestrais. Telas de desenho interativas, abas e alças de barras de rolagem recebem os arrastos diretamente.

A movimentação mantém a área de rolagem original mesmo quando linhas são desmontadas. O movimento restante passa para os pais até o limite modal. Contatos adicionais são ignorados, exceto em um `CanvasView`, onde um segundo dedo permite aplicar zoom por pinça e mover a vista.

Envie `Event::Focus(false)` ao perder o foco ou `Event::Cancel` na suspensão. A perda de foco cancela os gestos e a composição pelo IME e bloqueia a entrada do teclado. Envie `Event::Focus(true)` quando a janela voltar a ficar ativa. O Zest só restaura o foco no widget anterior se a instância original ainda estiver visível, habilitada e permitida pelo escopo modal atual. Uma nova instância com a mesma chave não herda a entrada.

### Barras do sistema e teclados virtuais

Mantenha `FrameInput` e todos os eventos de ponteiro nas coordenadas lógicas da janela inteira. Defina em `Context::safe_area` os pixels lógicos reservados em cada borda. O Android faz isso automaticamente. Se o teclado cobrir a barra de navegação, reserve o maior dos dois recuos inferiores. Se o host já tiver reduzido a superfície para excluir uma barra, deixe o recuo dessa borda em zero.

`ui.viewport()` retorna o tamanho útil. `ui.content_rect()` também indica a origem da área na janela. Recuos diferentes de zero recortam a raiz e permitem rolá-la até o campo com foco sem mudar seu ID. Os elementos flutuantes usam o mesmo retângulo útil. O layout do quadro e a saída da GPU continuam cobrindo toda a janela.

```rust
use zest::prelude::*;
let mut ctx = Context::new();
ctx.safe_area = Edges { top: 24., bottom: 288., ..Edges::default() };
let frame = ctx.frame(FrameInput::new(390., 844.), |ui| {
    assert_eq!(ui.content_rect(), Rect::from_xywh(0., 24., 390., 532.));
    ui.label("Above the keyboard");
})?;
assert_eq!(frame.layout.viewport(), Size::new(390., 844.));
# Ok::<(), UiError>(())
```

### Soltar arquivos

`Event::HoveredFile`, `HoveredFileCancelled` e `DroppedFile` transportam eventos nativos de arraste de arquivos. Chame `ui.hovered_files()` para dar retorno visual e `ui.take_dropped_files()` uma vez para receber os caminhos no escopo ativo. Verifique o tipo e o tamanho antes de abrir o arquivo solto. Esses eventos da janela podem chegar enquanto o aplicativo de origem ainda tem o foco do teclado.

## Layout e widgets personalizados

[Cores e controles deslizantes personalizados](#cores-e-controles-deslizantes-personalizados) · [Edição de gradientes](#edição-de-gradientes) · [Efeitos de camada](#efeitos-de-camada) · [Navegação em um documento](#navegação-em-um-documento) · [Animação](#animação)

Os painéis usam pixels lógicos e Flexbox. Uma linha centraliza os filhos no eixo transversal e uma coluna os estica. Use `.grow()` para ocupar o espaço restante, `.wrap()` para permitir quebras de linha, `.scroll()` para uma área de rolagem com recorte e `.absolute(x, y)` para posicionar fora do fluxo normal. As barras de rolagem funcionam nos dois eixos. Ao atingir uma borda interna, o movimento restante da roda passa para o pai. No desktop, Shift+roda do mouse rola na horizontal.

Use `Label::new(title).ellipsize()` para um rótulo de uma linha que possa ser encurtado. Após a composição, o texto cabe na largura atribuída sem dividir um agrupamento de grafemas. O nome completo permanece na árvore semântica. `response.truncated()` indica se houve truncamento no último quadro concluído e `ctx.displayed_label(&response.id)` retorna a string desenhada após o layout. Isso permite mostrar o título inteiro em uma dica ou testar um layout estreito.

```rust
use zest::prelude::*;

struct Gain<'a>(&'a mut f32);

impl Widget for Gain<'_> {
    fn ui(self, ui: &mut Ui<'_>) -> Response {
        ui.column(|ui| {
            ui.caption(format!("Gain  {:.1} dB", self.0));
            ui.add(Slider::new(self.0, -24.0..=6.0).named("Gain").step(0.5))
        })
    }
}

let mut ctx = Context::new();
let mut gain = -3.0;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let card = Panel::column().padding(12.0).radius(10.0)
        .shadow(Shadow::new(18., Color::BLACK.alpha(72).linear()).offset(0., 5.))
        .background(ui.theme().colors.surface);
    ui.panel(card, |ui| { ui.add(Gain(&mut gain)); });
})?;
# Ok::<(), zest::widgets::UiError>(())
```

`Panel::shadow` projeta a silhueta arredondada do painel atrás do fundo. Só os ancestrais recortam a sombra. Ela não afeta o layout, a rolagem nem a detecção de acertos. O raio de desfoque é a distância em pixels lógicos na qual o peso do filtro chega a zero. Em uma área de desenho personalizada, chame `painter.shadow(bounds, radius, shadow)` antes do preenchimento. O shader avalia o filtro com uma instância no mesmo lote das formas comuns, sem textura intermediária.

Use `ui.region` quando o próprio widget composto precisar de função semântica, foco ou ativação. Os cliques em controles aninhados pertencem ao controle aninhado.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut pinned = false;
ctx.frame(Size::new(380.0, 180.0), |ui| {
    let props = SemanticProperties::default().named("Brushes").test_id("brushes");
    let (row, _) = ui.region(
        "brushes", Panel::row().gap(12.0), SemanticRole::Row, props,
        |ui, _| {
            ui.label("Brushes");
            ui.checkbox(&mut pinned, "Pin");
        },
    );
    if row.clicked() {
        ui.label("Selected brushes");
    }
})?;
# Ok::<(), UiError>(())
```

`ui.canvas` recebe um nome, um estilo, um sinalizador de interação e uma closure de desenho. Mova os dados necessários para dentro da closure. O Zest a chama após o layout, com o recorte efetivo já aplicado. Use `CanvasInfo::bounds` para as coordenadas locais e o `Response` retornado para as posições e a captura do ponteiro e para as teclas. `Color::rgb` aceita sRGB compactado. Chame `.linear()` para as primitivas de desenho. As linhas têm pontas arredondadas e os retângulos arredondados aceitam borda interna. Veja [controls.rs](../../demos/gallery/src/controls.rs) e [canvas.rs](../../demos/gallery/src/canvas.rs).

`Panel::radius` arredonda o fundo e a borda. Use `Panel::clip_rounded` para recortar também o conteúdo filho, a área de detecção do ponteiro e as barras de rolagem. Isso ativa a rolagem se o conteúdo transbordar. `Image::radius` acompanha a área visível da imagem após o ajuste. Para um retrato circular, combine um tamanho quadrado, `ImageFit::Cover` e um raio de metade do lado. Em áreas de desenho personalizadas, chame `Painter::with_rounded_clip` em camadas individuais. Veja o [seletor de cores](../../demos/gallery/src/images.rs).

Comece com `Theme::light()`, `Theme::dark()` ou `Theme::high_contrast()`. Defina `context.theme` antes do primeiro quadro. `ui.set_theme` agenda uma mudança de tema da janela para o quadro seguinte e `ui.with_theme` muda o tema de uma subárvore na declaração atual. Atribua `Duration::ZERO` a `theme.transition` para desativar as transições integradas e `ui.animate`.

### Cores e controles deslizantes personalizados

Mantenha `ColorPicker` junto aos seus dados. Use `.opaque()` para ocultar a opacidade. O seletor lembra a matiz no cinza e no preto. Durante uma edição incompleta, `color()` preserva o último valor válido e `has_valid_input()` pode controlar a disponibilidade do botão Salvar. `set_color` substitui o rascunho quando o usuário escolhe outra amostra de cor.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
let mut picker = ColorPicker::new("Ink", Color::rgb(0x8046ec));
let mut value = 0.4;
ctx.frame(Size::new(360., 440.), |ui| {
    if ui.add(&mut picker).changed() {
        let ink = picker.color();
        assert_eq!(Color::from_hex(&ink.to_hex()), Some(ink));
    }
    let ink = picker.color();
    ui.add(Slider::new(&mut value, 0.0..=1.0).named("Strength").paint(move |p, info| {
        let track = info.track(12.);
        if !track.is_empty() {
            p.gradient(LinearGradient::horizontal(
                track, Color::BLACK.linear(), ink.linear()
            ).radius(6.))?;
        }
        p.circle(info.thumb(), 8., info.canvas.theme.colors.text.linear())
    }));
})?;
# Ok::<(), UiError>(())
```

No campo de cor, as setas ajustam a saturação e o valor. Segure Shift para aumentar o passo. Home e End definem a saturação mínima e máxima. Page Down e Page Up selecionam preto e brilho máximo. Matiz e opacidade usam controles deslizantes comuns. `Slider::paint` muda apenas a aparência. Ele recebe o valor limitado ao intervalo, a fração, o layout, o estado e o mesmo eixo usado pela entrada do ponteiro.

`Color::from_hex` lê `#RRGGBB` e `#RRGGBBAA` com o alfa no final. O seletor também aceita valores sem `#`. `SrgbGradient::new(bounds, corners)` recebe quatro cores em bytes sRGB na ordem superior esquerda, superior direita, inferior esquerda e inferior direita. Desenhe com `p.srgb_gradient(...)` para obter um gradiente igual ao do campo de cor. `p.gradient(...)` interpola duas paradas no espaço de luz linear.

### Edição de gradientes

`ui.gradient_panel` aplica um [gradiente com várias paradas](paths.md#gradientes-com-várias-paradas) a um painel. Ele substitui o fundo e respeita o raio dos cantos, a borda, a sombra e a transformação existentes. Em uma área de desenho, use `p.fill_gradient(bounds, radius, &fill)`.

```rust
use zest::prelude::*;

let fill = Gradient::angled(35_f32.to_radians(), [
    (0., Color::rgb(0x283782)),
    (0.4, Color::rgb(0x11d6d1)),
    (1., Color::rgb(0xffec99)),
]);
let mut editor = GradientEditor::new("Sky", fill)?;
let mut picker = ColorPicker::new("Stop", editor.selected_color());
let mut ctx = Context::new();
ctx.frame(FrameInput::new(440., 580.), |ui| {
    let selection = (editor.selected(), editor.gradient().stops().len());
    ui.add(&mut editor);
    if selection != (editor.selected(), editor.gradient().stops().len())
        || picker.color() != editor.selected_color()
    {
        picker.set_color(editor.selected_color());
    }
    if ui.add(&mut picker).changed() {
        editor.set_selected_color(picker.color());
    }
    let panel = Panel::column().height(120.).radius(14.);
    ui.gradient_panel(panel, editor.gradient(), |_| {});
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Mantenha os dois editores no estado do aplicativo. A faixa mostra as paradas da esquerda para a direita em todos os tipos de preenchimento. Toque em um marcador para selecioná-lo. Arraste-o ou toque em um espaço vazio para movê-lo. Shift+clique adiciona a cor amostrada.

Page Up e Page Down selecionam uma parada vizinha. As setas movem a parada em 1% ou 10% com Shift. Home e End a levam às extremidades. Enter insere uma parada no maior intervalo. Delete remove uma parada se houver mais de duas. O intervalo semântico do controle deslizante vai de 0 a 100.

`Response::changed()` informa as edições da faixa, inclusive mudanças na ordem das paradas. Leia `selected()` para acompanhar a seleção separadamente. O [exemplo da Gallery](../../demos/gallery/src/gradients.rs) adiciona botões de toque para percorrer, inserir e remover paradas e exporta uma expressão Rust para o preenchimento.

### Efeitos de camada

`Ui::layer_panel` compõe em conjunto a sombra, o fundo, os filhos, os anéis de foco e as barras de rolagem do painel. É possível esmaecer o painel inteiro mantendo o contraste entre o texto e o próprio fundo antes da composição.

```rust
use zest::prelude::*;

fn preview(ui: &mut Ui<'_>, opacity: f32) {
    let effect = Layer::opacity(opacity).saturation(0.4);
    let panel = Panel::column().background(Color::WHITE).padding(12.);
    ui.layer_panel(panel, effect, |ui| {
        ui.label("Preview");
        ui.button("Open");
    });
}
```

Chame `ui.set_layer(&id, effect)` com o ID de um painel com chave ou o ID da resposta de um controle para aplicar um efeito a uma subárvore existente. A última configuração de cada ID no quadro prevalece. Alterar só essas configurações preserva o layout, a semântica e a entrada, mesmo com opacidade zero. Use `ui.enabled(false, …)` se quiser desativar a entrada ou omita a subárvore para removê-la da vista. Veja a [ordem de composição e os intervalos](paths.md#camadas-isoladas) e o [exemplo interativo](demos.md#misturador-de-camadas).

### Navegação em um documento

Mantenha um `CanvasView` no estado do aplicativo para cada área de visualização interativa. O centro usa coordenadas do documento. O zoom é o número de pixels lógicos por unidade do documento. A conversão de DPI é independente. O [mapa de transporte](../../demos/gallery/src/map.rs) mostra como descartar partes não visíveis de uma grade regular, selecionar uma estação e desenhar rótulos.

```rust
use zest::prelude::*;

fn map(ui: &mut Ui<'_>, camera: &mut CanvasView) {
    let label = ui.canvas_text("Origin", ui.theme().body).unwrap();
    let style = Style { height: Length::Px(280.), ..Default::default() };
    ui.canvas_view("Document grid", style, camera, move |p, info, view| {
        let origin = Point::new(0., 0.);
        let step = Size::new(64., 64.);
        let (cols, rows) = view.visible_cells(origin, step, 1_000, 1_000);
        for y in rows {
            for x in cols.clone() {
                let dot = Point::new(x as f64 * step.width, y as f64 * step.height);
                p.circle(view.transform.map(dot), 2., info.theme.colors.muted.linear())?;
            }
        }
        label.paint(p, view.transform.map(origin), info.theme.colors.text)
    });
}

let mut ctx = Context::new();
let mut camera = CanvasView::default();
camera.set_zoom_range(0.5, 4.);
ctx.frame(FrameInput::new(520., 360.), |ui| map(ui, &mut camera))?;
# Ok::<(), UiError>(())
```

Arraste ou use as setas para mover a vista. Shift aumenta o passo das setas. Page Up e Page Down aplicam o zoom no centro. Ctrl+roda do mouse (Command no macOS) aplica o zoom sob o ponteiro. Um gesto com dois dedos pode mover o foco enquanto altera a escala. A roda sem modificadores rola o painel ao redor. O host que incorpora a interface pode enviar `Event::Zoom { position, factor }` diretamente.

`CanvasProjection::visible` é um retângulo que engloba a área visível do documento com margem, adequado para consultar um índice. O desenhista aplica todo o recorte, inclusive o dos ancestrais arredondados. Para selecionar pela posição de entrada, chame `camera.project(bounds, bounds)` com os limites anteriores da resposta e aplique `projection.inverse.map(point)`. A chamada programática a `pan` recebe um deslocamento lógico. `zoom_at` mantém fixa a posição do documento sob a âncora indicada mesmo nos limites configurados.

Prepare `ui.canvas_text` a cada quadro antes da closure de desenho adiado. Ele retorna o tamanho natural e usa o mesmo cache de composição e o mesmo atlas de texto que os rótulos comuns. Desenhe em várias posições e tonalidades sem criar novos nós de cena. Em documentos longos, prepare apenas os rótulos visíveis. Forneça nomes semânticos e controles equivalentes para o conteúdo interativo importante.

### Animação

`ui.animate(key, target, transition)` retorna o escalar atual. Uma chave nova começa no valor de destino. Cada mudança seguinte, inclusive uma inversão, continua a partir do valor em `FrameInput::time`. As chaves pertencem ao painel atual e ao escopo de `push_id`. Dê uma chave única a cada trilha. Ao concluir um quadro com sucesso, as trilhas omitidas são descartadas.

```rust
use zest::prelude::*;

fn activity(ui: &mut Ui<'_>, busy: bool) {
    let t = ui.animate("status", if busy { 1. } else { 0. }, Transition::SPRING);
    let colors = ui.theme().colors;
    let tint = colors.muted.mix(colors.accent, t.clamp(0., 1.));
    ui.canvas("", Style { height: Length::Px(32.), ..Default::default() },
        false, move |p, info| {
            let origin = info.bounds.origin;
            let center = Point::new(origin.x + 16., origin.y + 16.);
            p.circle(center, 5. + 4. * t.clamp(0., 1.), tint.linear())
        });
}
```

`Transition::linear` e `smooth` recebem uma duração. `cubic_bezier` recebe uma duração e dois pontos de controle. A mola mantém a velocidade quando o destino muda. `Transition::spring(2.5, 0.72)` especifica a frequência em Hz e a razão de amortecimento. Os construtores com validação retornam `None` para entradas inválidas. Molas podem ultrapassar o destino. Use o resultado no desenho para reaproveitar o layout ou passe-o a um método de ajuste de tamanho se os controles ao redor precisarem se mover. O host deve respeitar `Frame::repaint_after` até a transição se estabilizar. O [editor de curvas](../../demos/gallery/src/canvas.rs) demonstra os dois modos de temporização.

## Editores, imagens e tarefas em segundo plano

[Imagens](#imagens) · [Tarefas em segundo plano](#tarefas-em-segundo-plano)

`TextBuffer` preserva a seleção, o histórico de desfazer e o texto em composição pelo IME. `TextEdit` toma o buffer emprestado durante a declaração. `.multiline(height)` ativa a quebra de linha e a rolagem interna. `.byte_limit(n)` limita o tamanho após a substituição. Uma inserção acima do limite é rejeitada por inteiro. O mecanismo de composição aceita até 64 KiB de UTF-8 por parágrafo, inclusive o texto inicial. Alterar apenas a seleção reutiliza os bitmaps existentes. Ao redistribuir parágrafos longos, a geometria completa é mantida e apenas os blocos visíveis são rasterizados.

Os widgets incluem Noto Sans e Noto Sans Arabic por padrão. Para escolher outras fontes, passe dados de fontes confiáveis a `Context::with_fonts(&[font_bytes, fallback_bytes])`. Ao usar `zest-widgets` diretamente, você pode desativar os recursos padrão para omitir as fontes incorporadas. As fontes incluídas cobrem os idiomas mostrados na galeria. Outros sistemas de escrita podem exigir mais famílias de fontes alternativas.

### Imagens

```rust
use zest::prelude::*;

let pixels = ImageData::from_rgba8(2, 1, vec![255, 0, 0, 255, 0, 255, 0, 255])?
    .with_filter(ImageFilter::Linear);
let mut ctx = Context::new();
let frame = ctx.frame(Size::new(350.0, 180.0), |ui| {
    ui.row(|ui| {
        ui.add(Image::new(&pixels).width(100.0).alt("Two color swatch"));
        ui.add(Image::new(&pixels).size(70.0, 70.0).fit(ImageFit::Cover).radius(35.));
    });
})?;
assert_eq!(frame.stats.textures, 1);
# Ok::<(), Box<dyn std::error::Error>>(())
```

Crie `ImageData` uma única vez e guarde-o no aplicativo. Os clones compartilham os mesmos bytes e a identidade de envio. Em uma área de desenho própria, chame `ui.image_id(&pixels)` durante a declaração e passe o resultado a `zest::paint::Image::new` no callback de desenho. Os quadros na CPU retêm seus recursos independentemente da GPU.

O filtro padrão `ImageFilter::Nearest` preserva os texels originais. Escolha `ImageFilter::Linear` no recurso para suavizar uma imagem redimensionada. Antes da filtragem, o renderizador multiplica RGB pelo alfa no espaço de luz linear para que os vizinhos transparentes não alterem a cor da borda visível.

O recurso na CPU continua em sRGB com alfa não pré-multiplicado. Mudar o filtro cria outra identidade de envio. Guarde o valor retornado entre quadros. Veja [images.rs](../../demos/gallery/src/images.rs).

Para uma textura do mesmo dispositivo, `FrameRenderer::register_filtered` aceita um `wgpu::FilterMode`. O host controla o formato e o conteúdo dos pixels. Se os valores RGB lineares da textura já estiverem multiplicados pelo alfa, use `Image::from_texture(id, width, height).premultiplied()`. Em uma área de desenho própria, defina `zest::paint::Image::premultiplied` nessa imagem. A tonalidade usa sempre uma cor não pré-multiplicada.

### Tarefas em segundo plano

Para trabalho assíncrono, obtenha `ui.repaint_signal()` e mova-o para a tarefa em segundo plano. Chame `signal.request()` após enviar uma mensagem para o aplicativo. Se um carregamento puder ser substituído por outro, use `AsyncResource::begin` para obter um produtor de uso único. Na thread da interface, `poll` publica o resultado mais recente sem esperar.

```no_run
use zest::prelude::*;

let mut file = AsyncResource::<String, std::io::Error>::new();
run("Background file", move |ui| {
    if ui.button("Read file").clicked() {
        let request = file.begin(ui.repaint_signal());
        std::thread::spawn(move || {
            if !request.is_cancelled() {
                request.finish(std::fs::read_to_string("notes.txt"));
            }
        });
    }
    match file.poll() {
        LoadState::Loading => { ui.caption("Reading…"); }
        LoadState::Ready(text) => { ui.label(format!("{} bytes", text.len())); }
        LoadState::Failed(error) => { ui.label(error.to_string()); }
        _ => {}
    }
})?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

O aplicativo escolhe o executor. Uma nova solicitação substitui o produtor anterior. O cancelamento é cooperativo. Descartar um produtor que ainda não terminou desperta o consumidor com `LoadState::Cancelled`.

## Listas e testes sem janela

[Como controlar um aplicativo sem janela](#como-controlar-um-aplicativo-sem-janela)

`ListLayout::fixed` usa espaço de armazenamento constante. `ListLayout::variable` recebe as alturas das linhas e faz busca binária sobre somas acumuladas. O construtor de linhas só é chamado para a faixa visível e a margem de linhas extras. Mantenha dados e seleções fora das linhas.

Use `scroll_to` para montar um registro fora da tela antes de focá-lo ou consultá-lo. `reveal` rola apenas o suficiente para mostrar a linha. `index_at` mapeia uma posição no conteúdo para uma linha. Para preservar a vista após inserções ou mudanças de altura, salve a primeira chave visível e o deslocamento em pixels do último `ListRange`.

```rust
use zest::prelude::*;

let keys = [10, 20, 30];
let old = ListLayout::variable([24.0, 40.0, 36.0]).unwrap();
let range = old.range(26.0, 60.0);
let anchor = old.anchor(range.offset, |i| keys[i]).unwrap();
assert_eq!(anchor, ListAnchor { key: 20, offset: 2.0 });
let updated = [5, 10, 20, 30];
let mut list = ListLayout::variable([28.0, 24.0, 40.0, 36.0]).unwrap();
assert!(list.restore(&anchor, |key| updated.iter().position(|k| k == key)));
let mut ctx = Context::new();
ctx.frame(Size::new(300.0, 180.0), |ui| {
    let range = list.show(ui, "list", 60.0, |i| updated[i], |ui, i| {
        ui.label(updated[i].to_string());
    });
    assert_eq!(range.offset, 54.0);
})?;
# Ok::<(), UiError>(())
```

A mesma vista funciona em um teste sem criar uma janela.

```rust
use zest::{prelude::*, semantics::SemanticQuery};

let mut ctx = Context::new();
let mut list = ListLayout::fixed(100_000, 42.0).unwrap();
list.scroll_to(99_999);
let mut selected = None;
let mut view = |ui: &mut Ui<'_>| {
    list.show(ui, "rows", 210.0, |i| i, |ui, i| {
        if ui.selectable(selected == Some(i), format!("Row {i}")).clicked() {
            selected = Some(i);
        }
    });
};
let viewport = Size::new(340.0, 300.0);
ctx.frame(viewport, &mut view)?;
let last = ctx.semantics().find_target(SemanticQuery::new().named("Row 99999"))?;
assert!(ctx.activate(&last));
ctx.frame(viewport, view)?;
assert_eq!(selected, Some(99_999));
# Ok::<(), Box<dyn std::error::Error>>(())
```

Use `ctx.focus`, `ctx.set_value`, `ctx.scroll` e `ctx.type_text` com alvos semânticos ainda válidos. As consultas aceitam filtros por função, nome, ID de teste, valor, disponibilidade e escopo. `ctx.semantic_view()` combina o estado com os limites e recortes atuais. Essa API de inspeção funciona sem um adaptador nativo de acessibilidade.

### Como controlar um aplicativo sem janela

O ambiente de testes recebe o estado normal do aplicativo e uma função de vista. O relógio e a área de transferência são locais ao teste. `click` e `tap` enviam eventos reais de ponteiro ou toque ao centro da parte visível de um controle. Eles falham se outro controle receberia o gesto. `activate`, `focus`, `type_text`, `select_text`, `replace_text`, `scroll` e `set_value` usam a instância semântica encontrada. Os deslocamentos da seleção são dados em bytes UTF-8 nos limites dos grafemas. Digitar substitui o intervalo selecionado.

```rust
use zest::{prelude::*, widgets::testing::{Harness, Query}};

#[derive(Default)]
struct Form { name: TextBuffer, saved: String }

impl Form {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        ui.text_edit(&mut self.name, "Name");
        if ui.button("Save").clicked() {
            self.saved = self.name.text().into();
        }
    }
}
let mut app = Harness::new(
    Context::new(), FrameInput::new(360., 240.), Form::default(), Form::ui,
)?;
app.find(Query::new().named("Name"))?.replace_text("Tina")?;
app.find(Query::new().named("Name"))?.select_text(zest::text::Selection::new(0, 1))?;
app.find(Query::new().named("Name"))?.type_text("L")?;
app.find_visible(Query::new().named("Save"))?.tap()?;
assert_eq!(app.state.saved, "Lina");
# Ok::<(), zest::widgets::testing::TestError>(())
```

Após uma ação, o ambiente processa os redesenhos imediatos até um limite. `advance` controla o tempo decorrido, `resize` muda a área de visualização e o DPI, e `step` processa um lote gravado de eventos em exatamente um quadro. Use `frame` para inspecionar o último layout e a lista de exibição. `find` exige uma única correspondência e `find_visible` aplica primeiro limites retangulares conservadores. Cliques e toques também verificam os cantos arredondados no ponto de contato real. Veja os [cenários do diário](../../demos/adaptive/src/tests.rs).

## Integração com um aplicativo wgpu

[Máscaras de glifos](#máscaras-de-glifos) · [Atlas de texto](#atlas-de-texto) · [Pressão de memória](#pressão-de-memória)

Use os tipos reexportados por `zest::gpu::wgpu`. Crie um `FrameRenderer` por integração com dispositivo e um `Context` por vista. Para capturas independentes, crie a ponte com `Renderer::headless(Default::default())?`.

```rust
use zest::{gpu::{FrameRenderer, Renderer, RenderError, wgpu}, prelude::*};

fn attach(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    format: wgpu::TextureFormat,
) -> Result<(Context, FrameRenderer), RenderError> {
    let mut ctx = Context::new();
    ctx.theme.colors.background = Color::TRANSPARENT;
    let gpu = Renderer::from_device(device, queue, format)?;
    Ok((ctx, FrameRenderer::new(gpu)))
}

fn overlay(
    renderer: &mut FrameRenderer,
    frame: &Frame,
    pass: &mut wgpu::RenderPass<'_>,
) -> Result<(), RenderError> {
    let bundle = renderer.bundle(frame)?;
    pass.execute_bundles([&bundle]);
    Ok(())
}
```

Use uma passagem com um único destino de cor compatível e sem anexo de profundidade ou estêncil. `from_device` espera uma amostra. Para MSAA 4×, use `Renderer::from_device_with_samples(device, queue, format, 4)` e faça a resolução das amostras na passagem do host. Desenhe primeiro o conteúdo do host ou carregue um anexo existente. Executar um pacote redefine as vinculações da passagem. Configure-as de novo antes dos próximos desenhos do host. Um pacote sem mudanças pode ser reproduzido. Registre texturas dinâmicas do mesmo dispositivo com `renderer.register_texture` e `Image::from_texture`. Veja o [teste de composição na GPU](../../demos/gallery/src/gpu_checks.rs).

O desenho direto de imagens amostra as texturas em cada reprodução. `bundle` resolve as camadas e o desfoque de fundo durante a gravação e envia de imediato as passagens extras. Para uma câmera ao vivo, um quadro de vídeo ou outra textura do host dentro de uma camada, use `prepare_bundle` uma vez e chame `encode` em cada quadro antes de abrir a passagem do host. O host pode gerar a entrada no mesmo codificador de comandos.

```rust
use zest::gpu::{PreparedBundle, wgpu};

fn draw(
    ui: &PreparedBundle,
    encoder: &mut wgpu::CommandEncoder,
    target: &wgpu::TextureView,
) {
    let bundle = ui.encode(encoder);
    let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: target,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Load,
                store: wgpu::StoreOp::Store,
            },
        })],
        ..Default::default()
    });
    pass.execute_bundles([bundle]);
}
```

Este exemplo usa um destino de amostra única. Reutilize o pacote preparado enquanto o layout, os comandos de desenho e as identidades das texturas não mudarem. Termine de codificar a saída de um quadro antes de atualizar os recursos intermediários desse pacote.

O host fornece em `FrameInput` as coordenadas lógicas do ponteiro e um relógio crescente. Encaminhe os valores `Event` para `ctx.handle_event`. Quando retornar true, reconstrua a interface antes do próximo evento que dependa da geometria. Configure a área de transferência, o cursor e a região dos candidatos do IME com base em `Frame`.

Use `frame.repaint_after` para o próximo temporizador e `ctx.set_repaint_callback` para despertar o host a partir de uma tarefa em segundo plano. O renderizador enfileira as gravações de imagens durante a preparação. O host envia os próprios comandos codificados, apresenta o quadro e consulta o dispositivo. Ao trocar de dispositivo, refaça a integração e registre novamente as imagens mantidas na GPU.

### Máscaras de glifos

Os pixels de texto são reutilizados em três níveis. O rasterizador da CPU memoriza as máscaras de glifos entre rótulos. Cada parágrafo guarda os blocos de bitmap visíveis. A GPU empacota pequenos bitmaps de texto em um atlas. Ao alterar um rótulo, é possível reaproveitar máscaras individuais mesmo que o parágrafo precise ser composto e desenhado novamente.

`Context::glyph_cache_stats()` informa acertos, falhas, bytes, entradas e o orçamento efetivo na CPU. Use `set_glyph_cache_budget(bytes)` em `Context` ou `Rasterizer` para definir o limite. O cache é limpo quando o limite muda. Por padrão, duas gerações com até 2048 entradas cada compartilham 1 MiB. Entradas grandes demais passam direto pelo cache. Um orçamento zero desativa o cache.

A contagem de bytes inclui as máscaras e as coordenadas de variação das fontes. As fontes, o custo adicional da tabela hash, o layout, os buffers temporários de rasterização e os bitmaps do quadro têm custos separados. O [benchmark de quadros](performance.md) compara os dois modos.

### Atlas de texto

`FrameRenderer::new` reserva um orçamento de quatro páginas RGBA de 512 × 512, alocadas sob demanda. `FrameRenderer::with_text_atlas_budget(gpu, bytes)` arredonda para baixo até um número inteiro de páginas de 1 MiB. Passe zero para desativar o empacotamento. Rótulos de até 512 × 128 pixels podem compartilhar uma página. Blocos grandes, conteúdo que não coube e imagens comuns usam texturas independentes. O orçamento limita apenas as páginas ativas do atlas. Chame `text_atlas_stats()` para verificar entradas, bytes em uso, bytes alocados e orçamento efetivo.

Os espaços são adicionados apenas no fim. O recálculo do layout ou a remoção de entradas pode substituir uma página fragmentada enquanto um pacote gravado ainda referencia os pixels originais. O pacote mantém esses recursos vivos até ser liberado pelo host. As texturas registradas explicitamente continuam refletindo o conteúdo atual do host. Mantenha-as válidas enquanto algum pacote as utilizar.

### Pressão de memória

Ao receber [avisos de memória do winit](https://docs.rs/winit/latest/winit/application/trait.ApplicationHandler.html#method.memory_warning), o host da janela descarta o último quadro e reduz os caches da CPU e da GPU. A entrada e os temporizadores continuam funcionando. O próximo redesenho recria os pixels visíveis.

Em um aplicativo que incorpora o Zest, libere os objetos `Frame` e os pacotes de renderização que não usa mais. Em seguida, chame `ctx.trim_memory()` e o método `renderer.trim_memory()?` de `FrameRenderer`. O contexto preserva fontes, composição, layout, foco, seleção, texto em composição e deslocamentos de rolagem.

O renderizador descarta as imagens enviadas automaticamente, as páginas do atlas, o destino intermediário de MSAA e os buffers reutilizáveis de desenho. Ele libera o armazenamento ocioso de envio sem aguardar a GPU. Não interfere na consulta do dispositivo pelo host nem nas texturas do aplicativo. Um snapshot ou pacote retido continua válido e pode manter seus próprios recursos ativos.

## Grade e estilos de controles

É possível aninhar painéis Flexbox e CSS Grid. Forneça fatias estáticas com valores `Track::Px`, `Track::Percent` (uma fração), `Track::Fr` ou `Track::Auto`. A numeração das linhas da grade começa em 1. Zero indica posicionamento automático. A extensão é medida em trilhas.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(680., 400.), |ui| {
    let grid = Panel::grid(&[Track::Px(180.), Track::Fr(1.)],
                           &[Track::Auto, Track::Auto]).gap(12.);
    ui.panel(grid, |ui| {
        ui.panel(Panel::column().cell(1, 1).span(2, 1), |ui| {
            ui.heading("Document");
        });
        ui.label("Actions");
        let save = Button::new("Save").primary()
            .bg(Color::rgb(0x0067c0)).rounded(12.).padding(16.)
            .shadow(Shadow::medium()).transition(150);
        if ui.add(save).clicked() {
            ui.request_repaint();
        }
    });
})?;
# Ok::<(), UiError>(())
```

`transition` aceita milissegundos e respeita os temas com movimento desativado. As [configurações padrão dos componentes](themes.md) também se aplicam às funções auxiliares dos botões comuns.

## Painéis, imagens e efeitos

Use `Panel::gradient(top, bottom)` para um preenchimento vertical. Um painel de vidro amostra o conteúdo já desenhado no mesmo destino de renderização e aplica uma tonalidade translúcida. Desenhe primeiro o conteúdo que ficará atrás do painel. O desfoque exige trabalho extra da GPU.

```rust
use zest::prelude::*;

let mut ctx = Context::new();
ctx.frame(FrameInput::new(560., 300.), |ui| {
    let colors = ui.theme().colors;
    ui.panel(Panel::column().height(200.).padding(32.)
        .gradient(colors.accent, colors.raised), |ui| {
        ui.panel(Panel::row().radius(10.).padding(12.)
            .glass(9., colors.surface.alpha(160)).rotate(-0.04).scale(0.95), |ui| {
            ui.label("Rotated content");
        });
    });
})?;
# Ok::<(), UiError>(())
```

As transformações preservam o espaço original no layout. Os ângulos são dados em radianos. O snapshot do layout leva em conta as transformações aninhadas na seleção e no recorte. Para um único widget, use `ui.transformed(widget, affine)`.

Com o recurso opcional `images`, decodifique PNG, JPEG, WebP ou SVG em UTF-8 com `ImageData::decode(bytes)`. `ImageData::load(path)` lê um arquivo. Use `ImageData::from_svg(bytes, scale)` para rasterizar na resolução escolhida. As referências a arquivos externos estão desativadas. O limite é de 16.384 pixels por lado e 33.554.432 pixels no total. Guarde o resultado fora da closure da interface para reutilizar a textura entre quadros.

Consulte as [ferramentas de desenvolvimento](devtools.md) para usar materiais WESL personalizados e analisar o desempenho.

## Decoração de janelas e serviços do desktop

Mantenha `WindowOptions::decorations` ativado para usar a moldura do sistema. No Windows, `caption_colors` aceita as cores de fundo e de primeiro plano. Para uma barra de título própria, defina `options.decorations = false` e chame `ui.title_bar("Document")` em um painel de largura total. Arraste o título para mover a janela, clique duas vezes para maximizar ou restaurar, ou clique com o botão direito no Windows para abrir o menu do sistema. No Windows e no Linux, arraste as bordas ou os cantos de uma janela sem decoração para redimensioná-la. Os botões da barra têm nomes acessíveis.

O recurso opcional `shell` expõe `zest::desktop::shell`. Crie `shell::menu_channel(ctx.repaint_signal())` uma vez antes de processar menus. Na thread do loop de eventos, chame `shell::tray(tooltip, &image, &items)` com pares de ID de texto exclusivo e rótulo. Mantenha o identificador retornado ativo. Na vista, consuma os eventos pendentes em `receiver.try_iter()` e encaminhe-os de acordo com `event.id()`. `shell::menu` também oferece um menu nativo independente. A disponibilidade depende do ambiente de desktop. `shell::notify(title, body)` solicita uma notificação. O sistema operacional controla a permissão e a entrega. Veja o [exemplo do Studio](../../demos/gallery/examples/studio.rs).
