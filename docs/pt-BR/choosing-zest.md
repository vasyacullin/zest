# Quando escolher o Zest para uma interface em Rust

[Zest](README.md) · [Documentação](index.md) · [English](../choosing-zest.md) · [Русский](../ru/choosing-zest.md) · [简体中文](../zh-CN/choosing-zest.md) · [Español](../es/choosing-zest.md) · [日本語](../ja/choosing-zest.md) · **Português (Brasil)**

**Nesta página** · [Em quais projetos o Zest se encaixa?](#em-quais-projetos-o-zest-se-encaixa) · [O Zest usa modo imediato ou retido?](#o-zest-usa-modo-imediato-ou-retido) · [Quais recursos do Cargo devo ativar?](#quais-recursos-do-cargo-devo-ativar) · [Como muda a forma de escrever uma interface com Zest, egui, Iced e Slint?](#como-muda-a-forma-de-escrever-uma-interface-com-zest-egui-iced-e-slint) · [Como o Zest se compara a GPUI, gpui-fast e dear-imgui-rs?](#como-o-zest-se-compara-a-gpui-gpui-fast-e-dear-imgui-rs) · [O que verificar antes de publicar?](#o-que-verificar-antes-de-publicar)

O Zest é uma biblioteca gráfica em Rust para aplicativos que precisam de controles de modo imediato, layout persistente e renderização opcional com wgpu. Para avaliá-lo, implemente uma interação do seu aplicativo e teste-a primeiro sem janela e depois na GPU de destino.

## Em quais projetos o Zest se encaixa?

| Projeto | O que o Zest oferece | O que experimentar |
| --- | --- | --- |
| Editor de desktop | Paleta de comandos, desfazer, tabelas virtuais, painéis acopláveis e inspetor de propriedades | [Mover uma aba entre janelas](demos.md#acoplar-abas-entre-duas-janelas) |
| Ferramenta para jogos ou visualizador | Quadro de interface com dados próprios e pacote de comandos para uma passagem wgpu existente | [Desenhar uma textura dinâmica](widgets.md#integração-com-um-aplicativo-wgpu) |
| Aplicativo de entrada de dados | Campos nomeados, entrada via teclado e testes sem janela | [Enviar um formulário em um teste](quickstart.md#testar-o-formulário-sem-janela) |
| Ferramenta de design | Gradientes editáveis, caminhos vetoriais, camadas isoladas e temas JSON com atualização em tempo real | [Alterar um gradiente e copiar o código Rust](demos.md#editor-de-gradientes) |

## O Zest usa modo imediato ou retido?

Os dois. A cada quadro, o aplicativo declara os controles em uma closure. Um `Context` persistente acompanha a identidade, o foco, a rolagem e o layout. Os dados pertencem ao modelo. Use uma chave estável para cada linha que possa mudar de posição. O [guia de widgets](widgets.md#identidade-e-entrada) explica como as chaves são mantidas na reordenação.

## Quais recursos do Cargo devo ativar?

Escolha `desktop` para uma janela nativa, `widgets` para preparar quadros apenas na CPU ou `widgets,gpu` para compartilhar o renderizador. A compilação padrão oferece uma cena de baixo nível e comandos de desenho. O pacote no crates.io é [`zest-ui`](https://crates.io/crates/zest-ui). O workspace local usa [crates separados](reference.md#structure). Confira a [tabela de recursos](reference.md#escolha-dos-recursos) antes de copiar as importações.

## Como muda a forma de escrever uma interface com Zest, egui, Iced e Slint?

| Biblioteca | Onde o clique no botão atualiza o contador? |
| --- | --- |
| [Zest](README.md#criar-um-aplicativo) | A closure da vista em Rust verifica `.clicked()` e incrementa um valor capturado. O mesmo `Context` preserva o estado dos widgets e o layout entre quadros. |
| [egui](https://docs.rs/egui/latest/egui/) | A interface em modo imediato em Rust pode ler a resposta do botão e atualizar os dados do aplicativo na mesma função. |
| [Iced](https://book.iced.rs/architecture.html) | A vista associa o botão a uma mensagem. Uma função de atualização processa a mensagem e altera o modelo. |
| [Slint](https://docs.rs/slint/latest/slint/) | Um componente declarado com a linguagem de marcação `.slint` pode expor propriedades e callbacks ao Rust. A marcação pode ficar no próprio código ou em um arquivo separado. |

Para avaliar um editor, teste algo mais complexo que um contador. Mova uma linha enquanto um campo está com foco, desfaça a edição e repita a interação na CI. No Zest, comece com [chaves estáveis](widgets.md#identidade-e-entrada), [histórico](extras.md#desfazer-e-refazer) e um [teste sem janela](widgets.md#como-controlar-um-aplicativo-sem-janela). As medições de CPU a seguir comparam outro conjunto de bibliotecas.

## Como o Zest se compara a GPUI, gpui-fast e dear-imgui-rs?

Na [medição no Windows](README.md#testes-de-tempo-de-cpu-por-quadro), o p50 para preparar 4.800 retângulos coloridos foi de **516,4 µs** no Zest, **3.752,5 µs** no GPUI, **2.034,2 µs** no gpui-fast e **429,1 µs** no dear-imgui-rs. Na rolagem com 240 botões, as outras três bibliotecas tiveram p50 menor que o Zest.

A CPU estava com carga máxima. Os adaptadores produzem saídas diferentes e o teste exclui texto, execução na GPU e apresentação. Os resultados representam essas cenas em uma máquina. Para avaliar seu aplicativo, [recalcule a tabela ou execute a comparação](benchmarks.md), depois [meça o texto e a entrada real](performance.md#quadros-com-widgets) e analise a apresentação separadamente.

## O que verificar antes de publicar?

- **Aparência nativa.** O Zest desenha seus controles. O [estilo do sistema](themes.md#aparência-da-plataforma) usa cores, fontes e medidas da plataforma quando disponíveis. Teste a [ponte de acessibilidade](accessibility.md) com um leitor de tela.
- **Navegador.** A [demonstração em WebAssembly](webgpu.md) requer WebGPU. Ela desenha em um canvas e usa um campo HTML para a edição.
- **Dispositivos móveis.** O [Android](android.md) conta com editor nativo e integração com o TalkBack. O suporte ao [iOS](ios.md) é experimental. Confira a entrada, a seleção e o VoiceOver no aparelho.
- **Idiomas e fontes.** As [fontes incluídas](fonts.md) cobrem os exemplos em alfabeto latino, cirílico e árabe. Forneça fontes adequadas para chinês, japonês, coreano ou emojis.
- **Mudanças na API.** Consulte as [notas de migração](reference.md#migração-da-versão-02) antes de atualizar um renderizador próprio.
