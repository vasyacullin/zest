# Documentación de Zest UI para desarrolladores de Rust

[Zest](README.md) · [English](../index.md) · [Русский](../ru/index.md) · [简体中文](../zh-CN/index.md) · **Español** · [日本語](../ja/index.md) · [Português (Brasil)](../pt-BR/index.md)

Crea una aplicación de escritorio, añade controles a tu motor wgpu o prueba una vista sin ventana. Las guías cubren Zest 0.3.0 con Rust 1.95 o posterior. Instala [`zest-ui`](https://crates.io/crates/zest-ui) e impórtalo como `zest`.

## Primeros pasos

| Quiero… | Para empezar | Después |
| --- | --- | --- |
| Ver una aplicación en acción | [Gallery, Studio y Material Lab](demos.md) | [Ejecutar la demo web](webgpu.md) |
| Crear mi primera ventana | [Un contador](README.md#crear-una-aplicación) | [Un formulario y una prueba sin ventana](quickstart.md#crear-una-ventana) |
| Elegir una biblioteca gráfica de Rust | [Cuándo usar Zest](choosing-zest.md) | [Comparativa de CPU y datos originales](benchmarks.md) |
| Actualizar o reducir dependencias | [Instalación y migración](reference.md#crear-una-aplicación) | [Tabla de características de Cargo](reference.md#elegir-las-características) |

## Crear y depurar una interfaz

- [Widgets y diseño](widgets.md) explica las claves estables, el foco, el teclado, la entrada táctil, los menús, Flexbox, Grid y las listas virtuales.
- [Componentes de edición](extras.md) cubre comandos, deshacer, tablas de datos, autocompletado y acoplamiento entre ventanas.
- [Temas](themes.md) explica la apariencia del sistema, los archivos JSON, la recarga en vivo y la edición visual.
- [Dibujo vectorial](paths.md) cubre trazados Bézier, degradados, capas aisladas y recorte.
- [Inspector y reproducción](devtools.md) explica cómo elegir un widget, examinar el atlas de texturas y reproducir una secuencia de entrada.
- [Accesibilidad](accessibility.md) cubre AccessKit, TalkBack y VoiceOver. Antes de publicar, revisa la [cobertura y las licencias de las fuentes](fonts.md).
- [Rendimiento](performance.md) muestra cómo medir el coste de un fotograma, la caché de texto, el desplazamiento y la carga de la GPU.

## Integración con la aplicación anfitriona

- [Ventanas de escritorio](widgets.md#varias-ventanas) · [Menús, bandeja y notificaciones](widgets.md#decoración-de-ventanas-y-servicios-de-escritorio) · [Pruebas sin ventana](widgets.md#controlar-una-aplicación-sin-ventana)
- [Integración en wgpu](widgets.md#integración-en-una-aplicación-wgpu) · [Materiales WESL propios](devtools.md#materiales-wesl) · [API de menús integrados](reference.md#elegir-una-api-para-menús)
- [Android](android.md) · [iOS (experimental)](ios.md) · [WebAssembly y WebGPU](webgpu.md)

## Consultar la API o contribuir

- [Referencia técnica](reference.md) · [API de Rust en docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Código fuente](../../src/lib.rs)
- [Lista de tareas](checklist.md) · [Comprobaciones](reference.md#más-ejemplos-y-comprobaciones) · [Publicar los paquetes](publishing.md) · [Licencia](../../LICENSE)

Elige un idioma al principio de cualquier guía para abrir la misma página traducida. Los ejemplos conservan los identificadores de Rust y los rótulos de las demos para que puedas buscarlos en el código.
