# Gráficos vetoriais no Zest

[Zest](README.md) · [Documentação](index.md) · [English](../paths.md) · [Русский](../ru/paths.md) · [简体中文](../zh-CN/paths.md) · [Español](../es/paths.md) · [日本語](../ja/paths.md) · **Português (Brasil)**

**Nesta página** · [Desenho vetorial](#desenho-vetorial) · [Gradientes com várias paradas](#gradientes-com-várias-paradas) · [Camadas isoladas](#camadas-isoladas) · [Recorte](#recorte)

## Desenho vetorial

A compilação padrão inclui `Painter::triangle`, `Painter::gradient`, `Painter::fill_gradient` e a transformação tipada `CanvasTransform`. O recurso `paths` adiciona malhas reutilizáveis do [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/) para preenchimento e contorno de caminhos. Funciona com ou sem widgets e GPU. O [diário de campo](../../demos/adaptive/src/art.rs) guarda ilustrações em cache e ajusta a mesma geometria a várias áreas de visualização.

> **Como copiar os exemplos em Rust.** As linhas que começam com `# ` (cerquilha e espaço) servem para os testes do rustdoc. Copie a lógica para a sua função e mantenha o seu tratamento de erros. Preserve os atributos do Rust como `#[derive(...)]`.

```rust
use zest::{
    geometry::{Canvas, CanvasTransform, Point, Rect},
    paint::{DisplayList, Gradient, LinearGradient, PaintError, path::{Path, PathMesh, point}},
};

let mut curve = Path::builder();
curve.begin(point(4., 40.));
curve.cubic_bezier_to(point(24., 8.), point(48., 48.), point(76., 10.));
curve.end(false);
let mesh = PathMesh::stroke(&curve.build(), 3., 0.1)?;

let bounds = Rect::from_xywh(12., 8., 320., 180.);
let view = CanvasTransform::fit(Rect::from_xywh(0., 0., 80., 45.), bounds).unwrap();
let ink = Gradient::angled(0., [
    (0., [0.37, 0.94, 0.53, 1.]),
    (0.5, [0.15, 0.79, 1., 1.]),
    (1., [0.88, 0.52, 1., 1.]),
]);
let list = DisplayList::build(|p| p.with_clip(bounds, |p| {
    p.gradient(LinearGradient::vertical(
        bounds, [0.04, 0.10, 0.15, 1.], [0.01, 0.02, 0.06, 1.],
    ).radius(12.))?;
    p.mesh_gradient(&mesh, view, bounds, &ink)
}))?;
assert!(!list.is_empty());
assert_eq!(list.gradients().len(), 1);
let document = Point::<Canvas>::new(24., 16.);
let pointer = view.map(document);
assert_eq!(view.inverse().unwrap().map(pointer), document);
# Ok::<(), PaintError>(())
```

Vértices, largura do traço e tolerância da curva usam unidades do documento. `PathMesh::fill` usa a regra par-ímpar. Use `fill_with_rule` para a regra de enrolamento não nulo. `stroke` arredonda pontas e junções. Clonar uma malha custa pouco. Aplique outra transformação ou cor ao desenhar. Cada triângulo visível entra na lista em ordem de pintura. O caminho é tessalado uma vez por construção. Se o zoom revelar segmentos, reconstrua com tolerância menor. A entrada deve ser geometria confiável do aplicativo.

Use `p.mesh(&mesh, view, color)` para um preenchimento sólido. Com `mesh_gradient`, a vista mapeia o caminho para pixels lógicos. Um único retângulo nesse espaço posiciona o gradiente no caminho inteiro, incluindo contornos e furos. Use `with_clip` para recortar a geometria. Para triângulos individuais, `p.triangle_gradient(points, bounds, &ink)` funciona mesmo sem `paths`. Compartilhe `bounds` entre triângulos vizinhos para alinhar as cores.

`CanvasTransform::fit` dimensiona os eixos de forma independente. Combine `Affine::scale`, `rotation`, `translation` e `then` para compor outra vista. A inversa mapeia a posição lógica do ponteiro para o documento. Confira o recorte retangular da área visível antes da seleção. O renderizador aplica o fator de DPI uma única vez.

### Gradientes com várias paradas

`LinearGradient` desenha um preenchimento horizontal ou vertical de duas cores. Use `Gradient` para mais paradas, direções arbitrárias e repetições. Ambos recebem RGBA linear sem pré-multiplicação e interpolam em luz linear com alfa pré-multiplicado. O [prelúdio dos widgets](widgets.md#edição-de-gradientes) também aceita valores sRGB de `Color` em pares `(offset, color)`.

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, Gradient, GradientSpread, PaintError},
};

