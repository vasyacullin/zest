# Zest 🍋 Biblioteca de interfaces gráficas en Rust para escritorio, móviles y WebGPU

[English](../../README.md) · [Русский](../ru/README.md) · [简体中文](../zh-CN/README.md) · **Español** · [日本語](../ja/README.md) · [Português (Brasil)](../pt-BR/README.md)

**Zest** (`zest-ui` en crates.io) combina widgets de modo inmediato en Rust, un diseño que se conserva entre fotogramas y un [motor de renderizado con wgpu](../../crates/zest-gpu). Describe la vista con una clausura y gestiona los datos en Rust. Zest recuerda el foco, el desplazamiento y la distribución de los elementos.

[Inicio rápido](quickstart.md) · [Documentación](index.md) · [crates.io](https://crates.io/crates/zest-ui) · [API en docs.rs](https://docs.rs/zest-ui/latest/zest/) · [Cuándo elegir Zest](choosing-zest.md)

<p align="center">
  <a href="../gallery.png"><img src="../gallery.png" width="49%" alt="Galería de Zest con una onda interactiva y controles"></a>
  <a href="../workbench.png"><img src="../workbench.png" width="49%" alt="Material Lab con vista previa 3D en tiempo real, tabla e inspector"></a>
  <br>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="Editor de temas de Studio con vista previa de los controles"></a>
  <a href="../adaptive.png"><img src="../adaptive.png" width="49%" alt="Diario de campo con lista de notas y una entrada ilustrada"></a>
</p>

## ¿Qué puedo crear con Zest?

- **Un editor con paneles acoplables.** Combina [tablas editables, historial de cambios y paneles acoplables](extras.md) con una [vista 3D en tiempo real](demos.md#material-lab). Pulsa F12 para inspeccionar un widget o [grabar y reproducir la entrada](devtools.md#grabar-una-secuencia).
- **Una interfaz superpuesta en wgpu.** Reutiliza tu dispositivo y tu cola para [dibujar la interfaz en tu pasada de renderizado](widgets.md#integración-en-una-aplicación-wgpu). Crea materiales con [shaders WESL](devtools.md#materiales-wesl).
- **Un formulario que puedas probar en CI.** Usa la misma vista para [escribir, hacer clic y comprobar el resultado sin ventana ni GPU](quickstart.md#probar-el-formulario-sin-ventana).

## Ejecutar una demo

Instala **Rust 1.95 o posterior**. Clona Zest y ejecuta la galería desde la raíz del repositorio.

```sh
git clone https://github.com/vasyacullin/zest.git
cd zest
cargo run -p zest-gallery --locked
```

Abre **Gradients**, mueve una parada de color y pulsa **Copy Rust**. Pega el relleno en [un panel con degradado](quickstart.md#degradados). Abre **Source** para ver el código. Si falla el compilador de Metal en un Mac con Intel, consulta las [notas de macOS](quickstart.md#metal-en-equipos-mac-con-intel).

| Comando | Qué probar |
| --- | --- |
| `cargo run -p zest-gallery --locked -- --page menus` | Recorre [menús anidados](demos.md#menús-anidados) con el teclado o la pantalla táctil. |
| `cargo run -p zest-gallery --locked -- --page gradients` | [Edita y exporta](demos.md#editor-de-degradados) un degradado lineal, radial o cónico. |
| `cargo run -p zest-gallery --locked -- --page layers` | [Atenúa a la vez las figuras superpuestas](demos.md#mezclador-de-capas) de un paisaje vectorial. |
| `cargo run -p zest-gallery --example studio --features studio --locked` | Prueba el autocompletado y la vista previa de temas en [Studio](demos.md#studio). |
| `cargo run -p zest-gallery --example dock_windows --locked` | [Arrastra pestañas entre ventanas](demos.md#acoplar-pestañas-entre-dos-ventanas) y restaura la distribución. |
| `cargo run -p zest-workbench --locked` | Busca entre 100 000 materiales y edita la vista previa 3D en tiempo real. |
| `cargo run -p zest-adaptive --locked` | Cambia el tamaño del diario para alternar entre escritorio y [móvil](../android.png). |

## Crear una aplicación

Fuera del repositorio, ejecuta `cargo new hello-zest` y después `cd hello-zest`. Añade la dependencia en la sección `[dependencies]` de `Cargo.toml`. El paquete se llama `zest-ui` y se importa como `zest`.

```toml
zest = { package = "zest-ui", version = "0.3.0", features = ["desktop"] }
```

Sustituye el contenido de `src/main.rs` por este contador y ejecuta `cargo run`.

```rust
use zest::prelude::*;

fn main() -> zest::desktop::Result {
    let mut count = 0;
    let window = WindowOptions::new("Counter").with_native_theme(true);
    run_with(window, Context::new(), move |ui| {
        if ui.button("Add one").clicked() {
            count += 1;
        }
        ui.label(format!("Count {count}"));
    })
}
```

Pulsa **Add one** y verás **Count 1**. Omite `.with_native_theme(true)` para conservar tu [tema](themes.md#apariencia-de-la-plataforma). Zest dibuja los controles con los colores, fuentes y tamaños del sistema cuando están disponibles.

La característica `desktop` incluye `widgets` y vuelve a exportar [`#[derive(Inspect)]`](extras.md#inspeccionar-datos-y-editar-código) mediante el preludio. Consulta la [compilación local](reference.md#crear-una-aplicación), las [características de Cargo](reference.md#elegir-las-características) y las guías para actualizar desde [0.2](reference.md#migrar-desde-la-versión-02) o [0.1](reference.md#migrar-desde-la-versión-01).

## Ejemplos por plataforma

| Plataforma | Qué probar |
| --- | --- |
| [Windows, macOS y Linux](demos.md#studio) | Ejecuta Studio con `-- --theme` para abrir el editor de temas o con `-- --classic` para usar el tema predeterminado de Zest. |
| [Android](android.md#editor-nativo-y-talkback) | Compila el diario con selección de texto nativa y TalkBack. Añade `-NativeTheme` para usar los colores y la escala de letra del sistema. |
| [WebAssembly y WebGPU](webgpu.md) | Mezcla colores en [Ink study](../webgpu.png), exporta CSS y usa `?theme=system` para seguir los colores del navegador. |
| [iOS (experimental)](ios.md) | Compila para el simulador en macOS. Falta probar la selección de texto y VoiceOver en un dispositivo físico. |

## Pruebas de tiempo de CPU por fotograma

En las dos escenas de lienzo, Zest empleó menos tiempo de CPU por fotograma en el percentil 50 que GPUI y gpui-fast. En las pruebas con botones el resultado depende de la tarea. dear-imgui-rs obtuvo el menor p50 en las cinco escenas. Consulta [cómo comparar estas bibliotecas](choosing-zest.md#cómo-se-compara-zest-con-gpui-gpui-fast-y-dear-imgui-rs).

Las dos primeras escenas dibujan una cuadrícula. Las otras tres distribuyen 240 muestras de color interactivas. Cada celda indica **p50 / p95 en microsegundos** para preparar un fotograma en la CPU. Un valor menor es más rápido.

| CPU por fotograma, µs (p50 / p95) | Zest | GPUI | gpui-fast | dear-imgui-rs |
| --- | ---: | ---: | ---: | ---: |
| Lienzo, 1200 rectángulos | 240.4 / 270.1 | 861.2 / 909.3 | 499.4 / 529.7 | 115.4 / 127.2 |
| Lienzo, 4800 rectángulos | 516.4 / 935.4 | 3752.5 / 3901.3 | 2034.2 / 2138.2 | 429.1 / 468.9 |
| 240 botones, nuevos colores | 1662.2 / 1934.4 | 1755.3 / 1906.3 | 1584.6 / 1704.6 | 147.0 / 160.9 |
| 240 botones, cambio de ancho | 2228.4 / 2553.8 | 2244.9 / 2400.7 | 2144.2 / 2276.2 | 146.2 / 159.8 |
| 240 botones, avance de una fila | 1883.0 / 2201.1 | 1814.1 / 1923.8 | 1692.3 / 1813.6 | 147.6 / 159.5 |

Probamos compilaciones de producción de Zest 0.3.0, GPUI 0.3.0, gpui-fast 0.1.24 y dear-imgui-rs 0.24.0 con Rust 1.100.1 (x64 MSVC) en un Intel Core i7-6950X con Windows 11 Pro (compilación 26220, alto rendimiento). Cada escena mide 800 × 600 píxeles al 100 %. Para cada percentil se indica la mediana de ocho ejecuciones con 80 fotogramas de calentamiento y 500 de medición.

**La carga del equipo influye.** Los cuatro programas se ejecutaron por turnos en el mismo procesador lógico (CPU 10, prioridad Above Normal) mientras había otras compilaciones en curso. La utilización media de CPU fue del 100 %. Interpreta con cautela las diferencias pequeñas.

Los adaptadores comprueban las mismas posiciones, dimensiones y colores de los rectángulos. Producen distintas salidas, desde listas de dibujo hasta datos de triángulos. La medición excluye el texto, el renderizado en la GPU y la presentación. No permite predecir los FPS.

[Metodología y comandos](benchmarks.md) · [Tiempos de 80 000 fotogramas](../../benchmarks/windows-x64.csv) · [Zest con texto y entrada](performance.md#fotogramas-con-widgets)

## Guías

- [Guías por tarea](index.md) · [Widgets](widgets.md) · [Demos y atajos](demos.md) · [Inspector y reproducción](devtools.md)
- [Temas](themes.md) · [Dibujo vectorial](paths.md) · [Herramientas de edición](extras.md) · [Accesibilidad](accessibility.md)
- [Ventanas integradas](../../crates/zest-immediate) · [Adaptador DOM](../../crates/zest-web) · [Lista de tareas](checklist.md)

## Compartir una demo

Guarda un PNG del editor de degradados sin abrir una ventana. Los [comandos de captura de la galería](demos.md#galería-de-componentes) también aceptan un archivo de tema. Comparte la imagen con el código Rust o el ajuste JSON y el comando para reproducirla. Al [informar de un error](https://github.com/vasyacullin/zest/issues/new), incluye el sistema operativo, la GPU, la versión de Zest y un ejemplo mínimo.

```sh
cargo run -p zest-gallery --locked -- --page gradients --scale 2 --capture target/gradients.png
```

[Apache-2.0](../../LICENSE) · [Licencias de las fuentes](fonts.md)
