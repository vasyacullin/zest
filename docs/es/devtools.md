# Inspeccionar una ventana de Zest y reproducir la entrada

[Zest](README.md) · [Documentación](index.md) · [English](../devtools.md) · [Русский](../ru/devtools.md) · [简体中文](../zh-CN/devtools.md) · **Español** · [日本語](../ja/devtools.md) · [Português (Brasil)](../pt-BR/devtools.md)

Pulsa **F12** en una aplicación con el anfitrión nativo. Un anfitrión propio puede reenviar `Event::Shortcut(Shortcut::function(12))` o establecer `ctx.inspector_mut().open = true`. Conserva el mismo contexto entre fotogramas.

- Activa **Pick widget** y pasa el puntero sobre un control para resaltar sus límites. El panel se aparta. Haz clic para ver el identificador ECS, el estilo, los límites y el foco, o pulsa Esc para cancelar. El selector consume el clic y se abre en el lado opuesto. El contorno sigue la transformación y el recorte actuales. También puedes seleccionar elementos del árbol de escena.
- Activa **Show repaint regions** para ver altas y bajas de widgets, cambios de distribución, desplazamiento, estilos y zonas invalidadas. El inspector guarda la lista de dibujo anterior y compara los comandos de cada widget, incluidas animaciones y barras de desplazamiento. Si se actualiza una textura en el mismo sitio, sus píxeles pueden cambiar sin modificar los comandos. Las regiones resaltadas describen cambios de interfaz. La presentación en GPU es independiente.
- Activa **Texture atlas** para ver las ranuras de texto en uso en cada página del atlas. El anfitrión reconstruye las vistas previas a partir de los mapas de bits del fotograma anterior sin leer de la GPU. En una integración puedes pasar `FrameRenderer::atlas_pages(frame)` a través de `ctx.inspector_mut().pages`.

## Grabar una secuencia

Elige **Record until F12**, realiza las acciones y vuelve a pulsar **F12**. **Replay** las envía a la ventana actual con las pausas originales. Puede repetir comandos y cambios. Restaura primero la vista inicial o usa un modelo de prueba. F12 cancela la reproducción. Un cambio de área visible o la pérdida del foco de la ventana también la detienen. **Discard** elimina la grabación.

`Context::start_recording` inicia la grabación en memoria. Cada fotograma terminado guarda el estado de entrada y los eventos anteriores en orden. Limita la grabación a la secuencia necesaria. Puede contener texto escrito y rutas de archivos arrastrados.

> **Cómo copiar los ejemplos de Rust.** Las líneas que empiezan por `# ` (almohadilla y espacio) sirven para las pruebas de rustdoc. Copia la lógica en tu función y conserva tu propia gestión de errores. Mantén intactos los atributos de Rust como `#[derive(...)]`.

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

Recrea el estado inicial, las fuentes y los recursos. La grabación no incluye el contenido de archivos ni los servicios externos. Al reproducir se ejecuta de nuevo la vista. Usa un modelo de prueba para las acciones con efectos secundarios. `replay_harness` controla un `zest::widgets::testing::Harness`. Las [pruebas de diagnóstico](../../crates/zest-widgets/tests/diagnostics.rs) cubren la grabación, la selección y las zonas de redibujado.

## Interpretar las gráficas

El inspector conserva hasta 120 muestras. El anfitrión de escritorio muestra el tiempo de creación del fotograma, el uso de CPU del proceso normalizado por el paralelismo disponible y la memoria residente en MiB. El porcentaje de GPU estima la fracción de tiempo real cubierta por las mediciones de Zest. Excluye otras aplicaciones y trabajo ajeno de la GPU. Algunos adaptadores no permiten consultar marcas temporales. Los contadores ausentes quedan sin datos. Un anfitrión propio puede rellenar `ctx.inspector_mut().performance`.

Para perfilar la GPU por separado, activa `FrameRenderer::profile_gpu(true)`. Devuelve si el dispositivo admite marcas temporales. Lee `renderer.renderer().gpu_timings()` tras consultar el dispositivo. Los resultados llegan de forma asíncrona. Comprueba el número de serie antes de contabilizar una muestra. `upload_ms` mide la copia del búfer de instancias cuando está disponible y `draw_ms` el intervalo de dibujo de la interfaz. Consulta las [pruebas de rendimiento](performance.md).

## Materiales WESL

Activa la característica `shaders` de la fachada. Define una función WESL llamada `material` que acepte coordenadas UV normalizadas y cuatro parámetros uniformes. Crea el material una sola vez en el renderizador que mostrará la imagen.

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

`material.render(&gpu, [0.25, 0., 0., 0.])?` devuelve un widget de imagen respaldado por una textura del dispositivo. Añádelo con `ui.add(image)`. Al renderizar de nuevo se actualiza la misma textura. Usa materiales distintos para imágenes independientes. Al retirar el componente, llama a `material.remove(&mut gpu)?`. Recrea el material si cambia el dispositivo. Consulta la [prueba de imágenes en GPU](../../crates/zest-gpu/tests/material.rs).
