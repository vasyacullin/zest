# Lista de tarefas de desenvolvimento do Zest UI

[Zest](README.md) · [Documentação](index.md) · [English](../checklist.md) · [Русский](../../todo.md) · [简体中文](../zh-CN/checklist.md) · [Español](../es/checklist.md) · [日本語](../ja/checklist.md) · **Português (Brasil)**

**Nesta página** · [1. Ferramentas de desenvolvimento](#1-ferramentas-de-desenvolvimento) · [2. Novos componentes](#2-novos-componentes) · [3. Estilos semelhantes a CSS](#3-estilos-semelhantes-a-css) · [4. Renderização e efeitos](#4-renderização-e-efeitos) · [5. Recursos para editores](#5-recursos-para-editores) · [6. Plataformas](#6-plataformas)

## 1. Ferramentas de desenvolvimento

- [x] Mover o [inspetor da Gallery](../../demos/gallery/src/demo.rs) para a biblioteca e permitir abri-lo com [F12](devtools.md).
- [x] Selecionar um widget com o mouse e destacar seus limites na tela.
- [x] Exibir a árvore ECS, o ID do widget, os estilos, as dimensões e o estado do foco.
- [x] Adicionar gráficos de tempo por quadro, carga da CPU e da GPU e uso de memória.
- [x] Destacar as áreas redesenhadas e mostrar o que provocou o redesenho.
- [x] Adicionar um visualizador do atlas de texturas.
- [x] [Gravar e reproduzir](devtools.md#gravar-um-cenário) ações do usuário para testar cenários novamente.

## 2. Novos componentes

- [x] Oferecer **[menus em vários níveis](quickstart.md#menus-aninhados)** com barra horizontal, lista vertical, submenus, menus de contexto, navegação por teclado e ação de voltar em telas estreitas.
- [x] Ampliar o **[`DataGrid`](extras.md#grades-editáveis-e-datas)** com edição de células, reordenação de colunas e filtros na [tabela virtual](../../crates/zest-extras/src/table.rs).
- [x] Adicionar destaque de sintaxe, números de linha e preenchimento automático ao **[`CodeEditor`](extras.md#inspecionar-dados-e-editar-código)**.
- [x] Adicionar ao **`DatePicker`** um calendário para selecionar uma data ou um intervalo.
- [x] Adicionar notificações animadas com **`Toast`**.
- [x] Permitir formatação e links em trechos individuais com **`RichText`**.
- [x] Adicionar gráficos e diagramas interativos com **`Plot`**.
- [x] Conectar **`FileDialog`** aos seletores de arquivos e pastas do sistema.
- [x] Editar as paradas de cor do **[`GradientEditor`](widgets.md#edição-de-gradientes)** com mouse, toque ou teclado e [exportar código pela Gallery](demos.md#editor-de-gradientes).

## 3. Estilos semelhantes a CSS

- [x] Encadear métodos para configurar fundo, raio dos cantos, espaçamento interno, sombra e transições.
- [x] Oferecer suporte a [CSS Grid](widgets.md#grade-e-estilos-de-controles) junto com Flexbox.
- [x] Permitir que os temas substituam estilos de componentes específicos.
- [x] Criar um editor visual de temas com [recarga em tempo real](themes.md#recarga-automática).

Exemplo de estilo de botão

```rust
ui.add(
    Button::new("Save")
        .bg(Color::rgb(0x0067c0))
        .rounded(12.0)
        .padding(16.0)
        .shadow(Shadow::medium())
        .transition(150),
);
```

## 4. Renderização e efeitos

- [x] Adicionar [carregamento de imagens](widgets.md#painéis-imagens-e-efeitos) PNG, JPEG, WebP e SVG.
- [x] Implementar gradientes, desfoque de fundo e painéis de vidro.
- [x] Oferecer [preenchimentos lineares, radiais e cônicos](paths.md#gradientes-com-várias-paradas) com várias cores, transições abruptas e repetição.
- [x] Adicionar [opacidade de grupo e filtros de cor](paths.md#camadas-isoladas) a desenhos, painéis e janelas incorporadas. Verificar as [camadas na Gallery](demos.md#misturador-de-camadas) e a atualização de texturas na passagem de renderização do aplicativo.
- [x] Permitir girar e redimensionar widgets e considerar as transformações ao processar a entrada.
- [x] Permitir que os componentes usem [shaders WESL](devtools.md#materiais-wesl) personalizados.
- [x] Medir o tempo da GPU em cada etapa do quadro.
- [x] Repetir as [medições de rolagem sem compilações em segundo plano](performance.md#scroll-sem-compilações-em-segundo-plano). Com o cache, o p95 caiu de 0,396 para 0,333 ms e de 0,397 para 0,334 ms nas duas séries. A [lentidão inicial](performance.md#exemplo-de-resultados) não se repetiu.

## 5. Recursos para editores

- [x] Salvar e restaurar o layout, os tamanhos e as abas ativas dos [painéis acoplados](extras.md#divisão-e-acoplamento-de-painéis).
- [x] Permitir [arrastar abas entre janelas](demos.md#acoplar-abas-entre-duas-janelas).
- [x] Adicionar uma API comum de arrastar e soltar para transferir dados entre widgets.
- [x] Implementar `#[derive(Inspect)]` para gerar automaticamente inspetores de propriedades de estruturas Rust.

Exemplo de inspetor de propriedades

```rust
#[derive(Inspect)]
struct Material {
    color: Color,
    roughness: f32,
    metallic: f32,
    enabled: bool,
}

ui.inspect(&mut material);
```

## 6. Plataformas

- [x] **[Tema nativo](quickstart.md#aparência-do-sistema)** — permitir que o desenvolvedor ative as cores, as fontes e os estilos de controles do sistema atual com `WindowOptions::with_native_theme(true)`. Manter o tema do aplicativo por padrão.
- [x] **[Web](webgpu.md)** — criar um aplicativo Zest completo para o navegador com WebAssembly e WebGPU.
- [x] **[Android](android.md)** — aprimorar a entrada via IME e as alças de seleção de texto do sistema.
- [x] **Android** — conectar o TalkBack à árvore de acessibilidade do Zest.
- [x] **[iOS](ios.md)** — adicionar seleção de texto do sistema e suporte ao VoiceOver.
- [ ] **iOS** — verificar entrada, seleção e acessibilidade em um dispositivo físico. Adiado a pedido do usuário.
- [x] **[Desktop](widgets.md#decoração-de-janelas-e-serviços-do-desktop)** — adicionar menus do sistema, ícone na bandeja e notificações nativas.
- [x] **Desktop** — permitir personalizar a barra de título das janelas.
