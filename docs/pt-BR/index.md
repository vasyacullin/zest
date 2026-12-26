# Documentação do Zest UI para quem desenvolve em Rust

[Zest](README.md) · [English](../index.md) · [Русский](../ru/index.md) · [简体中文](../zh-CN/index.md) · [Español](../es/index.md) · [日本語](../ja/index.md) · **Português (Brasil)**

Crie um aplicativo de desktop, adicione controles ao seu renderizador wgpu ou teste uma tela sem abrir uma janela. Os guias cobrem o Zest 0.3.0 com Rust 1.95 ou posterior. Instale [`zest-ui`](https://crates.io/crates/zest-ui) e importe como `zest`.

## Primeiros passos

| Quero… | Por onde começar | Próximo passo |
| --- | --- | --- |
| Ver um aplicativo em ação | [Gallery, Studio e Material Lab](demos.md) | [Executar a demonstração no navegador](webgpu.md) |
| Criar a primeira janela | [Um contador](README.md#criar-um-aplicativo) | [Um formulário e um teste sem janela](quickstart.md#criar-uma-janela) |
| Escolher uma biblioteca gráfica para Rust | [Quando usar o Zest](choosing-zest.md) | [Comparação de CPU e dados brutos](benchmarks.md) |
| Atualizar ou reduzir dependências | [Instalação e migração](reference.md#criar-um-aplicativo) | [Tabela de recursos do Cargo](reference.md#escolha-dos-recursos) |

## Criar e depurar uma interface

- [Widgets e layout](widgets.md) aborda chaves estáveis, foco, teclado, toque, menus, Flexbox, Grid e listas virtuais.
- [Componentes de edição](extras.md) aborda comandos, desfazer, grades de dados, conclusão de código e acoplamento entre janelas.
- [Temas](themes.md) explica a aparência do sistema, arquivos JSON, recarga automática e edição visual.
- [Desenho vetorial](paths.md) aborda caminhos de Bézier, gradientes, camadas isoladas e recorte.
- [Inspetor e reprodução](devtools.md) explica como selecionar um widget, examinar o atlas de texturas e reproduzir uma sequência de entrada.
- [Acessibilidade](accessibility.md) aborda AccessKit, TalkBack e VoiceOver. Antes de publicar, confira a [cobertura e as licenças das fontes](fonts.md).
- [Desempenho](performance.md) mostra como medir o custo dos quadros, o cache de texto, a rolagem e o trabalho da GPU.

## Integração com o aplicativo hospedeiro

- [Janelas no desktop](widgets.md#várias-janelas) · [Menus, bandeja e notificações](widgets.md#decoração-de-janelas-e-serviços-do-desktop) · [Testes sem janela](widgets.md#como-controlar-um-aplicativo-sem-janela)
- [Integração com wgpu](widgets.md#integração-com-um-aplicativo-wgpu) · [Materiais WESL personalizados](devtools.md#materiais-wesl) · [API de menus incorporados](reference.md#escolha-da-api-de-menus)
- [Android](android.md) · [iOS (experimental)](ios.md) · [WebAssembly e WebGPU](webgpu.md)

## Consultar a API ou contribuir

- [Referência técnica](reference.md) · [API do Rust no docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Código-fonte](../../src/lib.rs)
- [Lista de tarefas](checklist.md) · [Verificações](reference.md#mais-exemplos-e-verificações) · [Publicação dos pacotes](publishing.md) · [Licença](../../LICENSE)

Escolha um idioma no topo de qualquer guia para abrir a tradução da mesma página. Os exemplos mantêm os identificadores do Rust e os rótulos das demonstrações para facilitar a busca no código.
