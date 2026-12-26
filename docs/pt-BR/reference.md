# Referência da API do Zest em Rust e dos recursos do Cargo

[Zest](README.md) · [Documentação](index.md) · [English](../reference.md) · [Русский](../ru/reference.md) · [简体中文](../zh-CN/reference.md) · [Español](../es/reference.md) · [日本語](../ja/reference.md) · **Português (Brasil)**

[Primeiros passos](#criar-um-aplicativo) · [Recursos](#escolha-dos-recursos) · [Verificações](#mais-exemplos-e-verificações) · [Demos](demos.md) · [Voltar ao Zest](README.md)

[Layout](#layout-persistente-com-flexbox) · [Semântica](#inspeção-semântica) · [Renderizador](#renderizador-wgpu-e-shaders-wesl) · [Desenho](#display-lists-and-clipping) · [Imagens](#image-resources) · [Edição](#unicode-editing-model) · [Texto](#paragraph-shaping-and-rasterization) · [Cena](#scene-updates)

## Criar um aplicativo

[Migração da versão 0.2](#migração-da-versão-02) · [Migração da versão 0.1](#migração-da-versão-01)

Use a [biblioteca publicada](https://crates.io/crates/zest-ui) com Rust 1.95 ou mais recente.

```toml
[dependencies]
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Para trabalhar com uma cópia local do repositório, substitua a dependência pela seguinte.

```toml
[dependencies]
zest = { path = "../zest", features = ["desktop"] }
```

```rust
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

O [guia de widgets](widgets.md) explica chaves estáveis, widgets próprios, layout, entrada, temas, imagens, tarefas em segundo plano, virtualização, testes sem janela e renderização em um `wgpu::RenderPass` existente. O [guia de editores](extras.md) cobre comandos, histórico, tabelas, árvores e acoplamento de painéis. O [guia de desenho vetorial](paths.md) apresenta caminhos de Bézier, transformações da área de desenho, gradientes, recorte e multiamostragem.

Veja os [benchmarks de quadros e verificações da GPU](performance.md) para medir o custo de redesenho, edição, animação, rolagem e renderização de texto. O [código da galeria](../../demos/gallery/src) usa a API pública em toda a implementação.

### Migração da versão 0.2

Os métodos de widgets `menu_button` e `context_menu` continuam aceitando menus de um nível. Para criar níveis, passe [comandos aninhados](widgets.md#menus-aninhados). Inclua `SemanticRole::MenuBar` na correspondência exaustiva de funções semânticas. Um item de menu pode informar `SemanticValue::Expanded` para um ramo ou `SemanticValue::Checked` para uma marca de seleção.

Os renderizadores próprios devem tratar três novos [comandos da lista de exibição](#display-lists-and-clipping) para gradientes com várias paradas e camadas isoladas. Essa seção também lista os novos erros de desenho e as estatísticas de quadro. Para texturas do host que mudam dentro de uma camada, [prepare as passagens](paths.md#camadas-isoladas) antes de abrir a passagem de renderização do aplicativo.

### Migração da versão 0.1

Atualize a dependência para `0.3.0` e mantenha a importação `zest`. Se construir `WindowOptions` com um literal de estrutura, use `..WindowOptions::new("My app")` para preencher os novos campos `native_theme`, `decorations` e `caption_colors`. Chame [`with_native_theme(true)`](themes.md#aparência-da-plataforma) para seguir a aparência do sistema. A correspondência exaustiva de `gpu::Backend` agora exige um ramo `WebGpu`.

## Escolha dos recursos

[Escolha da API de menus](#escolha-da-api-de-menus)

| Recursos do crate principal | O que está incluído |
| --- | --- |
| Padrão | Cena ECS, eventos, consultas semânticas, geometria tipada, recursos e comandos de desenho |
| `text` | Buffer Unicode, seleção, IME e histórico limitado de desfazer e refazer |
| `text-raster` | Texto com fontes explícitas, composição, navegação e bitmaps na CPU |
| `layout` | Layout persistente com Flexbox e CSS Grid, recorte, rolagem e detecção de acertos com transformações |
| `layout-text` | Medição do layout com o texto após a composição |
| `widgets` | Interface em modo imediato, controles integrados, fontes Noto, quadros na CPU com dados próprios e [inspetor F12](devtools.md) |
| `paths` | Preenchimentos e traçados reutilizáveis de curvas de Bézier |
| `theme-files` | Widgets, temas JSON com versão, monitoramento de arquivos e editor visual de temas |
| `images` | Decodificação de PNG, JPEG, WebP e SVG para widgets |
| `shaders` | Materiais WESL renderizados em uma textura de widget |
| `gpu` | Renderizador nativo `wgpu`, shaders WESL, texturas e leitura de dados da GPU |
| `widgets,gpu` | `FrameRenderer` para renderização fora da tela e integração com a GPU |
| `desktop` | Widgets, ponte com a GPU, janelas winit, teclado, ponteiro, toque, área de transferência e IME |
| `shell` | Recursos de desktop, menus nativos, ícones na bandeja e notificações |
| `dialogs` | Componentes extras e seletores de arquivos e diretórios no desktop |
| `android` | Widgets, ponte com a GPU e [integração com NativeActivity](android.md) no Android |
| `ios` | Widgets, ponte com a GPU e [integração experimental com UIKit](ios.md) no iOS |
| `accessibility` | Recursos de desktop e uma [ponte com o AccessKit](accessibility.md) para cada janela |
| `extras` | Widgets, paleta de comandos, histórico de desfazer, grades editáveis, calendário, texto rico, gráficos, avisos, árvores, painéis divididos e acoplamento |
| `desktop,extras` | Ambiente de desktop com as extensões de edição usadas pelo Material Lab |
| `immediate` | Janelas incorporadas a um loop winit e uma passagem wgpu próprios (pacote publicado) |
| `web` | Adaptador de DOM do navegador e de listas com chaves para WebAssembly (pacote publicado) |

Para compilar para Android, ative `android` para incluir o host nativo e a ponte em Java. Um projeto para desktop e Android pode ativar `desktop,android` em conjunto.

O pacote publicado também inclui os crates `zest-immediate` e `zest-web` do workspace como `zest::immediate` e `zest::web`. Ative os recursos `immediate` e `web`, respectivamente. Com `widgets`, o prelude exporta tanto a trait `Inspect` quanto a macro de derivação correspondente.

`zest::prelude::Ui` é o construtor de widgets. `zest::Ui` é o construtor de cenas de baixo nível com chaves explícitas usado por `Scene::update`. A compilação padrão não tem dependências de janelas, renderização, texto ou layout. Os nomes da API de alto nível ainda podem mudar durante o desenvolvimento.

### Escolha da API de menus

Para widgets, crie uma árvore com `MenuItem::submenu` e use [`ui.menu_bar` ou `ui.vertical_menu`](widgets.md#menus-aninhados). A mesma árvore pode ser passada a um botão ou associada como menu de contexto.

Para janelas incorporadas, use callbacks aninhados. No workspace local, o crate é importado como `zest_immediate`. No pacote unificado com o recurso `immediate`, importe `zest::immediate::Ui`. A barra de menus quebra linhas para caber na janela. Grupos verticais e submenus abrem para o lado. Se uma nova coluna cobrir uma anterior, o submenu abre no mesmo lugar. A linha de voltar continua visível durante a rolagem dos comandos.

```rust
use zest_immediate::Ui;

// Chame dentro da janela do aplicativo a cada quadro.
fn menus(ui: &Ui, grid: &mut bool) -> bool {
    let mut export_png = false;
    ui.menu_bar(|| {
        ui.menu("File", || {
            ui.menu("Export", || {
                export_png = ui.menu_item("PNG");
            });
        });
    });
    ui.vertical_menu(|| {
        ui.menu("View", || {
            ui.menu_item_toggle_no_shortcut("Grid", grid, true);
        });
    });
    export_png
}
```

Pressione F10 para focar o primeiro título visível da barra. Navegue com as setas e selecione com Enter ou espaço. Escape fecha o menu flutuante mais profundo.

Loops de eventos próprios podem chamar `Io::add_key_event`, `Io::add_mouse_pos_event` e `Io::add_mouse_button_event` antes de `Context::frame`. Se o host já usa `WinitPlatform`, encaminhe cada evento uma única vez. Um editor próprio pode chamar `Io::request_text_input` a cada quadro enquanto estiver com foco para a navegação do menu não interceptar as teclas. `Io::has_keyboard_input` também informa repetições de teclas e texto confirmado pelo método de entrada.

## Mais exemplos e verificações

```sh
cargo run -p zest-headless
cargo run -p zest-text-demo
cargo run -p zest-layout-demo
cargo run -p zest-layout-text-demo
cargo run -p zest-quad -- --layout
cargo run -p zest-quad -- --smoke
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
```

O [guia de publicação](publishing.md) explica como exportar e testar os dois pacotes do crates.io a partir de um commit do Git.

O restante desta referência descreve as APIs de [layout](#layout-persistente-com-flexbox), [semântica](#inspeção-semântica), [renderização](#renderizador-wgpu-e-shaders-wesl), [desenho](#display-lists-and-clipping), [imagens](#image-resources), [edição](#unicode-editing-model), [rasterização de texto](#paragraph-shaping-and-rasterization) e [cena](#scene-updates), que podem ser usadas separadamente. Os exemplos de `zest-quad` implementam suas próprias integrações de baixo nível e exercitam cada subsistema.

## Layout persistente com Flexbox

[Dimensões e snapshots do layout](#dimensões-e-snapshots-do-layout) · [Comparação de snapshots do layout](#comparação-de-snapshots-do-layout) · [Detecção de acertos e vistas semânticas](#detecção-de-acertos-e-vistas-semânticas) · [Rolagem até um alvo semântico](#rolagem-até-um-alvo-semântico) · [Recorte e deslocamentos de rolagem](#recorte-e-deslocamentos-de-rolagem) · [Planejamento da rolagem e da exibição de um alvo](#planejamento-da-rolagem-e-da-exibição-de-um-alvo) · [Medição de texto](#medição-de-texto) · [Teclado e ponteiro na demo de layout](#teclado-e-ponteiro-na-demo-de-layout) · [Ativação e roteamento de eventos](#ativação-e-roteamento-de-eventos) · [Comandos adiados e invalidação do desenho](#comandos-adiados-e-invalidação-do-desenho) · [Estado habilitado, foco e escopos modais](#estado-habilitado-foco-e-escopos-modais)

O padrão é Flexbox. Para definir trilhas explícitas, atribua `Some(Grid { columns, rows })` a `Style::grid` e use `Style::cell` para o posicionamento e a extensão. Os dois modos compartilham o código de medição de texto, rolagem, transformações e detecção de acertos. Veja os [exemplos de widgets](widgets.md#grade-e-estilos-de-controles).

Ative o recurso `layout` de `zest` para usar `zest::layout` ou dependa diretamente de `zest-layout`. O módulo mantém uma árvore privada do [Taffy 0.15.1](https://docs.rs/taffy/0.15.1/taffy/) com o `WidgetId` da cena como chave. Os IDs dos nós do Taffy e do ECS ficam internos. O crate principal não inclui essa dependência por padrão. O layout dispensa fontes, janela e GPU.

```rust
use zest::{Scene, geometry::Size, layout::{LayoutTree, Length, Style}};

let mut scene = Scene::default();
let mut save = None;
scene.update(|ui| save = Some(ui.button("save", "Save"))).unwrap();
let mut layout = LayoutTree::default();
layout.sync(&scene, |_| Style {
    width: Length::Px(100.0),
    height: Length::Px(24.0),
    ..Default::default()
}).unwrap();
let frame = layout.compute(Size::new(400.0, 200.0)).unwrap();
let bounds = frame.snapshot.bounds(&save.unwrap()).unwrap();
assert_eq!(bounds.size.width, 100.0);
```

### Dimensões e snapshots do layout

`Style` permite quebra de linhas e colunas, dimensões automáticas, em pixels ou percentuais (0,5 representa 50%), tamanhos mínimos, espaçamento interno, intervalos, crescimento e redução flexíveis e alinhamento nos eixos principal e transversal. Os mínimos são zero por padrão.

As folhas usam o `intrinsic_size` fornecido pelo chamador para o tamanho automático do conteúdo. Contêineres não vazios medem seus filhos. Forneça medidas intrínsecas novas quando o texto, as fontes ou outro conteúdo mudar. O adaptador de texto opcional descrito a seguir mede em função da fonte e da largura disponível. As raízes da cena ficam em uma coluna vertical interna esticada até o tamanho da área de visualização.

`sync` percorre a cena inteira e avalia o callback de estilo antes de alterar qualquer nó de layout. Estilos inválidos ou um pânico no callback deixam intactos a árvore e o snapshot aceitos. Só são atualizados os estilos e as listas de filhos que mudaram. Os nós reordenados por chave são preservados e os omitidos são removidos. As atualizações parciais de `Scene::update_children` aparecem na próxima sincronização completa do layout. Mudanças de foco, passagem do ponteiro ou rótulo só invalidam o layout se os estilos ou as medidas informadas também mudarem.

`compute` retorna limites `Rect<Logical>` absolutos sem arredondamento, em ordem de declaração, com os pais antes dos filhos. O Taffy calcula em pixels lógicos f32. A conversão de DPI cabe ao código de desenho ou da plataforma. Áreas de visualização de tamanho zero são aceitas. Dimensões inválidas são rejeitadas e coordenadas não finitas ou tamanhos calculados negativos nunca são publicados.

Os clones existentes do snapshot continuam imutáveis após edições ou falhas. `snapshot()` retorna None enquanto as entradas de layout aceitas aguardam cálculo. Se as entradas não mudarem, o mesmo snapshot é reutilizado sem chamar o Taffy. As demais atualizações reaproveitam os caches mantidos pelo Taffy quando as restrições permitem. `SyncStats` conta os nós e as listas de filhos alterados. `ComputeStats` informa a execução do mecanismo e as chamadas de medição intrínseca, sem contar o total de visitas aos nós.

### Comparação de snapshots do layout

`new.changes_since(&old)` compara snapshots calculados sem alterar a cena, o mecanismo de layout ou os próprios snapshots. `LayoutChanges` lista os IDs de `added` e `changed` na nova ordem de declaração e os de `removed` na ordem anterior. Para nós retidos, inclusive os invisíveis, compara os limites projetados e sem rolagem, os recortes efetivos, as métricas de rolagem, o pai e a política de recorte dos filhos.

`order_changed` compara toda a sequência de declarações, portanto inserções e remoções também o ativam. `viewport_changed` pode ser verdadeiro mesmo com um layout vazio. `is_empty()` verifica todas as listas e sinalizadores.

Se os snapshots compartilham os dados, a comparação retorna uma diferença vazia de imediato. Caso contrário, percorre os dois usando os índices de identidade existentes. Uma geometria idêntica calculada separadamente também produz uma diferença vazia. Estilos de entrada, texto, aparência e gerações das entidades ficam de fora. Uma chave recriada com o mesmo layout pode ser considerada igual. Para cobrir esse caso, combine as mudanças de layout com a invalidação de desenho da cena. Os limites anteriores e atuais continuam disponíveis nos respectivos snapshots.

Essa API não calcula retângulos de dano, executa o layout, marca sinalizadores da cena nem agenda quadros. A prévia do layout marca para desenho os nós adicionados e alterados. Se a área de visualização ou a sequência mudar, ou se um nó for removido, marca a raiz. Em seguida, redesenha o quadro inteiro. Assim, mudanças de geometria invalidam o desenho mesmo sem atualizar a declaração da cena. Se a geometria não mudar, o desenho continua limpo. Os caches de texto e imagem podem ser reutilizados quando o recorte ou a rolagem mudar.

O exemplo sem janela `zest-layout-demo` verifica a identidade após reordenação, foco e passagem do ponteiro, limites fracionários, reaproveitamento de snapshots e caches e a conversão explícita dos limites do layout em quadriláteros. Use `Style::wrap` para a quebra de linhas flexíveis e `Style::absolute` para uma posição lógica fora do fluxo. O construtor de alto nível oferece os dois em `Panel`.

### Detecção de acertos e vistas semânticas

`LayoutSnapshot::hit_test(point, |id| accepts(id))` encontra o último retângulo aceito na ordem de declaração do snapshot. Desenhe nessa ordem para manter a mesma sobreposição. O teste limita os acertos à área de visualização, usa coordenadas lógicas e retângulos com limites semiabertos, ignora retângulos vazios e rejeita pontos não finitos ou externos. O predicado permite excluir contêineres e nós desativados ou não interativos.

Use a geometria recém-calculada antes de processar entradas de posição. Snapshots anteriores são imutáveis e não detectam edições da cena por conta própria. O teste considera todas as máscaras dos ancestrais e o raio de recorte do próprio nó. Para selecionar objetos em uma área de desenho com transformação personalizada, aplique também a transformação inversa.

`layout.semantic_view(&semantic_snapshot)` cria uma vista `SemanticView` imutável em `zest::layout` ao unir observações publicadas por `WidgetId`. Os clones preservam os mesmos dados de layout e semântica. `nodes()` segue a ordem de declaração semântica. `node(id)`, `find(query)` e `find_all(query)` expõem um `SemanticViewNode` com o nó semântico e uma referência `&LayoutBox` opcional. É possível distinguir a ausência de geometria de uma caixa conhecida fora da área de visualização ou do recorte de um ancestral. A geometria continua dando acesso aos limites projetados e sem rolagem, aos recortes e às métricas de rolagem.

`visible_bounds()` e `is_visible()` exigem uma área lógica positiva da caixa de borda após o recorte pela área de visualização e pelos ancestrais. `find_visible(query)` aplica esse filtro antes de exigir uma correspondência única. `find_visible_target` vincula a geração semântica observada daquela correspondência. Geometrias ausentes, vazias ou totalmente recortadas são excluídas. Nós desativados ou bloqueados por um modal permanecem, salvo se a consulta semântica os filtrar.

Use `input_allowed(true)` para filtrar pela permissão de entrada. `hit_test(point, |node| accepts(node))` usa a mesma ordem inversa de desenho e os recortes semiabertos do layout. Fornece nós semânticos ao predicado e pula os nós que têm apenas layout. A visibilidade retangular não testa oclusão nem uma dimensão mínima em pixels físicos. Sobreposições e transformações próprias ficam a cargo do aplicativo.

Antes da entrada, combine snapshots atuais e compatíveis da mesma cena sincronizada. A união não garante a origem nem que o layout e os estilos estejam atualizados. As gerações dos alvos vêm da observação semântica. Reutilizar um layout idêntico nunca transfere um vínculo antigo para um nó recriado. Ao executar uma ação, continuam valendo as verificações da cena atual, da janela proprietária e da política de visibilidade.

Criar ou consultar uma vista não calcula layout, compõe texto, envia recursos nem altera o estado. O recurso de layout padrão continua independente das fontes e da GPU. Os testes rápidos sem janela e na GPU comparam acertos semânticos e alvos visíveis com a entrada da cena e os pixels renderizados durante recorte e rolagem.

### Rolagem até um alvo semântico

`SemanticView::reveal_target(&target)` vincula as recomendações de rolagem até a borda mais próxima ao alvo observado e a cada instância de contêiner cuja rolagem deve mudar. `SemanticRevealPlan` expõe o alvo, o layout de origem, os limites visíveis previstos e os ajustes `SemanticScrollAdjustment` de dentro para fora, com deslocamentos absolutos limitados à faixa válida. Geometria ausente, limites inalcançáveis ou vazios, falta de contêineres semânticos ou vínculo incompatível do alvo resultam em None. Ainda é possível planejar para elementos desativados ou bloqueados por um modal.

Antes de aplicar os deslocamentos, chame `plan.can_apply(&scene, &current_layout)` com a geometria recém-sincronizada. É necessário o mesmo snapshot do layout de origem. O alvo e os contêineres afetados precisam continuar ativos e aptos a receber entrada. Instâncias recriadas ou externas, novos snapshots (mesmo com geometria idêntica calculada separadamente), alvos desativados e contêineres fora do escopo modal ativo falham na verificação.

Um plano vazio dispensa a permissão de entrada dos contêineres externos que não mudaram. A verificação não garante que o chamador tenha sincronizado os estilos ou combinado snapshots compatíveis.

O chamador aplica os deslocamentos aceitos aos estilos, recalcula o layout e verifica a visibilidade atual e a disponibilidade do alvo antes de focar ou despachar uma ação. Se um plano não vazio alterar a geometria, obtenha um novo plano antes de repetir a operação. Planejar e validar por si só não causa rolagem nem muda o foco.

O auxiliar semântico da prévia exibe assim os alvos ocultos e usa em seguida a rota de ativação compartilhada com verificações atuais de janela e pixels físicos. Alvos já visíveis mantêm a posição de rolagem. Testes unitários e na GPU cobrem as restrições modais dos contêineres, vínculos obsoletos, rolagem até a borda mais próxima e o desenho da seleção sem recompor ou reenviar texto.

### Recorte e deslocamentos de rolagem

`Style::clip_children` (false por padrão) intersecta os recortes dos descendentes com os limites da borda do nó em coordenadas lógicas. Atua nos dois eixos e se propaga por descendentes que não recortam. Um pai sem recorte permite transbordamento. Um pai vazio com recorte oculta os descendentes. Cada `LayoutBox::clip` leva em conta a área de visualização e todos os ancestrais que recortam. O desenho do próprio nó não fica restrito aos seus limites.

O recorte por si só mantém `bounds` intacto. `LayoutSnapshot::visible_bounds(id)` (também disponível em `LayoutBox`) retorna a interseção retangular visível ou None para nós vazios, totalmente recortados ou desconhecidos.

Defina `Style::clip_radius` para arredondar a área de recorte. O raio máximo é metade do lado menor do retângulo original. `visible_bounds` mantém uma estimativa conservadora nos cantos arredondados. Use `LayoutBox::contains` para testar pontos.

Desenhe cada nó com o mesmo recorte efetivo usado na detecção de acertos.

```rust
use zest::paint::Quad;

for node in snapshot.boxes() {
    painter.with_clips(node.clip, node.ancestor_clips(), |painter| {
        painter.quad(Quad { bounds: node.bounds, color: [0.1, 0.4, 0.8, 1.0] })
    })?;
}
```

Uma mudança apenas de recorte ou rolagem cria um novo snapshot imutável sem executar o Taffy nem medir o texto de novo (`ComputeStats::performed == false`). Configurações inalteradas reutilizam o mesmo snapshot. Mudanças de geometria ou estilo continuam usando os caches normais de layout. Snapshots antigos preservam os recortes e as posições originais. Desenhe o fundo do contêiner com o raio escolhido. Para sobreposições como barras de rolagem, use `&node.rounded_clips` para incluir a máscara do próprio contêiner.

`Style::scroll_offset: Point<Logical>` solicita um deslocamento de conteúdo finito e não negativo para um contêiner com recorte. Os descendentes se movem no sentido oposto ao deslocamento. A borda e o recorte do contêiner ficam fixos. Há suporte aos dois eixos. Quando `clip_children` é false, os deslocamentos não têm efeito.

`LayoutSnapshot::scroll(id)` (também o campo `LayoutBox::scroll`) retorna `ScrollMetrics { offset, max_offset }` com a posição aplicada dentro do intervalo válido e a posição máxima permitida. Valores finitos grandes demais são tratados com segurança. Pedidos inválidos rejeitam a sincronização inteira antes de qualquer alteração.

Os intervalos incluem o transbordamento positivo dos descendentes e o espaçamento interno final. O transbordamento atravessa descendentes sem recorte e para na borda de um filho que recorta. Áreas de rolagem aninhadas calculam intervalos independentes a partir do layout sem rolagem. Mudanças de tamanho ou conteúdo recalculam os intervalos e voltam a limitar as posições solicitadas. Contêineres vazios não têm intervalo. O transbordamento negativo antes da origem é inacessível.

A camada de widgets encaminha a roda do mouse e os gestos de toque por esses intervalos. Para rolar o texto, envolva-o em um contêiner. O bitmap da própria folha não é conteúdo rolável.

`LayoutBox::layout_bounds` preserva a geometria absoluta sem rolagem. `bounds` contém a posição projetada após a rolagem de todos os ancestrais. Desenho, recortes, limites visíveis e detecção de acertos usam a mesma projeção. Os tamanhos e a medição do texto não mudam. A cena do núcleo continua independente da geometria. Ao rolar ou restaurar o foco, atualize a disponibilidade de entrada e cancele gestos com base nos snapshots atuais.

### Planejamento da rolagem e da exibição de um alvo

`LayoutSnapshot::reveal_plan(id)` calcula um `RevealPlan` somente para leitura com valores absolutos de `ScrollAdjustment { widget, offset }` para os ancestrais que precisam mudar, do mais interno ao mais externo. Aplique-os aos estilos desses nós e refaça a sincronização e o cálculo. `visible_bounds` prevê a parte visível após todas as mudanças, incluindo o limite da área de visualização. Alvos pequenos usam a borda mais próxima na qual cabem. Os maiores preenchem a área de rolagem e ficam parados se já a cobrirem por inteiro.

O recorte interno só repassa a parte visível para fora, evitando movimentos externos desnecessários. Alvos visíveis podem retornar uma lista vazia. Alvos desconhecidos, vazios ou totalmente inalcançáveis retornam None. O planejamento não altera a cena ou o snapshot, executa o Taffy nem mede texto. Use snapshots recentes e verifique a disponibilidade na cena. Planos não trazem a geração da entidade nem autorização de entrada ou do escopo modal.

`LayoutSnapshot::scroll_plan(target, delta, boundary)` distribui uma variação com sinal do deslocamento lógico entre um alvo e seus ancestrais que recortam. Componentes positivos aumentam os deslocamentos. Antes da chamada, inverta o sinal do movimento normalizado do conteúdo gerado pela roda do mouse. Cada área de rolagem consome só o movimento disponível e passa o restante para fora de forma independente em cada eixo.

`ScrollPlan::adjustments` contém deslocamentos absolutos `ScrollAdjustment`, a partir do contêiner interno. Aplique-os aos estilos e refaça a sincronização e o cálculo. `remaining` guarda o movimento não usado pela cadeia. Nós sem recorte deixam o movimento passar. Começar por um contêiner inclui o próprio contêiner e pula os ramos irmãos.

O limite opcional é um ancestral ou o próprio alvo onde o encaminhamento termina, incluindo esse nó. Um exemplo é a raiz modal ativa. Limites desconhecidos ou sem relação com o alvo e variações não finitas rejeitam o plano sem alterar nada. Solicitações de valor zero e cadeias sem movimento disponível retornam uma lista de ajustes vazia.

O planejamento usa um snapshot imutável recente, não calcula layout nem mede texto e não verifica a disponibilidade na cena ou a geração das entidades. Antes de aplicar o plano, escolha o início com a detecção de acertos e as permissões atuais da cena. O aplicativo pode descartar o movimento restante ou encaminhá-lo a outro responsável. Descarte o restante quando o limite precisar conter a entrada, como em um modal.

`ScrollbarGeometry::new(track, Axis::{Row, Column}, viewport_extent, metrics, min_thumb)` fornece a mesma geometria lógica da trilha e da alça para desenho personalizado e entrada. Row indica o eixo horizontal e Column o vertical. A barra fica oculta quando a trilha é vazia ou inválida ou não há transbordamento. A função limita deslocamentos finitos excessivos e restringe o tamanho mínimo da alça à trilha. O cálculo de proporção e o mapeamento de arraste evitam estouro numérico com métricas finitas grandes.

`hit_test` usa limites semiabertos. `grab_offset` registra onde a alça foi pressionada para evitar saltos ao arrastar. `drag_offset` limita a posição do ponteiro capturado fora da trilha. `page_offset` avança ou recua uma área de visualização conforme o lado da alça. Se a trilha for tão curta que não haja espaço para mover a alça, mantém o deslocamento sem dividir. O auxiliar não é dono de um widget da cena nem do estado de captura. O chamador cancela o arraste quando a geometria ou os intervalos mudam.

### Medição de texto

Ative o recurso `layout-text` do crate principal (ou `zest-layout/text`) para associar o texto composto às folhas do Flexbox. Crie `TextContent::new(raster.shape(text, families, ShapeOptions { font_size, scale })?)` e chame `layout.sync_with_text(&scene, |id| (style, optional_text_content))`. Contêineres não vazios não podem conter texto mensurado. `Style::intrinsic_size` continua como alternativa para folhas sem texto. Uma chamada comum a `sync` limpa o conteúdo de texto mensurado.

A medição recebe do Taffy as dimensões conhecidas do conteúdo e a largura disponível após descontar o espaçamento interno. Usa quebras de linha reais para solicitações min-content e max-content e redistribui o texto para larguras definidas, inclusive zero. Dimensões conhecidas continuam fixas. Ao estreitar ou ampliar a vista, a mesma composição é reutilizada. A altura do parágrafo e os elementos seguintes se ajustam sem rasterizar glifos.

Clonar `TextContent` preserva a identidade e os caches de medição. Ao mudar texto, fonte ou família alternativa, tamanho da fonte ou DPI, componha o novo conteúdo. A nova identidade invalida o nó e os tamanhos dependentes. Mudar a cor dispensa nova composição. Uma falha na medição impede a publicação do snapshot e limpa os caches de medidas provisórias antes da nova tentativa. `SyncStats::content_changed` conta as substituições separadamente dos estilos.

`zest-layout-text-demo` incorpora as fontes licenciadas das demos e verifica a quebra de linha de texto Unicode e da direita para a esquerda, o espaçamento interno, a movimentação dos elementos irmãos, a substituição de conteúdo e a reutilização do cache. O fluxo de CI inclui esse exemplo. O recurso `layout` sozinho não depende de fontes nem de composição. `widgets` adiciona desenho automático de texto e mantém caches independentes da composição e dos bitmaps visíveis.

### Teclado e ponteiro na demo de layout

`cargo run -p zest-quad -- --layout` abre uma prévia responsiva de texto. Ao redimensionar, os rótulos mudam de linha e o marcador seguinte se move conforme os limites do layout da cena. A renderização usa a mesma composição da medição e mantém um parágrafo e uma imagem por rótulo. Com largura inalterada, mudanças de tonalidade e posição reutilizam essas imagens. Mudanças de largura, conteúdo ou DPI recriam as imagens e retiram de uso as texturas antigas.

Ao restaurar a GPU, é possível reenviar o parágrafo retido na CPU sem recompô-lo. A prévia recorta pela área de visualização, limita a largura da coluna para facilitar a leitura, omite texto quando a largura do conteúdo é inferior a um pixel físico e lida com áreas vazias.

Passar o ponteiro destaca um rótulo ou marcador. Pressionar o botão principal do mouse dá foco a ele. Soltar no mesmo nó alterna a seleção (sublinhado ou marcador verde). Afastar o ponteiro desarma o pressionamento sem transferir a captura. Voltar o rearma. Pressionar um espaço vazio limpa o foco.

Tab e Shift+Tab percorrem em ciclo os nós interativos disponíveis na ordem de declaração, rolando a coluna para revelar alvos ocultos. Nós desativados, bloqueados por um modal ou inacessíveis pelo recorte são ignorados. Enter e espaço alternam a seleção ao serem soltos. Repetições e teclas sintéticas não ativam nós. Modificadores sem suporte cancelam um pressionamento pendente.

**F2** ativa ou desativa o rótulo do corpo do texto. Rótulos desativados ficam esmaecidos, não aceitam ativação por ponteiro ou teclado e são ignorados por Tab. A seleção é mantida. Reativar refaz o teste com o ponteiro parado sem restaurar o foco ou o pressionamento anterior.

**F3** restringe a entrada ao rótulo do corpo e marca a borda superior em âmbar. Os demais nós ficam esmaecidos e rejeitam cliques. Tab e Shift+Tab permanecem no escopo. Esc ou F3 fecha esse escopo e restaura o foco anterior se o elemento ainda estiver visível e disponível. Desativar o rótulo com F2 também fecha o escopo. Esses atalhos ignoram eventos sintéticos e repetidos.

**F4** recorta a coluna na altura fixa da borda de 96,25 pixels lógicos ou volta a permitir o transbordamento. O texto e o marcador mantêm os limites do layout e as texturas. Desenho, acertos do ponteiro, Tab e restauração de foco usam o mesmo recorte efetivo dos ancestrais. Partes visíveis com largura ou altura inferior a um pixel físico ficam de fora. Mudar o recorte cancela gestos pendentes e refaz o teste do ponteiro parado antes da próxima entrada.

A navegação pelo teclado aplica um plano de rolagem antes de verificar a visibilidade do novo nó com foco. Isso funciona nas duas direções e quando um modal mantém o ID em foco, mas precisa ajustar a rolagem. Voltar a exibir um alvo visível ou que já cobre a vista não altera o snapshot. A entrada pelo mouse exige limites atualmente visíveis, com pelo menos um pixel físico em cada eixo.

Com o recorte de F4 ativado, a roda rola a coluna sob o ponteiro. Cada linha corresponde a 36 pixels lógicos. Os pixels do touchpad são divididos pela escala de DPI da janela. Shift redireciona movimentos exclusivamente verticais para a horizontal. Modificadores sem suporte e variações não finitas são ignorados. A posição é limitada nas extremidades. Sem movimento na borda, o snapshot é reutilizado.

A roda usa `scroll_plan` a partir da caixa mais à frente que aceita entrada, inclusive o espaçamento interno do contêiner ou a trilha da barra. Escopos modais interrompem a cadeia na raiz, de modo que uma folha modal sem rolagem não pode rolar um contêiner externo. Colunas desativadas ou sem foco rejeitam a rolagem. Variações zero ou não finitas são ignoradas sem cancelar um arraste ativo da barra.

Rolar refaz o teste do ponteiro parado e cancela gestos. Um nó em foco totalmente oculto perde o foco. Redimensionar ajusta de novo a posição aos limites. Desativar F4 a redefine. Parágrafos de texto e imagens da GPU continuam reutilizáveis.

A coluna recortada também desenha uma barra vertical no espaçamento interno direito. Arraste a alça para mover o conteúdo ou clique na trilha para avançar uma página, sem repetição ao segurar. A alça e a trilha têm prioridade sobre os acertos na cena e não ativam nem focam o nó inferior. A captura continua fora da trilha até soltar o botão. Fora da janela, depende de a plataforma entregar os eventos capturados.

Redimensionar, mudar o DPI, reconciliar nós, perder o foco, ocultar a janela, desativar a raiz, entrar em escopo modal, rolar com a roda ou usar comandos de teclado cancela o arraste. Redesenhar sem mudanças o mantém ativo. Esc cancela o arraste da barra antes de fechar o escopo ou a janela.

A sobreposição fica oculta sem transbordamento, em colunas desativadas ou muito pequenas e enquanto um escopo modal está aberto. A prévia demonstra a geometria e a entrada. Ela não implementa um widget de barra de rolagem da cena nem a acessibilidade. Altera os quadriláteros sem enviar texto.

Alvos que não podem exibir pelo menos um pixel físico em cada eixo são ignorados. A geometria é atualizada antes da entrada por ponteiro, teclado ou roda. Redimensionar refaz o teste do ponteiro parado. Mudanças de DPI descartam as coordenadas antigas do ponteiro. O foco permanece no nó com chave enquanto ele está visível. A perda de foco da janela limpa o estado sob o ponteiro, o foco e os modificadores e reinicia gestos pendentes.

Mudanças de geometria, DPI, oclusão ou navegação com Tab cancelam o gesto pendente sem ativá-lo. A reordenação por chave mantém o foco e a seleção. Remover o nó limpa os dois. Essas mudanças atualizam os sinalizadores da cena e o desenho sem invalidar o layout, os parágrafos ou as imagens de texto. Movimentos repetidos no mesmo alvo não solicitam redesenho.

**F6** permite que a coluna intercepte ativações dos filhos e marca sua borda superior em laranja. Cliques, Enter e espaço ainda mostram o pressionamento e o foco, mas a seleção é impedida. Pressione F6 outra vez para restaurar a ativação normal. O escopo modal de F3 exclui a coluna externa da rota de eventos, portanto a ativação dentro dele continua funcionando.

**F7** permite que a coluna mova o foco para o rodapé depois de uma ativação permitida de um filho e marca a borda inferior em ciano. A seleção ainda se aplica ao nó ativado originalmente antes da mudança de foco. Ativações impedidas e rotas modais que excluem a coluna não agendam essa mudança. Pressionar F7 novamente restaura o comportamento normal do foco.

A edição de texto e o IME continuam na demo padrão. Esc fecha a janela de layout quando não há escopo modal nem arraste de barra ativo. Os orçamentos dos bitmaps continuam valendo. O teste rápido de layout reproduz entradas controladas para verificar o estado e os pixels destacados. Ele ignora entradas reais do ponteiro e de Tab para gerar capturas reproduzíveis. O foco nativo do teclado e da janela e a entrega de eventos de liberação fora dela ainda exigem testes na plataforma.

### Ativação e roteamento de eventos

`zest::input::ActivationState` fornece o controlador de gestos independente de janela usado na prévia. Mantenha um por cena e ponteiro principal, informe os alvos detectados que aceitam entrada ou os nós em foco e processe uma vez o `InputResult::activated` retornado. `WidgetState::pressed()` compartilha o componente de sinalizadores existente e marca o desenho para atualização sem alterar os arquétipos do ECS. A captura registra a identidade da cena e a geração da entidade. Um nó recriado com a mesma chave não pode terminar o gesto do antecessor.

Chame `reconcile` após mudanças de cena ou foco, `cancel` após mudanças de geometria ou disponibilidade e `reset` quando a janela perder o controle da entrada. O cancelamento mantém as marcas das entradas pressionadas até a liberação. A redefinição as apaga. Redefina com a cena proprietária antes de descartar ou trocar o controlador. A captura é lógica. O backend de janelas deve entregar os eventos de liberação fora dos limites. O controlador não prende o cursor.

`zest::event` oferece roteamento síncrono tipado sem depender de janela, layout ou GPU. `Scene::dispatch_event(target, &mut payload, handler)` entrega `EventContext` e os dados mutáveis do evento ao tratador de cada nó. A captura vai do ancestral mais externo até o pai, o alvo recebe o evento uma vez e a propagação por borbulhamento segue do pai até o ancestral mais externo. `dispatch_focused_event` escolhe o nó que está em foco. Escopos `push_id` que apenas definem identidade são ignorados.

A raiz modal ativa é um limite incluído na rota. Os tratadores externos não são chamados. Alvos desconhecidos, desativados ou bloqueados por modal retornam `None` sem chamar os tratadores ou alterar os dados.

Retorne `EventControl::Continue`, `StopPropagation`, `PreventDefault` ou `Consume` (parar a propagação e impedir a ação padrão). Apenas interromper a propagação mantém a ação padrão permitida, mesmo que a captura pare antes da entrega ao alvo. O bloqueio continua valendo para os tratadores seguintes e `EventContext::default_prevented` informa se já ocorreu. `DispatchResult` registra visitas, entrega ao alvo, interrupção da propagação e bloqueio da ação padrão. Execute a ação padrão do aplicativo ou widget apenas se receber `Some(result)` e a condição `!result.default_prevented` for verdadeira. A prévia de layout usa essa rota na seleção por ponteiro e por teclado.

Os tratadores podem alterar o estado do aplicativo e os dados tipados do evento enquanto tomam a cena emprestada de forma imutável. Registre mudanças de reconciliação e foco como ações pendentes e aplique-as após o despacho. Despachos aninhados têm estados independentes de propagação e ação padrão. `EventContext::scene()` expõe a cena da rota para consultas somente de leitura e associação de comandos.

Cada despacho lê a hierarquia atual. Uma chave recriada aponta para o novo nó. Valide entradas em fila ou antigas separadamente. `ActivationState` verifica as gerações dos gestos e a escolha por posição exige geometria atual. O roteamento por si só não ativa nós, dá foco, captura entrada nem invalida o desenho.

`EventHandlers<E, S>::new(&scene)` armazena callbacks tipados para os componentes, um para cada par de widget e fase. `set(&scene, id, phase, callback)` instala ou substitui esse vínculo. Os callbacks recebem `EventContext`, `&mut E` e `&mut S` para o estado do aplicativo. Podem ser donos dos dados capturados e dispensam as restrições Send e Sync, mas as capturas exigem o tempo de vida `'static`. Passe o estado temporário do aplicativo por `S`.

`dispatch(&scene, target, &mut event, &mut state)` e `dispatch_focused` usam a mesma rota na cena e os mesmos controles de evento. Nós sem callback deixam a propagação continuar. `visits` conta nós e fases visitados na rota, por isso pode diferir do número de chamadas de callback. A prévia registra assim o interceptador do pai. A demo sem janela registra uma ação de botão que atualiza o estado do aplicativo e impede a ação padrão.

O registro pertence à cena de origem. Os vínculos mantêm a geração exata da entidade ao reordenar por chave ou mudar rótulos. Nós removidos e recriados nunca herdam callbacks antigos. Chame `set` explicitamente para vincular o novo nó. Nós desativados ou bloqueados por um modal mantêm os vínculos, mas rejeitam a entrega.

`prune(&scene)` descarta callbacks obsoletos após a reconciliação e retorna quantos foram removidos. A entrega os ignora mesmo antes da limpeza. `len` inclui entradas obsoletas até a remoção. `remove(id, phase)`, substituição e `clear` liberam os dados capturados que pertenciam aos callbacks.

Outras cenas não podem vincular nem despachar. Tentar limpar com uma cena diferente deixa o registro inalterado. O registro é emprestado de forma mutável durante o despacho. Mude os vínculos e aplique edições da cena depois. Registros independentes podem tratar tipos de evento distintos. O despacho recursivo pelo mesmo registro não é suportado.

### Comandos adiados e invalidação do desenho

`zest::commands::SceneCommands::new(&scene)` reúne edições da cena para depois do despacho do evento. Enfileire `focus`, `set_enabled`, `push_modal` ou `invalidate_paint` com a cena e o ID do alvo. Alvos desconhecidos ou de outra cena retornam false sem acrescentar nada. Ao enfileirar, o vínculo captura a geração exata da entidade. Reordenação por chave e troca de rótulo mantêm os vínculos. Nós removidos ou recriados são ignorados.

`clear_focus()` e `pop_modal()` são ações para a cena inteira e afetam o foco ou a pilha atuais, sem guardar um alvo. Esses métodos apenas enfileiram. Use `apply(&mut scene)` para executar em ordem de inserção. Comandos anteriores podem afetar os seguintes, por exemplo, habilitar antes de focar ou empilhar e depois desempilhar. As regras de foco, disponibilidade e modalidade são verificadas no momento da aplicação.

`apply` retorna `Some(CommandStats { applied, skipped, changed })` e esvazia a fila da cena proprietária. Operações aceitas sem efeito contam como aplicadas. Comandos obsoletos ou rejeitados contam como ignorados. `changed` inclui mudanças locais de disponibilidade mesmo sob ancestrais desativados. Aplicar a outra cena retorna None e preserva a fila inteira. `len`, `is_empty` e `clear` permitem consultar ou descartar ações pendentes.

A fila mantém a ordem sem oferecer transações. Não reconstrói declarações nem executa layout, detecção de acertos ou renderização. Após a aplicação, reconcilie os controladores de entrada e atualize a geometria e a disponibilidade antes da próxima entrada que dependa delas. A demo aplica a mudança de foco solicitada pelo tratador da fase de propagação de F7 após o despacho e a seleção padrão original. Depois, atualiza a entrada. Enfileirar independe do bloqueio da ação padrão. O tratador precisa decidir se suas ações devem ser executadas mesmo quando a ação padrão foi impedida.

`Scene::needs_paint()` informa alterações pendentes na aparência ou estrutura da cena. `paint_invalidation()` retorna um snapshot `PaintInvalidation` sem consumir o trabalho. `widgets` lista os nós que precisam de redesenho na pré-ordem de declaração, inclusive os desativados ou bloqueados por um modal. `structure_changed` registra adições, remoções e reordenações. Escopos usados só para identidade são omitidos.

Remover a última raiz ainda gera trabalho por meio de `structure_changed`, mesmo que `widgets` esteja vazio, para que o quadro antigo possa ser limpo. É um sinal geral. O cálculo de retângulos de dano e a extração automática da lista de exibição ainda não foram implementados.

`take_paint_invalidation()` retorna o trabalho e limpa apenas os sinalizadores de desenho e o sinal de mudança estrutural. Foco, estado sob o ponteiro, pressionamento e controle da entrada são preservados. Alterações futuras se acumulam à parte. Retirar o trabalho na CPU não confirma que a GPU o concluiu. Se fizer isso antes da renderização, guarde o retorno em caso de falha ou suspensão para tentar de novo.

Também é possível consultar primeiro e só retirar o trabalho após um quadro completo bem-sucedido, sem edições da cena no intervalo. A demo de layout segue essa opção. Quadros ignorados, suspensos, pendentes de redimensionamento ou apenas de limpeza no teste rápido mantêm o trabalho pendente.

Quando o estado visual mantido pelo aplicativo mudar, chame `invalidate_paint(id)` após o despacho do evento. Marcas repetidas são agrupadas. IDs desconhecidos retornam false e nós conhecidos podem ser marcados mesmo que não aceitem entrada. A prévia marca as seleções anterior e nova e o indicador de interceptação do pai. Invalidar ou consumir o trabalho de desenho não afeta layout, parágrafos, imagens da GPU ou arquétipos do ECS.

As consultas iniciais examinam os nós. Coletar ou retirar o trabalho percorre a hierarquia. A reexposição da janela, mudanças externas de estilo ou layout, redimensionamento e recuperação do dispositivo podem exigir redesenho mesmo sem marcas na cena. Cabe ao chamador agendar os redesenhos e definir seus limites.

### Estado habilitado, foco e escopos modais

`Scene::set_enabled(id, enabled)` altera uma configuração local persistente. Seu valor efetivo, `WidgetState::enabled()`, leva em conta ancestrais desativados. Um filho habilitado não pode sobrepor a desativação do contêiner. `Scene::locally_enabled` lê a configuração local. Novos filhos herdam a disponibilidade efetiva, inclusive em atualizações parciais. Reordenar e mudar rótulos preserva as configurações locais. Remover o nó as redefine.

A propagação da disponibilidade percorre só a subárvore afetada, marca para redesenho o que mudou de aparência e limpa imediatamente os sinalizadores de ponteiro sobre o nó, foco, pressionamento e captura. Reativar antes do próximo evento de entrada não recupera um gesto antigo. Esses sinalizadores compartilham o componente ECS existente e não afetam o layout nem os arquétipos. `focus` e `set_hovered(true)` rejeitam alvos desativados. Atualize os alvos de detecção de acertos após mudanças de disponibilidade.

`Scene::focus_next(FocusDirection::{Forward, Backward}, predicate)` percorre em ciclo os controles habilitados que aceitam foco na pré-ordem de declaração e pula subárvores estáticas ou desativadas. O predicado define critérios do aplicativo, como estar na área de visualização atual. Se o foco anterior for excluído, começa pelo primeiro ou último candidato. Sem candidatos, limpa o foco. Retorna se o foco mudou. A prévia usa esse mesmo percurso.

`Scene::push_modal(root)` e `pop_modal()` gerenciam uma pilha de escopos modais de entrada. Apenas o `modal_root()` mais interno e os descendentes dele podem receber entrada. `input_allowed(id)` também verifica a disponibilidade efetiva. Use-o na detecção de acertos. Foco explícito, passagem do ponteiro, ativação e navegação com Tab respeitam o mesmo limite. A raiz pode ser um contêiner ou um botão individual. Raízes aninhadas devem pertencer ao escopo atual. Uma inserção inválida ou a remoção de uma pilha vazia retorna false sem alterar nada.

Abrir o escopo mantém um foco válido dentro dele ou seleciona seu primeiro botão habilitado. Um escopo vazio retém a entrada sem focar nenhum widget. Ao fechar, só se restaura o foco salvo se a geração exata da entidade ECS ainda estiver disponível no escopo externo. Caso contrário, o foco fica vazio.

Remover ou desativar a raiz fecha esse escopo e todos os aninhados, restaurando o foco anterior à abertura do mais externo dos escopos fechados. Reativar ou recriar as raízes não os reabre. Reordenar preserva escopos ativos.

Cada transição bem-sucedida de escopo cancela todos os gestos em andamento, inclusive dentro do novo escopo, limpa o estado do ponteiro sobre nós bloqueados e marca a cena para redesenho. Os caches de texto e layout, as configurações de habilitação e os arquétipos do ECS não mudam. Após mudar o escopo, chame `ActivationState::reconcile` antes de consultar a captura em cache.

Essa API gerencia os limites de entrada. O aplicativo desenha sobreposições e portais, filtra a visibilidade e trata cliques externos e o ciclo de vida da janela. A prévia mantém o foco nos cliques externos e os escopos quando a janela perde o foco. Usa a geometria atual para limpar um foco restaurado que esteja recortado. Na camada de widgets, `Ui::modal` fornece um diálogo centralizado com rolagem e restauração do foco.

## Inspeção semântica

[Mudanças semânticas e tempo de vida do alvo](#mudanças-semânticas-e-tempo-de-vida-do-alvo)

`Scene::semantic_snapshot()` copia hierarquia, nomes, funções semânticas e estado de interação para um `zest::semantics::SemanticSnapshot` imutável. Os clones compartilham os dados do snapshot. As observações antigas continuam legíveis após a reconciliação sem tomar a cena emprestada. `nodes()` segue a pré-ordem de declaração, `roots()` mantém a ordem das raízes e `node(id)` busca pelo mesmo `WidgetId` estável usado no layout e nos eventos. Os escopos exclusivos de identidade são omitidos.

`SemanticNode` expõe pai e filhos, nome semântico, descrição e ID de teste opcionais, função e um valor tipado opcional. Os controles integrados expõem valores de marcação, seleção, expansão, intervalo numérico e texto confirmado. Os nomes vêm por padrão dos rótulos da cena. Contêineres começam sem nome.

O estado informa habilitação efetiva, foco, presença do ponteiro, pressionamento e permissão de entrada. Esta última inclui o limite modal atual. O controle interno de desenho e captura fica de fora. Ler snapshots nunca consome trabalho de desenho.

`snapshot.find(SemanticQuery::new().role(SemanticRole::Button).named("Save"))` exige exatamente uma correspondência. Se não houver nenhuma, retorna `FindError::NotFound`. Se houver várias, retorna `FindError::Ambiguous` com todos os IDs correspondentes em ordem de declaração. `find_all(query)` retorna todas as correspondências. Os filtros `role`, `named`, `test_id`, `id`, `value`, `within`, `enabled` e `input_allowed` se combinam por E lógico. Os nomes precisam coincidir exatamente, inclusive em maiúsculas, minúsculas e caracteres Unicode. `within(id)` inclui o próprio nó e seus descendentes. Um escopo desconhecido não encontra nada. Nós desativados ou bloqueados por um modal continuam visíveis na consulta a menos que sejam filtrados.

`Ui::set_semantics(&id, SemanticProperties::default().named("Save document") .described("Writes the open document").test_id("save"))` fornece metadados de declaração para um nó já declarado. Retorna false para IDs desconhecidos ou ainda não declarados. Nomes semânticos podem descrever botões de ícone independentemente dos rótulos desenhados. `None` usa o rótulo como alternativa. Um nome explicitamente vazio permanece vazio. A descrição e o ID de teste são opcionais e diferenciam uma string vazia de um valor ausente.

IDs de teste não alteram `WidgetId` nem a identidade para eventos ou foco. É permitido repeti-los em componentes reutilizáveis. Combine `test_id` com `within` ou outros filtros para evitar erros de ambiguidade.

```rust
use zest::{
    Scene,
    semantics::{SemanticProperties, SemanticQuery},
};

let mut scene = Scene::default();
scene.update(|ui| {
    for panel in ["draft", "published"] {
        let id = ui.container(panel, |ui| {
            let save = ui.button("save", "Save");
            ui.set_semantics(&save, SemanticProperties::default().test_id("save"));
        });
        ui.set_semantics(&id, SemanticProperties::default().test_id(panel));
    }
}).unwrap();

let tree = scene.semantic_snapshot();
let saves = SemanticQuery::new().test_id("save");
assert_eq!(tree.find_all(saves).len(), 2);

let draft = tree.find(SemanticQuery::new().test_id("draft")).unwrap();
let button = tree.find(saves.within(&draft.id)).unwrap();
assert_eq!(button.parent.as_ref(), Some(&draft.id));
```

Os metadados acompanham a duração da declaração. Declarar o nó novamente sem eles ou atribuir explicitamente as propriedades padrão restaura os valores iniciais. Atualizações parciais preservam os metadados da raiz mantida e dos ramos intocados. Cada atribuição substitui todas as propriedades. Declarações que falham mantêm os metadados aceitos.

Alterações apenas de metadados entram em `UpdateStats::updated` sem mudar os sinalizadores de desenho, o layout, os caches de parágrafos e imagens ou os arquétipos do ECS. Os snapshots atuais mostram as novas propriedades e os antigos preservam suas observações.

A prévia de layout usa os IDs de teste `layout.root`, `layout.title`, `layout.body` e `layout.footer`, com nome semântico e descrição próprios para o rodapé. O teste rápido na GPU verifica se a alteração dessas propriedades mantém exatamente o mesmo snapshot de desenho e pixels idênticos.

### Mudanças semânticas e tempo de vida do alvo

`current.changes_since(&previous)` produz `SemanticChanges`. `added`, `changed` e `replaced` seguem a pré-ordem de declaração atual. `removed` segue a ordem antiga. As mudanças de nó incluem diferenças de função, metadados, pai, filhos e estado observado. Se o caminho coincidir mas a geração da entidade ou a cena mudar, o nó aparece apenas em `replaced`, mesmo com dados idênticos. As outras listas também não se sobrepõem. Marcas internas de instância permitem essa distinção sem expor identificadores do ECS nos nós, nos diagnósticos das consultas ou na saída Debug do snapshot.

`order_changed` compara toda a sequência de nós, incluindo adições e remoções. `roots_changed` compara os IDs e a ordem das raízes. `modal_changed` compara o caminho e a instância da raiz modal mais interna, inclusive em escopos vazios. `is_empty()` verifica todas as listas e sinalizadores. Snapshots compartilhados retornam uma diferença vazia de imediato. `same_snapshot` verifica se usam o mesmo armazenamento. Observações independentes dos mesmos dados e instâncias também resultam em diferença vazia. Nos demais casos, as duas listas são percorridas com os índices existentes.

A comparação considera os dois extremos. Ela omite mudanças transitórias de foco e pressionamento entre observações e a profundidade não publicada da pilha modal. A geometria e o controle do desenho são separados. Por isso, um widget recriado pode exigir uma substituição semântica mesmo reutilizando o mesmo layout e desenho. Os consumidores leem os dados antigos e novos dos respectivos snapshots e escolhem a ordem de atualização. A comparação não publica atualizações de plataforma nem consome a invalidação da cena.

`snapshot.target(id)` e `find_target(query)` criam um `SemanticTarget` opaco vinculado à cena e à geração da entidade observadas, mesmo ao obtê-lo de um snapshot anterior. IDs desconhecidos retornam None. Os erros da busca por correspondência única são os mesmos de `find`. `Scene::semantic_target(id)` vincula um ID atual conhecido sem um snapshot completo. Os alvos aceitam Clone, Eq e Hash e expõem apenas o caminho por `id()`.

`is_live(&scene)` verifica a existência da instância. `input_allowed(&scene)` também verifica a disponibilidade atual e as restrições modais. Reordenar, renomear ou alterar o estado preserva o vínculo. Remover e recriar o nó ou usar outra cena faz o vínculo ser rejeitado mesmo com dados publicados idênticos. Os filtros da consulta descrevem a observação original e não voltam a ser avaliados pelas ações.

`target.focus(&mut scene)` segue as regras de foco atuais da Scene e não altera o foco em caso de rejeição. `target.dispatch_event(&scene, &mut event, handler)` usa a rota atual de captura, alvo e propagação e seus controles. Vínculos antigos ou inelegíveis não chamam tratadores e deixam os dados inalterados. `EventHandlers::dispatch_target` oferece a mesma verificação de instância para tratadores registrados. As ações padrão continuam a cargo do chamador.

`SceneCommands::focus_target(&scene, &target)` verifica a instância observada ao enfileirar e volta a conferir a geração e a disponibilidade na aplicação. É possível enfileirar nós desativados antes de o comando de habilitação surtir efeito. Os vínculos verificam a associação à cena e a disponibilidade. A geometria atual, a visibilidade, a janela proprietária e o cancelamento de gestos seguem a política do aplicativo.

A prévia encaminha a ativação lógica como `ActivationSource::Semantic` com as verificações usuais de visibilidade do botão e foco da janela. Cancela o gesto pendente, conserva os indicadores de teclas e botões pressionados, move o foco para o alvo e executa os tratadores compartilhados, a seleção padrão e os efeitos adiados. Um vínculo inválido mantém os gestos em andamento. Soltar a tecla ou o botão depois não conclui um gesto cancelado.

A interceptação por F6, os limites modais e o foco adiado de F7 também se aplicam a esse fluxo. Assim, testes rápidos controlados verificam os contratos da biblioteca sem simular pares de eventos de pressionar e soltar teclas ou botões do mouse.

Cada snapshot copia a cena e as consultas percorrem seus nós. A [ponte opcional do AccessKit para desktop](accessibility.md) publica o escopo ativo e os [intervalos de texto editáveis](accessibility.md#intervalos-de-texto) e recebe ações nativas. Os IDs dos resultados identificam caminhos. Verifique de novo a disponibilidade atual ao usá-los para entradas ou ações na fila.

Antes de encaminhar entradas ou vincular comandos da cena, consulte dados recentes e cruze-os com o layout e a visibilidade atuais. Os testes rápidos sem janela e na GPU verificam as consultas semânticas, as observações imutáveis, o estado dos gestos e a disponibilidade segundo os limites modais e os nós desativados, além do fluxo de entrada existente.

## Renderizador wgpu e shaders WESL

[Criar ou integrar um renderizador](#criar-ou-integrar-um-renderizador) · [Exemplo de janela de baixo nível](#exemplo-de-janela-de-baixo-nível) · [Escolher um backend gráfico](#escolher-um-backend-gráfico) · [Estatísticas de quadro](#estatísticas-de-quadro) · [Pixel checks and capture](#pixel-checks-and-capture)

O recurso `gpu` expõe `zest::gpu` e reexporta a versão correspondente do [wgpu 30.0.1](https://docs.rs/wgpu/30.0.1/wgpu/). O Zest usa sempre a API pública do `wgpu`. `wgpu-hal` aparece como dependência transitiva nas compilações nativas. Todos os crates de biblioteca proíbem Rust inseguro. O [ponto de entrada da demonstração](../../demos/android/src/lib.rs) para Android exporta `android_main` e toma emprestado uma vez o ponteiro JNI da Activity para obter uma referência global própria.

Escreva os shaders em [src/shaders](../../crates/zest-gpu/src/shaders). `quad.wesl` importa as funções de formas, recorte, gradientes e sombras de `coverage.wesl`, `clip.wesl`, `gradient.wesl` e `shadow.wesl`. [build.rs](../../crates/zest-gpu/build.rs) executa o [vinculador WESL](https://docs.rs/wesl/0.4.0/wesl/struct.Wesl.html#method.build_artifact) na máquina de compilação e acompanha os arquivos importados. O Cargo grava o WGSL vinculado em `OUT_DIR`. O `wgpu` recebe esse resultado por `ShaderSource::Wgsl`. Os testes do Naga analisam e validam o resultado e verificam as entradas de vértices e fragmentos. O aplicativo inclui o código-fonte compilado e dispensa o WESL em tempo de execução.

### Criar ou integrar um renderizador

`Renderer::new` vincula uma janela. `Renderer::headless` escolhe um dispositivo para o trabalho fora da tela. `Renderer::from_device` aceita um dispositivo e uma fila existentes e o formato de destino, preservando os callbacks do aplicativo hospedeiro. `bundle_list` e `FrameRenderer::bundle` gravam valores nativos de `wgpu::RenderBundle` para reutilização.

Use uma área de visualização que comece no canto superior esquerdo do anexo e tenha o tamanho físico da gravação. Máscaras e gradientes com várias paradas usam a posição do fragmento em pixels. Para posicionar uma camada em um destino maior, grave-a no tamanho do destino e desloque o contexto de desenho ou componha uma textura separada. O [teste de integração](../../demos/gallery/src/gpu_checks.rs) desenha sobre o fundo do hospedeiro, amostra uma textura que o hospedeiro atualiza e reproduz um pacote de comandos salvo.

Para imagens diretas, o pacote salvo lê a textura na reprodução. Para o conteúdo anterior a um desfoque e as [camadas isoladas](paths.md#camadas-isoladas), `bundle_list` e `FrameRenderer::bundle` enviam o trabalho fora da tela no momento da gravação. `Renderer::prepare_bundle_list` e `FrameRenderer::prepare_bundle` retornam um `PreparedBundle` para que o hospedeiro controle o envio. Chame `encode` após gerar as entradas atuais no codificador do hospedeiro e antes de abrir o passe de saída. Execute o pacote retornado nesse passe. O [exemplo de integração](widgets.md#integração-com-um-aplicativo-wgpu) usa um anexo de uma única amostra.

`Renderer::from_device_with_samples` recebe a contagem de amostras do passe do hospedeiro (1 ou 4). Para janelas independentes e capturas, configure `RendererOptions::sample_count`. Quatro amostras ativam o MSAA com um destino interno de resolução. Uma amostra, o valor padrão, evita o anexo de cor adicional.

### Exemplo de janela de baixo nível

`zest-quad` usa um loop de eventos próprio do winit para testar subsistemas individuais. A demonstração desenha quadriláteros sobrepostos, uma textura xadrez e texto com recortes retangulares. O quadrilátero esquerdo muda de cor quando o ponteiro passa sobre ele. Eventos de redimensionamento e DPI atualizam a superfície e a geometria. Normalmente, um loop `Wait` aguarda eventos. Um temporizador só funciona quando o arraste de texto pode rolar o conteúdo além da borda da área de visualização. Os demais estados ociosos não solicitam quadros.

Clique no campo de texto para editar ou fora dele para retirar o foco. Use Ctrl no Windows e no Linux. No macOS, use Cmd nos atalhos marcados Ctrl/Cmd e Option nos marcados Ctrl/Option.

| Teclas | Ação no campo de texto |
| --- | --- |
| `← / →` | Mover na ordem visual em texto LTR e RTL. |
| `↑ / ↓` | Manter a posição horizontal desejada ao passar por linhas curtas ou quebradas. |
| `Shift + ← / → / ↑ / ↓` | Ampliar a seleção. |
| `Home / End` | Ir ao início ou fim lógico da linha exibida. No macOS, Cmd+←/→ também funciona. |
| `Ctrl/Cmd + Home / End` | Ir ao início ou fim do documento. No macOS, Cmd+↑/↓ também funciona. |
| `Ctrl/Option + ← / →` | Navegar pelos limites visuais das palavras. Shift amplia a seleção. Sem Shift, a seleção primeiro se reduz à borda visual indicada. |
| `PageUp / PageDown` | Avançar pelas linhas exibidas cerca de uma altura da área visível, mantendo a coluna e rolando com o cursor. Shift amplia a seleção. Da primeira ou última linha, mais um passo para fora leva à extremidade do documento. Combinações com Ctrl, Alt ou Cmd são consumidas sem ação. |
| `Enter` | Inserir uma quebra de linha. |
| `Backspace / Delete` | Excluir um grafema. |
| `Ctrl/Option + Backspace / Delete` | Excluir a seleção ou a palavra anterior ou seguinte na ordem lógica do texto em uma única operação que pode ser desfeita. |
| `Ctrl/Cmd + A` | Selecionar tudo. |
| `Ctrl/Cmd + Z` | Desfazer. |
| `Ctrl/Cmd + Shift + Z / Ctrl/Cmd + Y` | Refazer. |

Um clique posiciona o cursor pelo teste de posição do layout. Shift+clique amplia a seleção até aquele ponto. Um clique duplo seleciona uma palavra Unicode ou um trecho de pontuação ou espaços. Um clique triplo seleciona uma linha exibida, incluindo a quebra de linha se houver. Arrastar após um clique duplo ou triplo amplia a seleção por palavras ou linhas inteiras e mantém a unidade inicial completa ao cruzá-la.

A demonstração agrupa cliques do botão esquerdo quando o intervalo entre cada pressão e a anterior é de até 500 ms e a distância da primeira posição é de até 4 pixels lógicos. O quarto clique inicia outra série. Os limites são fixos e independem das preferências do sistema. Afastar-se mais, digitar, compor texto, rolar, mudar o foco ou o ciclo de vida, reconstruir o layout ou cancelar o ponteiro interrompe a série. Notificações nativas de ativação e desativação do IME entre cliques a preservam.

Segure o botão esquerdo e arraste para ampliar a seleção a partir de uma âncora fixa, inclusive através de grafemas, linhas quebradas e trechos RTL. Arrastar para fora da área visível do texto rola nessa direção até soltar o botão ou chegar à borda do documento. Soltar o botão, sair da janela, perder o foco, mudar o DPI ou o ciclo de vida ou iniciar a composição encerra o arraste.

A roda rola o campo sob o ponteiro sem mover a seleção nem tomar o foco de texto. Se a roda só enviar movimento vertical, Shift o transforma em horizontal. Uma linha equivale a 36 pixels lógicos. Os deltas em pixels físicos do touchpad são convertidos com o DPI da janela. Os deslocamentos se limitam ao conteúdo.

Usar a roda durante o arraste amplia a seleção até o ponteiro parado, mantendo a âncora. A posição de rolagem manual persiste entre redesenhos. Digitar, navegar ou mudar a composição volta a revelar o cursor. O cursor fixo permite suspender a renderização em repouso. Escape cancela uma composição ativa ou sai se não houver nenhuma.

Com o foco no campo e sem composição ativa do IME, Ctrl/Cmd+C, X e V copiam, recortam e colam texto simples. Copiar ou recortar sem seleção e colar texto vazio não têm efeito. Falhas na área de transferência são relatadas em stderr e o editor continua aberto. Feche a janela ou pressione Esc para sair.

O Linux requer driver e carregador Vulkan e X11 ou Wayland. A CI instala as bibliotecas nativas de desenvolvimento listadas no fluxo de trabalho. O Windows requer um driver funcional de DX12 ou Vulkan.

### Escolher um backend gráfico

`RendererOptions::default()` usa `Backend::Auto`. No Windows, tenta DX12 e depois Vulkan. No Linux, usa Vulkan e nas plataformas Apple, Metal. Se a inicialização falhar, Auto tenta a próxima API. `renderer.backend()` indica a API escolhida e `renderer.backend_failures()` preserva as falhas anteriores e suas etapas de inicialização. Escolher explicitamente um backend indisponível ou incompatível com o destino gera um erro sem tentar outro.

O `Renderer` de baixo nível escolhe o backend na construção. Seu método `device_lost_reason()` relata a [perda de dispositivo wgpu](https://docs.rs/wgpu/30.0.1/wgpu/enum.DeviceLostReason.html) separadamente dos erros de validação. O executor de janelas nativas recria o dispositivo com as opções originais e mantém o estado da interface. Veja como [gerenciar o tempo de vida do renderizador](widgets.md#várias-janelas). A demonstração aceita as mesmas opções via `--backend`.

```sh
cargo run -p zest-quad -- --backend dx12 --smoke
cargo run -p zest-quad -- --backend vulkan --smoke
```

Em Rust, passe `RendererOptions { backend: Backend::Vulkan, ..Default::default() }` para `Renderer::with_options`. O renderizador escolhe uma superfície sRGB RGBA8 ou BGRA8 com apresentação FIFO. Uma superfície de tamanho zero fica suspensa até voltar a ter tamanho diferente de zero. O fluxo de janela detém a janela por meio de `Arc` e restringe as operações de superfície à thread de criação.

### Estatísticas de quadro

Cada primitiva visível usa `zest::gpu::FrameStats::INSTANCE_BYTES` de dados de instância, atualmente 88 bytes incluindo o deslocamento fora do eixo. O shader de vértices expande um retângulo em dois triângulos e uma instância triangular em um triângulo visível. Preenchimentos sólidos, linhas, gradientes, triângulos de caminhos e retângulos arredondados podem compartilhar uma chamada de desenho com imagens. Uma mudança de textura amostrada, limite de camada ou operação de fundo inicia outra sequência. Uma imagem entre dois preenchimentos sólidos é desenhada com eles em uma única chamada, mantendo a ordem de desenho.

Bitmaps de texto pequenos compartilham um atlas com limite de tamanho. Dois slots de buffer reutilizáveis crescem para capacidades em potências de dois dentro dos limites do dispositivo. Uma lista vazia limpa o destino sem alocar um buffer de instâncias. Os contadores de CPU de `last_frame_stats()` mostram o número de primitivas, chamadas de desenho, bytes de instâncias enviados e capacidade do buffer escolhido.

Recortes arredondados, recortes transformados e [gradientes com várias paradas](paths.md#gradientes-com-várias-paradas) compartilham um buffer opcional de armazenamento de fragmentos. `clip_bytes` contabiliza índices de recorte por instância e vínculos de máscaras. `gradient_bytes` contabiliza quatro bytes de comprimento e 20 bytes por parada para cada conjunto de paradas alocado separadamente. Os clones compartilham esse envio mesmo com geometrias diferentes.

Todos os triângulos da malha avaliam o mesmo gradiente nos centros dos pixels físicos, mesmo com multiamostragem. O renderizador cria esse pipeline sob demanda. Ele exige dois grupos de vinculação e um buffer de armazenamento de fragmentos somente para leitura no dispositivo hospedeiro. Sem máscaras, formas simples, imagens, `LinearGradient` e `SrgbGradient` podem usar o pipeline padrão sem a tabela.

> O restante desta referência está disponível por enquanto em inglês.

`layer_count` counts visible isolated groups. `layer_bytes` is the size of
their resolved color pixels, excluding blur, alignment and multisampling.
`layer_reuses` counts matching resolved texture slots retained from the
previous frame. `trim_memory()` releases the renderer's retained slots.
`draw_calls` includes offscreen draws and replayed backdrop prefixes.
Each group renders into the enclosing rectangle of its transformed vertices,
rounded out to physical pixels and restricted to the viewport. Groups of the
same size share a multisample attachment. A 512 MiB budget covers resolved
layers, backdrop prefixes and their multisample attachments, charging each
texture in 64 KiB increments. Oversized plans fail before target allocation.

### Pixel checks and capture

`--smoke` presents 20 frames, requests a window resize, tests zero-size
suspend/resume, then reads offscreen renders back from the GPU. Eighteen
pixel samples check fractional DPI, bounds/orientation, padded row copies, sRGB
encoding and opaque/premultiplied-alpha blending (two byte tolerance). Additional
checks render 129 quads in one draw, test clipped gradients and shared triangle
edges at four device scales, nested clips and reversed painter order,
grow/reuse buffers, and check every pixel in a clear-only capture. The first two
onscreen frames test empty slots before their first vertex buffer allocation.

Image checks cover padded RGBA upload, UV crop/orientation, clipping, tint/alpha,
material order, adjacent batching, stale/foreign handles and fence retirement.
Smoke uses a 4 KiB texture upload ring, uploads 64 retained images through repeated
wraps, verifies every image in a later grid, and checks oversized dedicated
staging followed by another ring upload. To save
the demo display list rendered offscreen as PPM:

```sh
cargo run -p zest-quad -- --smoke --capture target/quad-smoke.ppm
```

Text checks shape Latin/Cyrillic/Arabic with explicit fallback fonts, upload
white coverage textures, and compare every readback pixel to the CPU coverage
blended on black in linear space (two byte tolerance after sRGB encoding).
They cover DPI 1/1.25/1.5, clipping and texture retirement. This verifies the
CPU-to-GPU path; it does not replace independent reference shaping goldens.

Editor smoke replays the same binding used for real keyboard/IME events, checks
selection/caret/preedit pixels, verifies that selection changes do not upload
text again, and exercises IME clear/commit/undo, focus cancellation, caret/drag
scrolling, wheel normalization at fractional DPI, clipped drag highlight pixels,
candidate-area bounds and texture retirement. Pointer tests use controlled elapsed
time for stationary-edge autoscroll, limit its step after a stall, and verify it
stops at document boundaries or capture cancellation. Native IME candidate
windows and actual keyboard layouts still require manual platform testing;
event replay does not establish their behavior.
Navigation checks cover vertical goal columns, visual movement in mixed bidi
text, Shift extension, ligature/grapheme boundaries, empty documents and soft-wrap
affinity. Page tests also cover tiny/extreme viewport heights, fractional DPI,
short lines, trailing empty lines and progression through narrow wrapped bidi
text. GPU checks verify the caret moves between visual lines even when its byte
offset is unchanged, page scrolling retains its viewport-relative height, Shift
page selection paints correctly and navigation reuses the same bitmap/image.
Controlled-time pointer tests and GPU replay exercise double/triple-click
selection, whole-word drag reversal, RTL, newline copy and highlight pixels
without accessing the system clipboard or sleeping between synthetic presses.

`Renderer::capture` and `capture_list` provide synchronous packed sRGB RGBA8 readback for tests and
screenshots. Ordinary rendering never reads pixels back. Validation and device
loss errors from a standalone device are surfaced as `RenderError`. Recreate
the renderer after a terminal device error. Host-owned devices keep their own
error handlers. Platform validation layers and loader diagnostics depend on
the system configuration.

## Display lists and clipping

[Cache a display list](#cache-a-display-list) · [Clip geometry and renderer upgrades](#clip-geometry-and-renderer-upgrades)

`zest::paint` is available without the GPU feature. `DisplayList` is an immutable
paint snapshot; `Painter` validates geometry/colors/UVs, preserves declaration order,
intersects nested clips and omits fully clipped or transparent primitives:

```rust
use zest::{geometry::Rect, paint::{DisplayList, Quad}};

let list = DisplayList::build(|p| {
    p.quad(Quad {
        bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
        color: [1.0, 0.0, 0.0, 1.0],
    })?;
    p.with_clip(Rect::from_xywh(20.0, 20.0, 40.0, 40.0), |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0.0, 0.0, 100.0, 80.0),
            color: [0.0, 0.0, 1.0, 0.5],
        })
    })
}).expect("valid paint data");
assert_eq!(list.len(), 2);
```

Pass the snapshot to `Renderer::render_list` or `capture_list`. Single-quad
`render`/`capture` calls and the `zest::gpu::Quad` import remain available.

### Cache a display list

`DisplayListCache<K>` retains one CPU snapshot under an application-owned key.
`get_or_try_build(key, builder)` returns an `Arc<DisplayList>`; equal keys skip the
builder and share command buffers. Changed keys publish a new snapshot only on
success. Errors are returned, rather than substituting old paint; errors/panics
leave the previous entry available under its previous key. `get(&key)` reads only
a matching entry, and `clear()` releases cache ownership. Previously returned Arcs
remain immutable CPU snapshots. Keys need `PartialEq`, with no Clone/Default bound;
builder errors may use any type.

The caller must include every paint input in the key, or clear the cache when it
changes. This includes resource identities and device recovery. The cache owns no
GPU images and does not schedule/acknowledge frames; keeping an old Arc does not
keep its referenced textures alive. Scene invalidation, layout comparison and GPU
resource validation remain separate contracts.

The layout window uses this cache with geometry identity, visible interaction
flags, selection/modal decoration, tint, scrollbar geometry/appearance and text
image identities/bitmap bounds. Dirty/capture bookkeeping is excluded, so retrying
or acknowledging a frame can reuse its commands. Clearing/restoring GPU images
replaces cached image handles while retaining CPU paragraphs. GPU smoke compares
cached/direct commands and pixels across interaction, clipping and scrolling.

### Clip geometry and renderer upgrades

Nonfinite clips are errors; empty/negative clip extents hide their child scope.
Invalid quad input is rejected even when clipped out. A returned clip-scope error
rolls back its commands, and a failed list builder exposes no partial snapshot.
Child painters preserve the parent's clip without a mutable global clip stack.
Clipping trims axis-aligned rectangles and adjusts image UVs on the CPU.
`Painter::rounded_rect`, `gradient`, `fill_gradient`, `shadow`, `line` and
`circle` keep their original geometry when partly clipped. The shader computes
antialiasing coverage in physical pixels.
`Painter::triangle`, `triangle_gradient`, `fill_triangles` and
`fill_triangles_gradient` clip both winding orders. The
optional `paths` feature adds `PathMesh`, `Painter::mesh` and
`Painter::mesh_gradient`. See [vector drawing](paths.md).
`Painter::with_rounded_clip` applies a shared antialiased mask to every
primitive in a scope. Nested masks intersect without creating new draw calls.
Custom renderers should pair `DisplayList::primitives()` with
`DisplayList::rounded_clips()`. Each span indexes the original primitive
order. Iterate spans in reverse to visit enclosing masks before their children.

When updating a custom renderer from 0.2.0, handle `Primitive::GradientFill`
and `Primitive::GradientTriangle` by looking up each command's gradient
index in the same snapshot's `DisplayList::gradients()`. A
`Primitive::Layer { layer, count }` at index `i` groups the next `count`
commands, including any nested layer markers and transforms. Draw that
range over transparent black and composite it at `i`, then continue at
`i + 1 + count`. Apply masks indexed at the marker to the composite once.
Exhaustive error matches also need `PaintError::InvalidGradient` and
`PaintError::InvalidLayer`. Include `gradient_bytes`, `layer_count`,
`layer_bytes` and `layer_reuses` when constructing `gpu::FrameStats`, or use
`..Default::default()`.

## Image resources

[Texture uploads and retirement](#texture-uploads-and-retirement)

With the `gpu` feature, `Renderer::upload_rgba8(width, height, bytes)` accepts
top-to-bottom straight-alpha sRGB RGBA8 data and returns an `ImageId`. Use
`Painter::image(Image::new(id, bounds))` to include it in a display list.
`Image::uv` is a normalized rectangle within [0, 1]. The `tint` is straight-alpha
linear RGBA. Sampling defaults to nearest with clamp-to-edge at mip level zero.
Use [linear filtering](widgets.md#imagens) for smooth scaling. The shader
decodes sRGB through the texture format and respects the premultiplied flag.
Enable `images` for `ImageData::decode` and `ImageData::load`. For raw pixels,
use `ImageData::from_rgba8`
and `ui.image(&data)` for CPU images, or `Renderer::register_texture` and
`Image::from_texture` for an existing same-device texture. The widget API
supports contain, cover, stretch and tint. `ui.image_id` also makes the same
data available to a custom canvas. Visible clones share their uploaded texture.

### Texture uploads and retirement

On a standalone renderer, `upload_rgba8` uses a reusable staging ring with
aligned row pitches. The default capacity is 4 MiB. Set
`RendererOptions::upload_ring_capacity` to another power of two of at least
256 bytes within the adapter limit. Completion callbacks reclaim submitted
ranges. Ring exhaustion waits for completion, and an upload larger than the
ring uses a dedicated buffer. `wgpu` manages usage transitions and coherency.

Automatic widget textures and embedded renderers use `Queue::write_texture`.
`FrameRenderer` packs text into 512 × 512 RGBA pages with a default 4 MiB
budget. See the [embedding guide](widgets.md#integração-com-um-aplicativo-wgpu)
for controls, overflow and the lifetime of recorded bundles.
These writes take effect on the next queue submission. `upload_stats()`
reports direct queue uploads, ring uploads, bytes, pending ranges, wraps,
waits and dedicated allocations. The internal white texture is excluded.
`coherent` is always `None`. Ring capacity limits shared staging storage only.

`remove_image(id)` invalidates the handle immediately and queues native resources
for retirement after their last upload/draw submission completes. Later rendering,
captures and uploads collect completed entries; `wait_idle()` drains retirement
after waiting, and shutdown releases all owned resources. `image_stats()` counts
live user images and retired entries, excluding the internal white texture.
Stale handles, handles from another arena/renderer, and wrong resource kinds
cannot alias an image after slot reuse. Display lists with stale/foreign handles
fail before GPU submission and do not make the renderer terminal. Recreating a
renderer requires reuploading images; old IDs belong to its old resource arena.

The underlying `zest::resource::{ResourceArena, ResourceId}` is also available in
headless builds. It provides typed, arena-local generational identities; its
owner controls actual destruction. Resource marker types prevent mixing kinds
at compile time; exhausted generations retire slots instead of wrapping.

## Unicode editing model

[Selection and navigation](#selection-and-navigation) · [Composition, history and clipboard](#composition-history-and-clipboard)

Enable the facade's `text` feature to use `zest::text`, or depend directly on
`zest-text`. Its default editing model has no window, font, ECS or GPU dependencies. The deterministic
console demo (`cargo run -p zest-text-demo`) checks editing and composition;
it does not open a text editor window.

```rust
use zest::text::{Selection, TextBuffer};

let mut text = TextBuffer::new("Привет 👩🏽‍💻");
text.backspace().unwrap(); // remove o emoji inteiro de uma vez
assert_eq!(text.text(), "Привет ");
text.set_preedit("にほん", Some(Selection::caret("にほん".len()))).unwrap();
assert_eq!(text.text(), "Привет "); // o texto confirmado não muda
assert_eq!(text.display_text(), "Привет にほん");
text.commit_preedit("日本");
text.undo().unwrap(); // uma operação desfaz todo o texto confirmado de uma vez
assert_eq!(text.text(), "Привет ");
```

### Selection and navigation

`Selection` stores anchor/head as UTF-8 byte offsets and preserves direction.
Document selections must lie on extended grapheme boundaries. Movement and
deletion use [unicode-segmentation](https://docs.rs/unicode-segmentation/1.13.3/unicode_segmentation/)
to keep combining marks, emoji sequences and CRLF together. New carets snap
forward to a grapheme boundary after an edit merges adjacent clusters. Movement
is in logical string order. The optional paragraph layer provides visual bidi
movement, line navigation and layout hit testing for interactive editors. Text and line
endings are preserved verbatim.

`Movement::PreviousWord` / `NextWord` and `delete_previous_word()` /
`delete_next_word()` use Unicode word segments in logical string order. Backward
steps reach the previous segment's start; forward steps reach the next segment's
end, skipping intervening whitespace. Punctuation and emoji remain navigable
segments. Segmentation keeps full-document context for apostrophes and numbers,
and endpoints snap outward to extended grapheme boundaries. Existing selections
collapse before unextended motion; deletion replaces the selected range directly
and undo restores its original direction. This is Unicode segmentation, without
locale-specific dictionary or programming-language subword rules.

The paragraph layer adds `Navigation::WordLeft` / `WordRight` using Parley's visual
word boundaries, preserving bidi/wrap affinity and Shift anchors. It skips stops
inside model graphemes and resets the saved vertical goal column. Logical model
steps and visual paragraph steps can differ in mixed-direction text. Word motion
does not change history, rebuild the paragraph or upload another text image.
Word commands are blocked during preedit; an accepted deletion that changes no
text still reveals a manually hidden caret.

`Paragraph::move_selection_page(&selection, PageDirection::Down, height, extend)`
takes a positive finite viewport height in logical pixels; `PageDirection::Up`
moves backward. It uses displayed-line metrics, moves at least one line when
possible and clamps at the first/last line before reaching the document edge on
another outward step. Page and Up/Down moves share the saved horizontal goal,
including through short lines and grapheme normalization. Line lookup uses the
caret's center so small rounding overlaps between fractional-DPI line bounds do
not select a neighboring row. At wrapped bidi boundaries, it resolves the caret
affinity onto the target line to keep vertical navigation progressing. Invalid
heights and foreign snapshot states return
errors without mutation. Page navigation preserves history and the text image;
the demo shifts the viewport by the actual caret displacement, clamps it and
reveals the caret after manual scrolling. IME, focus and synthetic-event guards
also apply to page keys.

### Composition, history and clipboard

Preedit replaces the selected range only in `display_text()`. Its cursor is
relative to the preedit string and may use any UTF-8 scalar boundary. Invalid
document/preedit offsets return an error before mutation. During composition,
document edits, navigation and undo/redo return `CompositionActive`; the host
must commit or cancel first. An empty preedit cancels it. A commit may differ
from the last preedit or arrive without one. `display_selection()` and
`preedit_range()` project document-relative state into display-string byte offsets;
a hidden IME cursor returns None. `TextBuffer::clone()` makes an independent
copy including composition and bounded history, supporting staged edits.

Each actual replacement is one undo step, restoring text and directional
selection. Cursor-only changes and identical replacements retain redo; a new
text edit discards the redo branch. `HistoryLimits` bounds combined undo/redo by
edit count and UTF-8 delta payload bytes (defaults: 128 edits / 1 MiB). It excludes
allocation overhead and document/preedit storage. Oldest edits are evicted;
an edit larger than the budget succeeds but clears history so stale deltas cannot
be replayed. Zero in either limit disables history. `history_stats()` reports
both stacks and their combined payload size.

The `String` model scans grapheme boundaries and shifts text during edits.
It targets short UI fields. `zest-widgets` handles pointer selection and scrolling.
The `desktop` feature adds native winit input and clipboard integration.

The demo routes [winit IME events](https://docs.rs/winit/0.30.13/winit/event/enum.Ime.html),
enables IME only for text focus, and updates the candidate area from the visible
caret in logical window coordinates. It handles the empty preedit preceding a
commit as one text edit. Focus loss, IME disablement and Escape cancel pending
preedit; late commits are ignored until IME is enabled again. Key releases,
synthetic focus key events, shortcut payloads and control text are not inserted.
Ctrl+Alt text remains available for AltGr; Option text remains available on macOS.
Command shortcuts use physical A/Z/Y/C/X/V positions so switching to a Cyrillic
layout does not disable selection, history or clipboard commands; ordinary typing
uses the event's text payload.
The binding stages the model/history and paragraph layout before accepting an
edit. If a raster budget is exceeded, it keeps the last accepted document and
reports the rejection to stderr; an active native composition is reset.

The demo opens [arboard 3.7.0](https://docs.rs/arboard/3.7.0/arboard/struct.Clipboard.html)
lazily on the first clipboard command and retains it until the window closes,
including for Linux clipboard ownership. Image clipboard support is disabled;
the Linux build enables Wayland data control as well as X11 support. Clipboard
availability depends on the desktop session. The core text model and default
facade do not depend on an OS clipboard backend.

Copy preserves selection, navigation, history and the text image. Cut stages the
deletion and paragraph layout, writes the selected text, then accepts the edit;
a failed write or layout check keeps the document and history intact. Paste is
one undo step and converts CRLF and bare CR to LF, preserving tabs and Unicode
sequences. Other control characters are rejected; copying embedded NUL is also
rejected to avoid truncation on native backends. Incoming plain text and the
resulting pasted document are limited to 64 KiB of UTF-8, with paragraph raster
budgets still applying. Clipboard rejections leave the accepted document intact.
Unit tests and the GPU smoke replay use an in-memory provider, including injected
read/write failures, and do not access the host clipboard. Native clipboard
interaction still needs manual verification on each target desktop.

## Paragraph shaping and rasterization

[Fonts and bitmaps](#fonts-and-bitmaps) · [Paragraph navigation and limits](#paragraph-navigation-and-limits)

Enable `zest`'s `text-raster` feature (or `zest-text/raster`) for
`zest::text::raster::{Rasterizer, RasterOptions}`. Parley/Fontique 0.11.1 perform
font selection, Unicode shaping, bidi ordering and line wrapping; Swash 0.2.10
rasterizes monochrome outlines. These dependencies are optional; `text` alone
retains the small editing-only dependency set. No system fonts are discovered.

`Rasterizer::shape` returns immutable `ShapedText` with resolved fonts and glyphs.
`shape.measure(MeasureWidth::Definite(width))` returns logical typographic width,
height and line count; `MinContent` and `MaxContent` use actual line-breaking
passes. Width includes trailing whitespace and excludes ink overhangs. Measurement
reflows a cloned layout, preserving the original shaping; it creates no glyph
masks or RGBA bitmap. Shape options retain font-size/scale limits and the 64 KiB
text limit; measurement does not consume the bitmap dimension/pixel budget.
Shapes retain their font data after the rasterizer is dropped. They are
caller-owned; there is no global shaping cache or automatic font invalidation.
The current shaping API is part of `text-raster`, including its dependencies.

`Rasterizer::shape_weighted` accepts an OpenType weight. `ShapedText::reflow`
returns a reusable `ParagraphLayout` with navigation and selection geometry.
`Rasterizer::rasterize_region` takes a physical origin and size. It renders a
window of that layout, keeping selection identities valid across tile changes.
Large widget paragraphs cache visible 512 × 256 tiles. The complete paragraph
may exceed the per-bitmap limits.

`Rasterizer::paragraph_from_shape(&shape, width)` reflows and rasterizes a saved
shape into a `Paragraph` without font lookup or another shaping pass. Its width
is logical and its fonts/font size/DPI come from the shape (`shape.scale()`).
The receiving rasterizer needs no registered fonts. Raster width, dimension,
pixel and mask budgets remain enforced, so zero width is valid for measurement
but cannot produce a paragraph bitmap. The shape and prior paragraphs stay
unchanged after success or failure; each new paragraph has its own selection
snapshot identity. Retain it while only selection, tint or position changes.

```rust
use zest::text::raster::{RasterOptions, Rasterizer};

let mut raster = Rasterizer::new();
let families = raster.register_font(std::fs::read("assets/fonts/NotoSans.ttf").unwrap()).unwrap();
let bitmap = raster.rasterize("Привет, office!", &[families[0].as_str()],
    RasterOptions { font_size: 24.0, width: 400.0, scale: 1.5 }).unwrap();
// Com o recurso gpu, chame renderer.upload_rgba8(bitmap.width, bitmap.height, &bitmap.rgba8)
```

### Fonts and bitmaps

Register application-owned font bytes and supply an ordered list of registered
families for fallback. Missing characters produce tofu glyphs and increment
`metrics.missing_glyphs`. The demo/test fonts cover Latin/Cyrillic and Arabic,
not general CJK or emoji. Their source revision, SHA-256 hashes, copyrights and
SIL OFL 1.1 licenses are in [assets/fonts](fonts.md). The
`default-fonts` feature of `zest-widgets` includes both. `zest-text` itself uses
explicitly registered fonts. Distributions should retain the font licenses.

`RasterizedText` contains a white straight-alpha RGBA8 bitmap, physical bitmap
origin and dimensions, scale and logical typographic metrics. Ink bounds include
negative overhangs and accents beyond those metrics. To place a bitmap at logical
paragraph origin `(x, y)`, use image origin `(x + origin_x/scale, y + origin_y/scale)`
and size `(width/scale, height/scale)`; image tint supplies linear text color.
Coverage is alpha, so it is not sRGB encoded before upload. Normal GPU rendering
requires no readback.

Reuse one rasterizer per coarse UI context and retain the resulting bitmap/GPU
image until text, fonts, wrapping width or DPI changes. The demo reuses its image
across redraws and replaces it when text or DPI changes. The widget layer caches
shapes and reflowed paragraphs, then uploads visible text bitmaps. The GPU atlas
stores small bitmaps as units, so two different labels can contain duplicate
glyphs. The [CPU glyph cache](widgets.md#máscaras-de-glifos) reuses masks across
different labels. Rendering uses grayscale outlines. Color emoji and rich text decorations
remain outside this path.

### Paragraph navigation and limits

`Rasterizer::paragraph` returns an immutable `Paragraph` retaining that same
layout plus its bitmap. `caret`, `selection_rects` and `hit_test` use logical
coordinates relative to the paragraph origin. UTF-8 offsets are validated;
scalar offsets inside a shaped cluster resolve to cluster geometry. Hit testing
snaps forward to a grapheme boundary accepted by `TextBuffer`. These byte-only
methods canonicalize bidi/soft-wrap affinity. Interactive editing uses
`Paragraph::layout_selection` or `selection_at` to create a `LayoutSelection`,
then `move_selection` with `Navigation`, or `move_selection_page` with a viewport
height and `PageDirection`, plus an extension flag. The state retains both
endpoint affinities and the horizontal goal for repeated vertical moves.
`selection_caret` and `selection_geometry` use that retained visual state;
`extend_selection` preserves the pointer anchor's affinity. `selection()` gives
grapheme-aligned model byte offsets. `same_position()` compares visual endpoints,
not the saved vertical goal column.

`selection_at_granularity(x, y, SelectionGranularity::Word)` selects the pointed
Unicode word segment; `Line` selects a displayed row including its hard line
break, and `Grapheme` places a caret. Range endpoints snap outward to extended
grapheme boundaries. `extend_selection_granularity` takes the original selection
from the press, coordinates and the same granularity on every drag update; it
keeps that complete initial word/line when crossing it. Whitespace, punctuation,
wrapped lines, empty paragraphs and final empty lines have defined selections.
These operations share the paragraph snapshot/coordinate validation and leave
the text, history and bitmap untouched. The demo handles click timing in its
pointer binding; the text library does not read a system clock.

Layout selections belong to one immutable snapshot. Using them with another
paragraph returns `ForeignSelection`; rebuild them from model offsets after text,
font, wrapping width or DPI changes. The demo clears cached navigation on a layout
rebuild or model edit, and blocks navigation while IME preedit is active.
The demo projects the editing model's display selection into these snapshots,
paints selection behind text and preedit underlines/caret above it, and clips
everything to the field viewport. Selection-only changes reuse the same bitmap
and GPU image.
`Paragraph::content_size()` includes trailing whitespace, bitmap ink and the
line-end carets in the positive scroll extents from the paragraph origin, allowing
the viewport to reach whitespace and a final empty line. Negative ink overhangs
remain available through the bitmap's origin/dimensions.

Each call accepts at most 64 KiB of text. Registered input font bytes total at
most 16 MiB. Output is limited to 4096 pixels per dimension and 4 Mi pixels;
retained intermediate glyph masks have a separate 4 MiB limit. These limits do
not bound the libraries' internal caches or all temporary allocations. Font size
must be positive and at most 256 logical units, physical font size 1–512 pixels,
scale positive and at most 8, and physical wrapping width 1–4096 pixels for the
whole-bitmap paragraph constructor. Invalid
options, unknown fonts and budget failures return errors. Use trusted font assets.

## Scene updates

`Scene::update` declares the complete scene. `Scene::update_children` declares all
children of an existing container, recursively, without rebuilding its ancestors
or sibling branches:

```rust
use zest::Scene;

let mut scene = Scene::default();
let mut panel = None;
scene.update(|ui| {
    panel = Some(ui.container("panel", |ui| {
        ui.button("save", "Save");
    }));
    ui.button("status", "Ready");
}).expect("unique widget keys");

scene.update_children(&panel.unwrap(), |ui| {
    ui.button("save", "Save changes");
}).expect("valid panel and unique widget keys");
assert_eq!(scene.stats().nodes, 3); // o nó status é mantido
```

The partial builder starts inside the target container's identity path. Repeat
only scopes declared inside it; do not redeclare the target. Omitted descendants
are removed, so an empty builder clears the container. Retained widgets keep
their ECS entities and interaction state; removing a widget clears its focus.
Removing a modal root also closes its nested scopes, restores saved focus when
available and refreshes scene-wide input eligibility/paint. Unknown targets,
leaves used as targets, duplicate IDs and declarations
outside the target subtree are rejected before scene mutation.

`roots()` and `children(&id)` expose declaration order without exposing ECS types.
Child lookup returns `None` for an unknown ID and an empty slice for an existing
empty node. The retained hierarchy lets partial reconciliation walk only the
old and new descendants of the chosen container. Updates remain synchronous
and explicit; there is no automatic dependency tracking. The optional layout
tree is synchronized separately.

## Coordinates

`zest::geometry` separates logical window pixels, physical device pixels and
canvas document coordinates at compile time:

```rust
use zest::geometry::{Logical, Point, Rect, ScaleFactor};

let scale = ScaleFactor::new(1.25).expect("valid DPI scale");
let bounds = Rect::<Logical>::from_xywh(0.0, 0.0, 100.0, 40.0);
assert!(bounds.contains(Point::<Logical>::new(10.0, 5.0)));
let physical = bounds.to_physical(scale);
assert_eq!(physical.size.width, 125.0);
```

Coordinates use `f64`. DPI conversion preserves fractional pixels; platform
adapters will choose the rounding policy for integer surface sizes. Scale factors
must be finite and positive. `CanvasTransform` maps document coordinates to
logical pixels independently of DPI.
Rectangle containment includes minimum edges and excludes maximum edges;
intersection returns `None` for empty, touching or disjoint bounds. Bounds with
nonfinite coordinates, sizes or maximum edges are treated as empty.

## Reconciliation baseline

```sh
cargo bench -p zest-core --bench reconciliation --locked
cargo bench -p zest-core --bench reconciliation --locked -- --smoke
```

The full benchmark runs 1,000 and 10,000 keyed buttons under one container. It
measures unchanged declarations, keyed reversal, one changed label and alternating
insertion/removal. Each scenario warms up for 10 updates, then reports nearest-rank
p50/p95/p99 over 100 samples. Timing includes the immediate builder, string and ID
allocation, duplicate validation and ECS reconciliation; key preparation and
correctness checks run outside the timed section. This measures complete scene
updates even when one label changes, rather than partial rebuild performance.

Every iteration checks mutation counts, retained focus/hover, node count and stable
archetype count. The smoke mode uses 100 buttons, two warmup updates and four
samples to exercise these checks in CI; its percentiles are not performance data.
The harness uses the standard library and adds no dependencies. Record the CPU,
OS, Rust version and power/build settings alongside results when comparing runs.
`FullSidebar` and `PartialSidebar` also compare the same one-button panel beside
the large list: both change its label on every update, using a complete scene
declaration or `update_children`, respectively. The partial path retains the
large list and validates the panel's identity, label and hierarchy after each
sample. Partial updates still rebuild the entire selected subtree; changing one
button in a flat list requires declaring that list's other children.

These timings cover CPU reconciliation only. The [widget frame benchmark](performance.md)
also measures layout, text, animation and paint. Measure presentation,
allocation counts and idle wakeups separately. CI has no timing gate.

CI is configured for formatting, Clippy, tests, the headless/text demos and benchmark
smoke checks on Windows, Linux and macOS. Linux additionally runs the quad/pixel
smoke under Xvfb with Mesa software Vulkan. A separate Linux job tests minimum
Rust 1.95. CI also cross-checks the Android ARM64 entry point. Local GPU checks
cover Windows on DX12 and Vulkan, Ubuntu 24.04 under WSL with Mesa software
Vulkan on X11 (Xvfb) and Wayland (Weston), and the Android 15 x86_64 emulator.
Antialiased edge pixels can vary slightly between backends. A real macOS/Metal
run and physical mobile hardware still need separate verification.

## Structure

- `zest` re-exports the public modules selected by Cargo features.
- `zest-core` owns the scene, input state, events, semantics and resources.
- `zest-layout` retains Flexbox trees and immutable logical snapshots.
- `zest-text` handles Unicode editing, explicit fonts, shaping and rasterization.
- `zest-paint` builds ordered, clipped, renderer-independent display lists.
- `zest-widgets` builds controls, themes, virtual lists, custom canvases and frames.
- `zest-gpu` renders WESL-based pipelines with the safe `wgpu` API.
- `zest-platform` runs native windows, translates input and exposes optional desktop accessibility.
- `zest-extras` adds application commands, history and virtualized editor controls.
- `demos` contains the gallery, workbench, adaptive journal and low-level examples.
- Local `examples` checkouts are reference material outside the workspace.

## License

Source code is licensed under [Apache-2.0](../../LICENSE). Bundled Noto fonts retain
their [SIL OFL 1.1 licenses](fonts.md).