let stripes = Gradient::linear([0., 0.], [0.25, 0.], [
    (0., [0.02, 0.06, 0.2, 1.]),
    (0.5, [0.05, 0.8, 0.6, 1.]),
    (0.5, [1., 0.6, 0.1, 1.]),
    (1., [0.4, 0.1, 0.3, 1.]),
]).spread(GradientSpread::Reflect);
let bounds = Rect::from_xywh(12., 8., 320., 180.);
let list = DisplayList::build(|p| p.fill_gradient(bounds, 16., &stripes))?;
assert_eq!(list.len(), 1);
assert_eq!(stripes.sample(0.5)?, [1., 0.6, 0.1, 1.]);
# Ok::<(), PaintError>(())
```

| Construtor | Como o Zest posiciona as paradas |
| --- | --- |
| `Gradient::angled(radians, stops)` | Cobre o retângulo na direção indicada. Zero aponta à direita e ângulos positivos giram no sentido horário. |
| `Gradient::linear(start, end, stops)` | Projeta no segmento entre dois pontos distintos. A proporção física determina a direção. |
| `Gradient::radial(center, radii, stops)` | Parte do centro e chega a 1 na elipse com os raios positivos indicados. |
| `Gradient::conic(center, radians, stops)` | Faz uma volta no sentido horário a partir do ângulo dado. Use a mesma cor nas duas pontas para evitar uma emenda visível. |

Pontos e raios são frações da largura e altura originais. O centro `[0.5, 0.5]` permanece no meio ao redimensionar. Forneça pelo menos duas paradas em ordem não decrescente de 0 a 1. Paradas vizinhas com a mesma posição criam uma borda nítida, com a última cor prevalecendo no ponto. As cores extremas preenchem as lacunas nas pontas. Fora do intervalo unitário, `Pad` mantém as cores extremas, `Repeat` reinicia o padrão e `Reflect` inverte a direção. `sample(t)` retorna RGBA linear sem pré-multiplicação para uma posição do gradiente.

Clones do gradiente compartilham as cores. Se um clone ou quadro anterior ainda as mantiver, `stops_mut()` copia as cores na primeira escrita. Chame `validate()` para conferir as edições antes de pintar. Cada preenchimento visível gera um `Primitive::GradientFill`. Seu índice `gradient` aponta para `DisplayList::gradients()` do mesmo instantâneo. Na malha, todos os comandos `Primitive::GradientTriangle` visíveis compartilham uma entrada.

Para uma lista existente de triângulos, `fill_triangles` recebe uma cor RGBA linear e `fill_triangles_gradient` recebe um retângulo delimitador e um gradiente para todo o iterador. Ambos ignoram faces degeneradas e revertem a chamada se surgir um vértice inválido mais adiante. Nenhum exige `paths`.

### Camadas isoladas

Use `with_opacity` para atenuar um desenho como um único objeto. No exemplo, o quadrado direito cobre totalmente o esquerdo na interseção. Depois o grupo é combinado com o fundo com 50% de opacidade.

```rust
use zest::{geometry::Rect, paint::{DisplayList, PaintError, Quad}};

let list = DisplayList::build(|p| {
    p.with_opacity(0.5, |p| {
        p.quad(Quad {
            bounds: Rect::from_xywh(0., 0., 40., 40.),
            color: [1., 0., 0., 1.],
        })?;
        p.quad(Quad {
            bounds: Rect::from_xywh(20., 0., 40., 40.),
            color: [0., 0., 1., 1.],
        })
    })
})?;
assert_eq!(list.quads().len(), 2);
# Ok::<(), PaintError>(())
```

Para ajustar a cor, use `p.with_layer(Layer::opacity(0.5).saturation(0.), draw)`. Grupos aninhados são compostos de dentro para fora. Uma camada com efeitos começa transparente. O desfoque só usa desenhos anteriores do próprio grupo. Um recorte arredondado externo mascara a imagem pronta, então formas sobrepostas têm a cobertura de borda de uma única forma. O recorte interno aplica a máscara a cada filho. `with_screen_masks` aceita máscaras em coordenadas da janela mesmo que os filhos mudem suas transformações.

O renderizador calcula a luminância com os pesos RGB lineares 0,2126, 0,7152 e 0,0722. Ajusta a saturação em torno dessa luminância, multiplica o brilho e aplica o contraste em torno de 0,5 linear. Limita o resultado à faixa de cores antes de aplicar a opacidade ao RGB pré-multiplicado e ao alfa. A opacidade vai de 0 a 1. Cada filtro varia de 0 a 16, com valor neutro 1. Todos os parâmetros devem ser finitos.

`Layer::IDENTITY` insere os comandos diretamente, inclusive operações de fundo. Com opacidade zero, a closure é executada e validada sem registrar geometria. Uma falha reverte comandos, imagens, gradientes e máscaras do escopo. Os dois escopos restauram a transformação de entrada.

### Recorte

O recorte limita a parte visível sem mover paradas nem cantos. O arredondamento afeta o próprio gradiente. Para aplicar uma máscara a um grupo de primitivas, passe ao desenhador os limites originais antes de recortar ou rolar.

```rust
use zest::{
    geometry::Rect,
    paint::{DisplayList, LinearGradient, PaintError},
};

let bounds = Rect::from_xywh(8., 8., 96., 96.);
let list = DisplayList::build(|p| {
    p.with_rounded_clip(bounds, 48., |p| {
        let sky = [0.04, 0.12, 0.32, 1.0];
        let sun = [1.0, 0.72, 0.18, 1.0];
        p.gradient(LinearGradient::vertical(bounds, sky, sun))?;
        p.circle(bounds.origin, 42., sun)
    })
})?;
assert_eq!(list.rounded_clips()[0].range, 0..2);
# Ok::<(), PaintError>(())
```

A GPU usa a menor cobertura da cadeia, preservando a opacidade da borda em máscaras repetidas. `with_clips` combina um recorte retangular com uma fatia de valores `RoundedClip` de fora para dentro. Raio zero usa o caminho retangular. Raios negativos ou não finitos geram erro antes da execução da função.

As bordas dos triângulos usam cobertura de rasterização. Para suavizar a silhueta, defina `RendererOptions::sample_count` como 4 em um aplicativo com GPU. A janela ou captura fora da tela reutiliza um anexo de cor multiamostrado do tamanho físico atual. O padrão é 1. Galeria, diário e Workbench aceitam `--samples 1` ou `--samples 4`.
