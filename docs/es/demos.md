# Demos de Zest y atajos de teclado

[Zest](README.md) · [Documentación](index.md) · [English](../demos.md) · [Русский](../ru/demos.md) · [简体中文](../zh-CN/demos.md) · **Español** · [日本語](../ja/demos.md) · [Português (Brasil)](../pt-BR/demos.md)

**En esta página** · [Ajustes de macOS](#ajustes-de-macos) · [Studio](#studio) · [Acoplar pestañas entre dos ventanas](#acoplar-pestañas-entre-dos-ventanas) · [Galería de componentes](#galería-de-componentes) · [Mezclador de capas](#mezclador-de-capas) · [Material Lab](#material-lab) · [Diario de campo adaptable](#diario-de-campo-adaptable)

## Ajustes de macOS

```sh
cargo run -p zest-gallery --example settings --locked
```

<p align="center">
  <a href="../settings-light.png"><img src="../settings-light.png" width="49%" alt="Ajustes claros de Zest con barra lateral, vistas previas e interruptores"></a>
  <a href="../settings-dark.png"><img src="../settings-dark.png" width="49%" alt="Los mismos controles de Zest en modo oscuro"></a>
</p>

El [ejemplo de ajustes](../../demos/gallery/examples/settings.rs) abre una ventana de preferencias en ruso. Pulsa **⌘F**, escribe `шрифт` y pulsa Intro para abrir los ajustes de texto. Usa las flechas arriba y abajo en la barra lateral o **⌘1** a **⌘5** para cambiar de sección. En Windows y Linux usa Ctrl. **Предпросмотр** abre una vista previa. Los cambios duran hasta cerrar la ventana y solo se aplican a ella.

En macOS, **Авто** sigue la apariencia del sistema. En otros escritorios el ejemplo arranca con el [tema portátil de macOS](themes.md#controles-de-macos). Usa `-- --dark` o `-- --light` para elegir el modo inicial. Con `-- --page 3 --preview` se abren los ajustes de texto junto a la vista previa. Para una captura Retina añade `-- --scale 2 --capture settings.png`.

## Studio

```sh
cargo run -p zest-gallery --example studio --features studio --locked
```

<p align="center">
  <a href="../studio-source.png"><img src="../studio-source.png" width="49%" alt="Código Rust, propiedades editables y vista previa de un panel de cristal en Studio"></a>
  <a href="../studio-theme.png"><img src="../studio-theme.png" width="49%" alt="Editor de temas con vista previa de los controles en vivo"></a>
</p>

[Studio](../../demos/gallery/examples/studio.rs) sigue la apariencia del sistema. En macOS conserva la barra de título y los botones del sistema. El modo clásico usa una barra propia en todos los escritorios. Añade `-- --classic` para el tema de Zest, `-- --source` para el editor de código o `-- --theme` para el de temas. En **Editions**, edita una tirada para actualizar el gráfico de barras. Mueve columnas con la flecha junto a cada filtro. En **Source**, escribe `Col` y elige una sugerencia. Cambiar el color o la opacidad ajusta el degradado detrás del panel de cristal girado.

**Show tray icon** instala un menú nativo hasta ocultar el icono o salir. `--tray` lo solicita al iniciar. **Notify** pide al escritorio que muestre una notificación. **F12** abre el [inspector](devtools.md) en las demos con el anfitrión estándar. Usa `--inspect` para incluir su jerarquía en una captura fuera de pantalla.

Para generar ejecutables gráficos independientes de Windows, compila los dos ejemplos con este comando.

```sh
cargo build -p zest-gallery --release --locked --features studio,windows-gui --example studio --example dock_windows
```

Con el directorio de destino predeterminado de Cargo, encontrarás los ejecutables en `target/release/examples`. Omite `windows-gui` para conservar la salida de consola.

Para el navegador, consulta la [demo de WebGPU](webgpu.md).

## Acoplar pestañas entre dos ventanas

```sh
cargo run -p zest-gallery --example dock_windows --locked
```

Coloca las ventanas una junto a otra, elige **Save layout** y arrastra **Copy** a la segunda. Edita el texto y selecciona **Restore layout**. Ambas ventanas recuperan la distribución guardada y el documento conserva los cambios. El [ejemplo](../../demos/gallery/examples/dock_windows.rs) mantiene dos instantáneas JSON en memoria durante la sesión. Las dos ventanas deben seguir abiertas para restaurarlas. Mover la última pestaña fuera de una ventana la cierra.

## Galería de componentes

[Menús anidados](#menús-anidados) · [Editor de degradados](#editor-de-degradados)

Usa Rust 1.95 o posterior. Abre la galería interactiva desde la raíz del repositorio.

```sh
cargo run -p zest-gallery --locked
```

Arrastra el marcador de la onda, edita una nota multilingüe, recorre 100 000 filas con clave, ajusta una curva Bézier, toma una muestra de textura o abre un diálogo. En **Canvas**, reproduce la curva temporal editada en ambos sentidos o prueba el resorte. En **Dialogs**, abre **Actions** o haz clic derecho en el nombre del espacio de trabajo.

**Source** muestra el archivo Rust del ejemplo activo. **Inspect** muestra controles, límites, foco y trabajo del fotograma anterior. Prueba los temas claro, oscuro y de alto contraste en la barra lateral. Ctrl+K busca comandos, Ctrl+1 a Ctrl+9 y Ctrl+0 abren las diez primeras páginas, Ctrl+M abre **Menus** y Ctrl+Mayús+I inspecciona la página. En macOS usa Command.

Elige **Edit** en Appearance o pulsa Ctrl+Mayús+T para previsualizar los cambios. Copia el JSON para guardar el ajuste o arrastra un archivo JSON a la galería para seguir los cambios en vivo. Consulta los [archivos de temas](themes.md).

```sh
cargo run -p zest-gallery --locked -- --page text --theme dark
cargo run -p zest-gallery --locked -- --page canvas --width 420 --height 780
cargo run -p zest-gallery --locked -- --page map
cargo run -p zest-gallery --locked -- --page colors
cargo run -p zest-gallery --locked -- --commands
cargo run -p zest-gallery --locked -- --theme-file demos/gallery/themes/orchard.json
cargo run -p zest-gallery --locked -- --capture target/gallery.png --scale 1.5
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-gallery --locked -- --window-smoke
```

`--capture` y `--smoke` usan la GPU sin abrir ventanas. `--window-smoke` abre dos ventanas nativas y comprueba el cierre independiente, la reactivación desde un hilo de trabajo y el redibujado programado. Usa `--help` para ver los motores disponibles.

Activa `windows-gui` para abrir las tres demos sin consola desde el Explorador de Windows. Usa la compilación predeterminada para ver la salida de la terminal.

```sh
cargo build --release --locked -p zest-gallery -p zest-workbench -p zest-adaptive --features windows-gui
```

El [ejemplo del mapa](../../demos/gallery/src/map.rs) usa un solo `CanvasView` para consultar los bloques visibles de una cuadrícula de 1024 × 1024. Elige una estación en el mapa o con los botones inferiores. Arrastra para desplazarte y usa Ctrl+rueda o pellizca para ampliar. Consulta [coordenadas del documento y etiquetas del lienzo](widgets.md#navegación-por-un-documento).

En **Colors** elige una de las cinco muestras. Arrastra el marcador o escribe un valor hexadecimal para cambiar el color del paisaje. **Copy CSS** exporta la paleta completa. Consulta la [guía del selector de color](widgets.md#color-y-deslizadores-personalizados) y el [ejemplo de paleta](../../demos/gallery/src/colors.rs).

![Selector de color y paleta interactiva del atardecer](../colors.png)

### Menús anidados

```sh
cargo run -p zest-gallery --locked -- --page menus
cargo run -p zest-gallery --locked -- --page menus --open-menu Design/Petals/Count --width 1500 --samples 4 --capture target/menus.png
```

![Barra de menú horizontal y herramientas verticales con un submenú](../menus.png)

En **Menus** (Ctrl+M), elige **Design → Petals → Count → 8 petals**. Después selecciona **Palette → Cool → Tide** en las herramientas verticales o haz clic derecho en la roseta y elige **Details → Grid lines**. Los tres menús modifican el mismo dibujo. **File → Copy recipe** copia su paleta, número de pétalos y forma de las puntas.

Compara el [menú vertical oscuro](../menus-vertical.png) con el [diseño estrecho](../menus-touch.png). Cuando no quepan las columnas, toca la flecha junto al nombre del padre para retroceder un nivel. Para capturas fuera de pantalla, `--open-menu` acepta una ruta de elementos habilitados separados por barras. Consulta la [API de widgets](widgets.md#menús-anidados) y el [código del ejemplo](../../demos/gallery/src/menus.rs).

### Editor de degradados

```sh
cargo run -p zest-gallery --locked -- --page gradients
```

![Siete paradas editables, degradado cónico y selector de color activo](../gradients.png)

Abre **Gradients** con Ctrl+9. Arrastra una parada o selecciónala y toca su nueva posición. Mayús+clic inserta el color muestreado. **Add** divide el espacio más amplio. Alterna entre **Linear**, **Radial** y **Conic** para comparar los mismos colores. Desactiva **Layers** para ver solo el fondo.

**Copy Rust** copia el relleno con la transparencia y el ángulo o radio actuales. Completa el valor hexadecimal antes de copiar. Pega el código en un ámbito con `use zest::prelude::*;`. Consulta los [controles de teclado](widgets.md#edición-de-degradados) y el [código del ejemplo](../../demos/gallery/src/gradients.rs).

## Mezclador de capas

```sh
cargo run -p zest-gallery --locked -- --page layers --samples 4
```

![Atardecer de montaña, dos veleros y cuatro controles para las cumbres](../layers.png)

Pulsa **Ctrl+0** para abrir **Layers**. Selecciona **Boats** y reduce **Opacity**. Las velas, los mástiles y los cascos se atenúan juntos. Pon **Saturation** a cero y los barcos se volverán grises mientras el lago conserva sus colores. **Scene** ajusta toda la composición, incluidos los cambios de los otros tres grupos.

Haz clic en la barra, arrastra el control o utiliza las flechas. **Original** omite los ajustes sin perderlos y **Reset** recupera la mezcla inicial. **Copy Rust** copia los parámetros de la capa para usarlos con [`ui.layer_panel`](widgets.md#efectos-de-capa) o [`painter.with_layer`](paths.md#capas-aisladas). El [ejemplo](../../demos/gallery/src/layers.rs) dibuja todas las formas con Zest.

## Material Lab

En un Mac con Intel y macOS 15, lee las [notas de Metal](quickstart.md#metal-en-equipos-mac-con-intel) antes de iniciar la vista previa 3D.

```sh
cargo run -p zest-workbench --locked
```

![Material Lab con vista previa de WESL en vivo, tabla de materiales e inspector](../workbench.png)

Filtra 100 000 materiales con Ctrl+F, ordena columnas, arrastra la vista para girar la cámara y edita el acabado en el inspector. Ctrl+Z deshace el arrastre completo de un deslizador. Mueve pestañas entre paneles o hasta un borde para dividirlos. F6 restaura la distribución y Ctrl+K enumera los comandos. Haz clic derecho en la vista o dale el foco y pulsa Mayús+F10 para restablecer la cámara, fijar o soltar, mostrar el material o copiar sus constantes.

La vista previa renderiza un [material WESL](../../demos/workbench/src/shaders) en una textura del dispositivo `wgpu` de la ventana y la muestrea directamente en la interfaz. El [código de Workbench](../../demos/workbench/src) muestra cómo actualizar la textura solo al cambiar sus entradas.

La opción `--window-smoke` de Workbench también prueba la recuperación. Destruye su propio dispositivo wgpu tras presentar el fotograma y verifica que el nuevo renderizador dibuje la misma vista, reconstruya el atlas de texto y rechace los identificadores de imagen caducados.

```sh
cargo run -p zest-workbench --locked -- --capture target/workbench.png
cargo run -p zest-workbench --locked -- --menu --capture target/menu.png
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-workbench --locked -- --window-smoke
```

## Diario de campo adaptable

```sh
cargo run -p zest-adaptive --locked
cargo run -p zest-adaptive --locked -- --width 390 --height 844 --detail
cargo run -p zest-adaptive --locked -- --width 360 --height 720 --edit
```

![Diario de campo con lista desplazable y nota ilustrada](../adaptive.png)

Este ejemplo en ruso muestra dos paneles a partir de 780 píxeles lógicos de ancho. En pantallas más estrechas, toca una entrada para leerla y usa **Назад** (Atrás) o Esc para volver. Al cambiar el tamaño se conservan el desplazamiento y las ediciones pendientes. Ctrl+F enfoca la búsqueda, Ctrl+N crea un borrador y Ctrl+S lo guarda durante la sesión. **Копировать** copia la nota al portapapeles. El diario guarda los datos en memoria. Los [paisajes](../../demos/adaptive/src/art.rs) usan trazados, degradados y MSAA 4×. Las [pruebas](../../demos/adaptive/src/tests.rs) verifican el tacto y la navegación por teclado sin ventana.

La [demo de Android](android.md) usa la misma vista Rust y una superficie Vulkan nativa. El anfitrión gestiona los márgenes del sistema, el teclado virtual, el portapapeles y la recreación de la superficie al reanudar. Para empaquetar ARM64 y x86_64, instala Android SDK, NDK y `cargo-apk` y ejecuta `cargo apk build -p zest-android --lib`.

El [anfitrión experimental de iOS](ios.md) usa UIKit, Metal y el mismo punto de entrada `zest-adaptive`. En macOS, instala el destino del simulador y ejecuta `bash demos/adaptive/ios/build-simulator.sh`. El código de iOS se ha compilado de forma cruzada. Falta comprobar la ejecución en equipos Apple.
