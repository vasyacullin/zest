# Cuándo elegir Zest para una interfaz en Rust

[Zest](README.md) · [Documentación](index.md) · [English](../choosing-zest.md) · [Русский](../ru/choosing-zest.md) · [简体中文](../zh-CN/choosing-zest.md) · **Español** · [日本語](../ja/choosing-zest.md) · [Português (Brasil)](../pt-BR/choosing-zest.md)

**En esta página** · [¿En qué proyectos encaja Zest?](#en-qué-proyectos-encaja-zest) · [¿Zest usa modo inmediato o retenido?](#zest-usa-modo-inmediato-o-retenido) · [¿Qué características de Cargo necesito?](#qué-características-de-cargo-necesito) · [¿En qué se diferencia escribir una interfaz en Zest, egui, Iced y Slint?](#en-qué-se-diferencia-escribir-una-interfaz-en-zest-egui-iced-y-slint) · [¿Cómo se compara Zest con GPUI, gpui-fast y dear-imgui-rs?](#cómo-se-compara-zest-con-gpui-gpui-fast-y-dear-imgui-rs) · [¿Qué debo comprobar antes de publicar?](#qué-debo-comprobar-antes-de-publicar)

Zest es una biblioteca gráfica de Rust para aplicaciones que necesitan controles de modo inmediato, una distribución persistente y la opción de renderizar con wgpu. Para evaluarla, implementa una interacción de tu aplicación y pruébala primero sin ventana y luego en la GPU de destino.

## ¿En qué proyectos encaja Zest?

| Proyecto | Qué ofrece Zest | Qué probar |
| --- | --- | --- |
| Editor de escritorio | Paleta de comandos, deshacer, tablas virtuales, paneles acoplables e inspector de propiedades | [Mover una pestaña entre ventanas](demos.md#acoplar-pestañas-entre-dos-ventanas) |
| Herramienta para juegos o visualizador | Fotograma de interfaz con datos propios y paquete de comandos para una pasada wgpu existente | [Dibujar una textura dinámica](widgets.md#integración-en-una-aplicación-wgpu) |
| Aplicación de entrada de datos | Campos con nombre, entrada de teclado y pruebas sin ventana | [Enviar un formulario en una prueba](quickstart.md#probar-el-formulario-sin-ventana) |
| Herramienta de diseño | Degradados editables, trazados vectoriales, capas aisladas y temas JSON con recarga en vivo | [Editar un degradado y copiar el código Rust](demos.md#editor-de-degradados) |

## ¿Zest usa modo inmediato o retenido?

Los dos. La aplicación declara los controles en una clausura en cada fotograma. Un `Context` persistente registra la identidad, el foco, el desplazamiento y el diseño. Los datos pertenecen al modelo. Usa una clave estable para cada fila que pueda moverse. La [guía de widgets](widgets.md#identidad-y-entrada) explica cómo se conservan las claves al reordenar.

## ¿Qué características de Cargo necesito?

Elige `desktop` para una ventana nativa, `widgets` para preparar fotogramas solo en la CPU o `widgets,gpu` para compartir tu renderizador. La compilación predeterminada ofrece una escena de bajo nivel y comandos de dibujo. El paquete de crates.io es [`zest-ui`](https://crates.io/crates/zest-ui). El espacio de trabajo local usa [crates separados](reference.md#structure). Revisa la [tabla de características](reference.md#elegir-las-características) antes de copiar las importaciones.

## ¿En qué se diferencia escribir una interfaz en Zest, egui, Iced y Slint?

| Biblioteca | ¿Dónde se actualiza el contador al pulsar el botón? |
| --- | --- |
| [Zest](README.md#crear-una-aplicación) | La clausura de la vista en Rust comprueba `.clicked()` e incrementa un valor capturado. Un mismo `Context` conserva el estado de los widgets y la disposición entre fotogramas. |
| [egui](https://docs.rs/egui/latest/egui/) | La interfaz de modo inmediato en Rust puede leer la respuesta del botón y actualizar los datos de la aplicación en la misma función. |
| [Iced](https://book.iced.rs/architecture.html) | La vista vincula el botón con un mensaje. Una función de actualización procesa el mensaje y modifica el modelo. |
| [Slint](https://docs.rs/slint/latest/slint/) | Un componente declarado con el lenguaje de marcado `.slint` puede exponer propiedades y funciones de retorno a Rust. El marcado se escribe en línea o en un archivo aparte. |

Para evaluar un editor, prueba algo más complejo que un contador. Mueve una fila mientras un campo tiene el foco, deshaz la edición y repite la interacción en CI. En Zest, empieza con las [claves estables](widgets.md#identidad-y-entrada), el [historial](extras.md#deshacer-y-rehacer) y una [prueba sin ventana](widgets.md#controlar-una-aplicación-sin-ventana). Las mediciones de CPU que siguen cubren otro grupo de bibliotecas.

## ¿Cómo se compara Zest con GPUI, gpui-fast y dear-imgui-rs?

En la [medición en Windows](README.md#pruebas-de-tiempo-de-cpu-por-fotograma), preparar 4800 rectángulos de colores llevó **516,4 µs** en el p50 de Zest, **3752,5 µs** en GPUI, **2034,2 µs** en gpui-fast y **429,1 µs** en dear-imgui-rs. Al desplazar 240 botones, las otras tres bibliotecas registraron un p50 menor que Zest.

La CPU estaba al 100 %. Los adaptadores producen salidas distintas y la prueba excluye el texto, la ejecución en GPU y la presentación. Los resultados corresponden a esas escenas en un equipo. Para evaluar tu aplicación, [recalcula la tabla o ejecuta la comparativa](benchmarks.md), luego [mide el texto y la entrada real](performance.md#fotogramas-con-widgets) y analiza la presentación por separado.

## ¿Qué debo comprobar antes de publicar?

- **Apariencia nativa.** Zest dibuja sus controles. El [estilo del sistema](themes.md#apariencia-de-la-plataforma) usa colores, fuentes y medidas de la plataforma cuando están disponibles. Prueba el [puente de accesibilidad](accessibility.md) con un lector de pantalla.
- **Navegador.** La [demo de WebAssembly](webgpu.md) requiere WebGPU. Dibuja en un lienzo y usa un campo HTML para editar texto.
- **Móviles.** [Android](android.md) cuenta con un editor nativo y un puente para TalkBack. La compatibilidad con [iOS](ios.md) es experimental. Verifica la entrada, la selección y VoiceOver en un dispositivo.
- **Idiomas y fuentes.** Las [fuentes incluidas](fonts.md) cubren los ejemplos en alfabetos latino, cirílico y árabe. Proporciona fuentes adecuadas para chino, japonés, coreano o emojis.
- **Cambios en la API.** Consulta las [notas de migración](reference.md#migrar-desde-la-versión-02) antes de actualizar un renderizador propio.
