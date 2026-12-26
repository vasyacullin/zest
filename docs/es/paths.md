# Gráficos vectoriales en Zest

[Zest](README.md) · [Documentación](index.md) · [English](../paths.md) · [Русский](../ru/paths.md) · [简体中文](../zh-CN/paths.md) · **Español** · [日本語](../ja/paths.md) · [Português (Brasil)](../pt-BR/paths.md)

**En esta página** · [Dibujo vectorial](#dibujo-vectorial) · [Degradados con varias paradas](#degradados-con-varias-paradas) · [Capas aisladas](#capas-aisladas) · [Recorte](#recorte)

## Dibujo vectorial

La compilación predeterminada incluye `Painter::triangle`, `Painter::gradient`, `Painter::fill_gradient` y la transformación tipada `CanvasTransform`. La característica `paths` añade mallas reutilizables de [Lyon](https://docs.rs/lyon_tessellation/1.0.23/lyon_tessellation/) para rellenar y trazar contornos. Funciona con o sin widgets y GPU. El [diario de campo](../../demos/adaptive/src/art.rs) guarda las ilustraciones en caché y adapta la misma geometría a varias áreas visibles.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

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

Los vértices, el ancho del trazo y la tolerancia de la curva usan unidades del documento. `PathMesh::fill` aplica la regla par-impar. Usa `fill_with_rule` para la regla de devanado no nulo. `stroke` redondea extremos y uniones. Clonar una malla cuesta poco. Puedes aplicar otra transformación o color al dibujar. Los triángulos visibles entran en la lista en orden de dibujo. El trazado se tesela una vez al construirlo. Si el zoom revela segmentos, reconstruye la malla con menor tolerancia. Usa geometría de confianza.

Usa `p.mesh(&mesh, view, color)` para un relleno uniforme. Con `mesh_gradient` la vista convierte el trazado a píxeles lógicos. El gradiente usa un solo rectángulo en ese espacio para situar el relleno de todo el trazado, incluidos contornos y huecos. Usa `with_clip` para recortar la geometría. Para triángulos individuales, `p.triangle_gradient(points, bounds, &ink)` también funciona sin `paths`. Comparte `bounds` entre triángulos contiguos para alinear sus colores.

`CanvasTransform::fit` escala los ejes de forma independiente. Combina `Affine::scale`, `rotation`, `translation` y `then` para crear otra vista. La inversa lleva las coordenadas lógicas del puntero al espacio del documento. Comprueba el recorte rectangular del área visible antes de seleccionar. El renderizador aplica el factor de DPI una sola vez.

### Degradados con varias paradas

`LinearGradient` dibuja un relleno horizontal o vertical de dos colores. Usa `Gradient` para más paradas, direcciones arbitrarias y repeticiones. Ambos reciben RGBA lineal sin premultiplicar e interpolan en luz lineal con alfa premultiplicado. El [preludio de widgets](widgets.md#edición-de-degradados) también admite valores sRGB de tipo `Color` en pares `(offset, color)`.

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

| Constructor | Cómo sitúa Zest las paradas |
| --- | --- |
| `Gradient::angled(radians, stops)` | Abarca el rectángulo en la dirección indicada. El cero apunta a la derecha y los ángulos positivos giran en sentido horario. |
| `Gradient::linear(start, end, stops)` | Proyecta sobre el segmento entre dos puntos distintos. La relación de aspecto física determina la dirección. |
| `Gradient::radial(center, radii, stops)` | Parte del centro y alcanza 1 en la elipse definida por los radios positivos. |
| `Gradient::conic(center, radians, stops)` | Da una vuelta en sentido horario desde el ángulo dado. Iguala el primer y el último color para evitar una unión visible. |

Los puntos y radios son fracciones del ancho y alto originales. El centro `[0.5, 0.5]` se mantiene centrado al redimensionar. Proporciona al menos dos paradas en orden no decreciente entre 0 y 1. Dos paradas contiguas en la misma posición crean un borde nítido y en ese punto prevalece la última. Los colores extremos cubren los huecos de los bordes. Fuera del intervalo unitario, `Pad` mantiene los colores extremos, `Repeat` reinicia el patrón y `Reflect` invierte la dirección. `sample(t)` devuelve RGBA lineal sin premultiplicar para una posición del degradado.

Los clones del degradado comparten colores. Si un clon o fotograma anterior aún los conserva, `stops_mut()` los copia en la primera escritura. Llama a `validate()` para comprobar los cambios antes de dibujar. Cada relleno visible genera un `Primitive::GradientFill`. Su índice `gradient` se resuelve en `DisplayList::gradients()` de la misma instantánea. En una malla, todos los comandos `Primitive::GradientTriangle` visibles comparten una entrada.

Para una lista de triángulos existente, `fill_triangles` recibe un color RGBA lineal y `fill_triangles_gradient` un rectángulo delimitador y un degradado para todo el iterador. Ambos omiten caras degeneradas y revierten la llamada si aparece después un vértice inválido. Ninguno requiere `paths`.

### Capas aisladas

Usa `with_opacity` para atenuar un dibujo como un solo objeto. En el ejemplo, el cuadrado derecho cubre por completo al izquierdo en la intersección. Después el grupo se mezcla con el fondo al 50 % de opacidad.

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

Usa `p.with_layer(Layer::opacity(0.5).saturation(0.), draw)` para ajustar el color. Los grupos anidados se resuelven de dentro hacia fuera. Una capa con efectos empieza transparente. El desenfoque solo toma muestras de dibujos anteriores de ese grupo. Un recorte redondeado exterior enmascara la imagen ya compuesta y las formas superpuestas conservan la cobertura de borde de una sola figura. Un recorte interior afecta a cada hijo. `with_screen_masks` recibe máscaras en coordenadas de ventana aunque los hijos cambien de transformación.

El renderizador calcula la luminancia con los pesos RGB lineales 0,2126, 0,7152 y 0,0722. Ajusta la saturación respecto a la luminancia, multiplica el brillo y aplica el contraste alrededor de 0,5 lineal. Limita el resultado al intervalo de color y después escala el RGB premultiplicado y el canal alfa por la opacidad. La opacidad va de 0 a 1 y cada filtro de 0 a 16, con 1 como valor neutro. Todos los parámetros deben ser finitos.

`Layer::IDENTITY` inserta los comandos directamente, incluidas las operaciones sobre el fondo. Con opacidad cero se ejecuta y valida la clausura sin registrar geometría. Un fallo revierte los comandos, imágenes, degradados y máscaras del ámbito. Ambos ámbitos restauran la transformación de entrada.

### Recorte

El recorte limita la parte visible sin mover paradas ni esquinas. El redondeo afecta al propio degradado. Para enmascarar varias primitivas juntas, pasa al dibujante los límites originales antes de recortar o desplazar.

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

La GPU toma la cobertura mínima de la cadena, por lo que repetir máscaras conserva la opacidad del borde. `with_clips` combina un recorte rectangular con una sección de valores `RoundedClip` de fuera hacia dentro. Con radio cero se usa el recorte rectangular. Los radios negativos o no finitos generan un error antes de ejecutar la función.

Los bordes de los triángulos usan la cobertura de rasterización. Para suavizar la silueta, fija `RendererOptions::sample_count` en 4 en una aplicación con GPU. La ventana o captura fuera de pantalla reutiliza un búfer de color con multimuestreo del tamaño físico actual. El valor predeterminado es 1. La galería, el diario y Workbench aceptan `--samples 1` o `--samples 4`.
