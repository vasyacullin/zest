# Acessibilidade no Zest com AccessKit, TalkBack e VoiceOver

[Zest](README.md) · [Documentação](index.md) · [English](../accessibility.md) · [Русский](../ru/accessibility.md) · [简体中文](../zh-CN/accessibility.md) · [Español](../es/accessibility.md) · [日本語](../ja/accessibility.md) · **Português (Brasil)**

## Acessibilidade em dispositivos móveis

A [atividade Android](android.md) mapeia o escopo semântico ativo do Zest para controles nativos do TalkBack. A entrada de texto usa um editor Android com composição do IME e alças de seleção. O [hospedeiro experimental do iOS](ios.md) usa UIKit para edição e VoiceOver. As duas pontes usam posições UTF-16 para seleção e preservam a identidade dos widgets entre atualizações. Dê a cada campo uma chave estável e um nome acessível descritivo.

## Acessibilidade no desktop

Ative `accessibility` em `zest` para incluir o executor de desktop e o [AccessKit](https://github.com/AccessKit/accesskit). O executor configura um [adaptador](https://docs.rs/accesskit_winit/latest/accesskit_winit/struct.Adapter.html) por janela. Quando um cliente da plataforma solicita uma árvore, o Zest publica o escopo semântico ativo, o foco, os nomes, os valores, as ações e os limites físicos da área cliente. As atualizações seguintes enviam os nós alterados. Um adaptador inativo não projeta a árvore.

Dê nomes descritivos a todos os controles, inclusive botões só com ícone e campos editáveis. Em widgets compostos, declare um papel que aceite foco com `Ui::region` e forneça `SemanticProperties`. A identidade acessível acompanha a chave estável do widget. Uma solicitação tardia para uma instância removida não ativa a substituta. Com um modal aberto, apenas sua subárvore fica exposta.

```rust
use zest::prelude::*;

fn editor(ui: &mut Ui<'_>, name: &mut TextBuffer) -> bool {
    ui.heading("Project details");
    ui.add(TextEdit::new(name).named("Project name").byte_limit(256));
    ui.add_enabled(
        !name.text().trim().is_empty(),
        Button::new("Save").description("Save the current project").primary(),
    ).clicked()
}
```

O adaptador permite foco, ativação, definição e ajuste incremental de controles deslizantes, substituição integral de texto, controles expansíveis, menus de contexto e rolagem. Um proprietário registrado com `Ui::context_menu` aceita `ShowContextMenu`. Menus abertos expõem rótulos, dicas e estados de habilitação dos itens. A substituição respeita regras de quebra de linha, IME, limite de bytes e desfazer. Listas virtuais expõem apenas os itens montados, inclusive os extras fora da área visível.

### Intervalos de texto

Cada `TextEdit` visível publica o texto confirmado, o cursor e a seleção com direção. Os filhos `TextRun` descrevem quebras de linha, direção de escrita, inícios de palavras e coordenadas físicas do parágrafo exibido. Um grafema estendido como `👩🏽‍💻` conta como um caractere selecionável. Campos vazios e linhas em branco no fim aceitam o cursor. O texto de exemplo fica separado do valor editável.

`SetTextSelection` move o cursor ou seleciona trechos distintos. As duas extremidades devem pertencer ao mesmo campo ainda presente. Se o texto mudar antes da aplicação, a solicitação perde a validade. Enquanto o IME controla o campo, só o valor confirmado fica exposto. Os intervalos voltam após confirmar ou cancelar. Se um grafema ultrapassa 255 bytes UTF-8, o AccessKit não consegue representar seu comprimento. O acesso fica limitado ao valor inteiro até que o texto possa ser representado.

A ponte reutiliza os trechos quando só a seleção muda. Os grafemas são medidos apenas quando há um cliente de acessibilidade ativo. Em um hospedeiro próprio, consulte `Context::editor_snapshot` e use `Context::select_text` com os deslocamentos em bytes de `zest::text::Selection` que preservam a direção.

### Hospedeiro próprio

`zest::desktop::accessibility` reexporta os tipos compatíveis de `accesskit`. Mantenha uma instância de `Bridge` por janela, execute-a na thread da interface e passe a escala do quadro concluído. Entregue as atualizações em ordem. Chame `reset` ao receber nova solicitação da árvore inicial ou na desativação. Se `request` tiver êxito, o hospedeiro deve gerar o próximo quadro e publicar a atualização.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```rust
use zest::{desktop::accessibility::{Bridge, accesskit}, prelude::*};

let mut ctx = Context::new();
let frame = ctx.frame(FrameInput::new(320., 240.), |ui| {
    ui.button("Apply");
})?;
let mut bridge = Bridge::default();
let first = bridge.update(&ctx, frame.scale, "Preferences");
assert!(first.tree.is_some());
assert!(first.nodes.iter().any(|(_, n)| n.role() == accesskit::Role::Button));
# Ok::<(), UiError>(())
```

### Verificação

Os testes de plataforma enviam atualizações incrementais ao consumidor real do AccessKit. As três demonstrações de desktop ativam a ponte. No Windows, o teste rápido abaixo inicia o diário, pesquisa um registro, navega por seleção, confere o estado desativado e preenche uma nova entrada. Ele lê intervalos de texto, verifica seus limites, seleciona parte de cada campo via Windows UI Automation, salva a entrada na memória e fecha a janela.

```powershell
cargo test -p zest-platform --features accessibility --locked
cargo build -p zest-adaptive --locked
.\demos\adaptive\windows-uia.ps1
```

Se usar outro diretório de destino do Cargo, passe o caminho do executável com `-Executable`. Os testes automáticos não cobrem toda a experiência com leitor de tela. Verifique a ordem de leitura, os nomes e a navegação pelo teclado no sistema de destino.
