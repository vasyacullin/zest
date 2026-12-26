# Inspecionar uma janela do Zest e reproduzir a entrada

[Zest](README.md) · [Documentação](index.md) · [English](../devtools.md) · [Русский](../ru/devtools.md) · [简体中文](../zh-CN/devtools.md) · [Español](../es/devtools.md) · [日本語](../ja/devtools.md) · **Português (Brasil)**

Pressione **F12** no aplicativo com o hospedeiro nativo. Um hospedeiro próprio pode encaminhar `Event::Shortcut(Shortcut::function(12))` ou definir `ctx.inspector_mut().open = true`. Mantenha o mesmo contexto entre quadros.

- Ative **Pick widget** e passe o ponteiro sobre um controle para destacar os limites. O painel sai da frente. Clique para ver o identificador ECS, o estilo, os limites e o foco ou pressione Esc para cancelar. O seletor consome o clique e reabre no lado oposto. O contorno acompanha a transformação e o recorte atuais. Também é possível selecionar itens na árvore da cena.
- Ative **Show repaint regions** para ver widgets adicionados ou removidos, mudanças de layout, rolagem, alterações de estilo e invalidações de pintura. O inspetor guarda a lista de desenho anterior e compara os comandos de cada widget, inclusive animações e barras de rolagem. Uma textura atualizada no mesmo lugar pode mudar de pixels sem alterar os comandos. O destaque indica mudanças na interface. A apresentação pela GPU é uma etapa separada.
- Ative **Texture atlas** para ver os espaços de texto em uso em cada página do atlas. O hospedeiro recria as prévias com os bitmaps do quadro anterior sem ler da GPU. Na integração, forneça `FrameRenderer::atlas_pages(frame)` por meio de `ctx.inspector_mut().pages`.

## Gravar um cenário

Escolha **Record until F12**, execute as ações e pressione **F12** de novo. **Replay** envia as ações à janela atual nos intervalos originais e pode repetir comandos e edições. Restaure antes a tela inicial ou use um modelo de teste. F12 cancela a reprodução. Mudar a área visível ou perder o foco da janela também a interrompe. **Discard** descarta a gravação.

`Context::start_recording` inicia a gravação na memória. Cada quadro concluído armazena o estado da entrada e os eventos anteriores em ordem. Grave apenas o cenário necessário. O registro pode conter texto digitado e caminhos de arquivos arrastados.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```rust
use zest::prelude::*;

fn view(ui: &mut Ui<'_>) {
    ui.button("Continue");
}

let mut ctx = Context::new();
ctx.start_recording();
ctx.frame(FrameInput::new(640., 480.), view)?;
ctx.handle_event(Event::Shortcut(Shortcut::function(12)));
ctx.frame(FrameInput::new(640., 480.), view)?;
let recording = ctx.stop_recording().unwrap();

let mut replay = Context::new();
recording.replay(&mut replay, view)?;
assert!(replay.inspector().open);
# Ok::<(), UiError>(())
```

Recrie o estado inicial do aplicativo, as fontes e os recursos. A gravação não inclui o conteúdo de arquivos nem serviços externos. A reprodução executa a tela de novo, então use um modelo de teste para ações com efeitos colaterais. `replay_harness` controla um `zest::widgets::testing::Harness`. Os [testes de diagnóstico](../../crates/zest-widgets/tests/diagnostics.rs) cobrem gravação, seleção e regiões de redesenho.

## Interpretar os gráficos

O inspetor guarda até 120 amostras. O hospedeiro de desktop informa o tempo de construção do quadro, o uso de CPU do processo normalizado pelo paralelismo disponível e a memória residente em MiB. A porcentagem da GPU estima a fração do tempo real coberta pelas medições do Zest na GPU. Outros aplicativos e tarefas não relacionadas ficam fora do cálculo. Alguns adaptadores não oferecem consultas de tempo. Os contadores ausentes ficam indisponíveis. Hospedeiros próprios podem preencher os campos de `ctx.inspector_mut().performance`.

Para analisar a GPU separadamente, ative `FrameRenderer::profile_gpu(true)`. O retorno indica se o dispositivo pode coletar marcas de tempo. Leia `renderer.renderer().gpu_timings()` após consultar o dispositivo. Os resultados chegam de forma assíncrona. Confira o número de série antes de contar uma amostra. `upload_ms` mede a cópia do buffer de instâncias quando disponível e `draw_ms` o intervalo de desenho da interface. Veja os [testes de desempenho](performance.md).

## Materiais WESL

Ative o recurso `shaders` da fachada. Forneça uma função WESL chamada `material` com coordenadas UV normalizadas e quatro parâmetros uniformes. Crie o material uma vez no renderizador que exibirá a imagem.

```rust
# #[cfg(feature = "shaders")] {
use zest::{gpu::{FrameRenderer, Material}, prelude::*};

fn create(gpu: &mut FrameRenderer) -> Result<Material, zest::gpu::RenderError> {
    Material::new(gpu, r#"
        fn material(uv: vec2<f32>, params: vec4<f32>) -> vec4<f32> {
            return vec4(params.x, uv.y, uv.x, 1.0);
        }
    "#, 256, 128)
}
# }
```

`material.render(&gpu, [0.25, 0., 0., 0.])?` retorna um widget de imagem baseado em uma textura do dispositivo. Adicione-o com `ui.add(image)`. Renderizar novamente atualiza a mesma textura. Use materiais separados para imagens independentes. Ao retirar o componente, chame `material.remove(&mut gpu)?`. Recrie o material quando mudar de dispositivo. Veja o [teste de imagem na GPU](../../crates/zest-gpu/tests/material.rs).
