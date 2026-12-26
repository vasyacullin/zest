# Pruebas de rendimiento de Zest para fotogramas en CPU, texto y renderizado en GPU

[Zest](README.md) · [Documentación](index.md) · [English](../performance.md) · [Русский](../ru/performance.md) · [简体中文](../zh-CN/performance.md) · **Español** · [日本語](../ja/performance.md) · [Português (Brasil)](../pt-BR/performance.md)

**En esta página** · [Comparación de cuatro bibliotecas de interfaz de usuario](#comparación-de-cuatro-bibliotecas-de-interfaz-de-usuario) · [Fotogramas con widgets](#fotogramas-con-widgets) · [Comprobaciones en GPU](#comprobaciones-en-gpu)

## Comparación de cuatro bibliotecas de interfaz de usuario

En el [espacio de trabajo de comparación](benchmarks.md) se mide el tiempo de CPU de las mismas escenas en Zest, GPUI, gpui-fast y dear-imgui-rs. Allí encontrarás los [resultados](README.md#pruebas-de-tiempo-de-cpu-por-fotograma) y una tabla que puedes reproducir. Los cuatro adaptadores usan una escala de 1 y omiten el texto. La prueba exclusiva de Zest que se describe a continuación usa una escala del 125 %, composición de glifos y entrada real. Los tiempos corresponden a cargas distintas.

## Fotogramas con widgets

[Cómo repetir la comparación sin compilaciones en segundo plano](#cómo-repetir-la-comparación-sin-compilaciones-en-segundo-plano) · [Ejemplo de resultados](#ejemplo-de-resultados) · [Scroll sin compilaciones en segundo plano](#scroll-sin-compilaciones-en-segundo-plano)

Ejecuta la [prueba de CPU](../../crates/zest-widgets/benches/frames.rs) desde la raíz del espacio de trabajo. Ambos comandos usan el mismo ejecutable optimizado.

```sh
cargo bench -p zest-widgets --bench frames --locked
cargo bench -p zest-widgets --bench frames --locked -- --no-glyph-cache
```

Cada caso construye una ventana completa de 800 × 700 píxeles lógicos a una escala del 125 %. El cronómetro arranca antes de procesar la entrada y se detiene cuando `Context::frame` ha generado la disposición, la lista de dibujo y los píxeles del texto visible. La medición incluye la ejecución de la clausura de la aplicación, la actualización de la escena, el cálculo de la disposición, la composición de glifos, la rasterización y el dibujo. Se excluyen la preparación inicial, las aserciones, la destrucción de la captura, el trabajo de la GPU, la presentación y la espera de eventos.

- **Redraw** fuerza el redibujado del mismo formulario. El formulario no solicita ningún temporizador.
- **Animate** simula un resorte en una barra de progreso en pasos de 16 ms.
- **Edit** inserta y elimina una letra cirílica en un campo que mezcla varios alfabetos.
- **Scroll** avanza una fila de 30 píxeles en una lista de 100 000 filas.
- **Jump** avanza 709 filas y vuelve al principio al rebasar el final de la lista. El área visible de 420 píxeles muestra 14 filas y se preparan dos más en cada extremo.

Cada ejecución calienta durante 24 fotogramas y mide los 200 siguientes. En CI, `--smoke` usa 2 fotogramas de calentamiento y 14 de medición. Comprueba el comportamiento de la caché, el foco, la entrada de texto, los desplazamientos, el tamaño de la escena y la reutilización de la disposición. No hay un umbral de tiempo para pasar la prueba.

### Cómo repetir la comparación sin compilaciones en segundo plano

En Windows, compila primero la prueba y copia la ruta de `frames-*.exe` que aparece en la salida. Al terminar la compilación, ejecuta el [script de medición](../../crates/zest-widgets/benches/quiet.ps1) con ese archivo.

```powershell
cargo bench --locked -p zest-widgets --bench frames --no-run
.\crates\zest-widgets\benches\quiet.ps1 -Executable "<path to frames.exe>" -MaxWaitSeconds 1200
```

El script espera a que terminen Cargo, el compilador y el enlazador. Tras un intervalo sin actividad vuelve a comprobarlo. Durante cada ensayo toma muestras cada 100 ms y descarta los ensayos que coincidan con una compilación detectada. Ejecuta la prueba con la caché desactivada, activada, activada, desactivada, desactivada y activada. Para cada percentil informa de la mediana de tres valores en milisegundos. Si se agota el tiempo, se invalida la serie incompleta. El script no pausa ni interrumpe otros procesos.

### Ejemplo de resultados

En Windows x86-64 con un Intel Core i7-6950X, el plan de energía Alto rendimiento y Rust 1.100.1, se hicieron tres ejecuciones por configuración. La tabla muestra los percentiles en milisegundos según el método del rango más cercano. Cada celda es la mediana de los tres percentiles correspondientes. El orden de la caché fue desactivada, activada, activada, desactivada, desactivada y activada.

| Carga | Caché | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| Redraw | Desactivada | 0.054 | 0.078 | 0.328 |
| Redraw | Activada | 0.052 | 0.063 | 0.151 |
| Animate | Desactivada | 0.056 | 0.084 | 0.277 |
| Animate | Activada | 0.058 | 0.067 | 0.258 |
| Edit | Desactivada | 0.334 | 0.458 | 0.933 |
| Edit | Activada | 0.184 | 0.345 | 0.642 |
| Scroll | Desactivada | 0.599 | 0.733 | 1.244 |
| Scroll | Activada | 0.522 | 1.169 | 2.676 |
| Jump | Desactivada | 2.639 | 3.197 | 3.821 |
| Jump | Activada | 1.286 | 2.035 | 3.988 |

El equipo también compilaba en segundo plano. La caché redujo el tiempo habitual de edición y de salto en esta lista. En esta muestra aumentaron p95 y p99 de Scroll. Consulta la [segunda medición](#scroll-sin-compilaciones-en-segundo-plano) más abajo.

Para cada ajuste, los contadores de trabajo coincidieron en todas las ejecuciones. Redraw y Animate reutilizaron la disposición y todos los píxeles del texto. Edit y Scroll compusieron y rasterizaron una etiqueta por fotograma. Jump compuso 18 y rasterizó 14. De 30 800 solicitudes de glifos durante Jump, 30 792 se resolvieron con la caché de máscaras. Las máscaras ocuparon 12 KiB redondeando hacia arriba y el máximo de píxeles de texto en un fotograma fue de 215 KiB. Estas etiquetas cortas comparten muchos glifos. Las fuentes grandes y la mezcla de sistemas de escritura pueden cambiar la tasa de aciertos. Consulta la [gestión de memoria](widgets.md#presión-de-memoria).

### Scroll sin compilaciones en segundo plano

El 13 de diciembre de 2026 se hicieron dos series en el mismo equipo con Windows e i7-6950X, Rust 1.100.1 y el plan Alto rendimiento. Ambas usaron el mismo ejecutable `frames` optimizado. El [script](../../crates/zest-widgets/benches/quiet.ps1) descartó un ensayo de la primera serie al iniciarse otra compilación. En los 12 ensayos válidos no se detectaron compilaciones. Cada fila resume tres ejecuciones de 200 fotogramas medidos tras 24 de calentamiento. Los tiempos se expresan en milisegundos. Las tres últimas columnas indican las medianas de los percentiles de cada ejecución.

| Serie | Caché | Valores individuales de p95 | p50 | p95 | p99 |
| --- | --- | --- | ---: | ---: | ---: |
| 1 | Desactivada | 0.417, 0.396, 0.395 | 0.379 | 0.396 | 0.424 |
| 1 | Activada | 0.347, 0.333, 0.329 | 0.311 | 0.333 | 0.350 |
| 2 | Desactivada | 0.397, 0.402, 0.395 | 0.379 | 0.397 | 0.421 |
| 2 | Activada | 0.330, 0.334, 0.342 | 0.311 | 0.334 | 0.360 |

La caché redujo el p95 de desplazamiento alrededor de un 16 % en ambas series. Cada fotograma aún requería componer y rasterizar una etiqueta nueva. Con la caché activada, 2192 de 2200 solicitudes de glifos por ejecución se resolvieron con la caché de máscaras. La ralentización anterior no se repitió, así que el código de desplazamiento se mantuvo intacto. Los resultados corresponden a esta lista y configuración de fuente. No permiten determinar la causa del pico anterior.

## Comprobaciones en GPU

Ejecuta explícitamente las pruebas de hardware. Cubren el recorte anidado con rotación, los controles desplazados, el desenfoque, las vistas previas del atlas, los degradados con varias paradas, las capas aisladas, las imágenes WESL personalizadas y la lectura de marcas de tiempo. En [análisis de rendimiento](devtools.md#interpretar-las-gráficas) se explica qué mide cada tiempo y las limitaciones del porcentaje de GPU.

```sh
cargo test --locked -p zest-gpu --all-features --test effects --test gradients --test layers --test material --test profile -- --ignored --nocapture
```

Ejecuta los ejemplos interactivos en modo de prueba rápida.

```sh
cargo run -p zest-gallery --locked -- --smoke
cargo run -p zest-workbench --locked -- --smoke
cargo run -p zest-adaptive --locked -- --smoke
cargo run -p zest-quad --locked -- --smoke
```

En Windows, pasa `--backend dx12` o `--backend vulkan` después de `--`. La [prueba del atlas](../../demos/gallery/src/gpu_checks.rs) de la galería renderiza 20 etiquetas recortadas con una escala del 125 %, con y sin empaquetado. Los mismos píxeles requieren una llamada de dibujo de la interfaz con empaquetado y 20 sin él. También comprueba la expulsión de entradas, la liberación de memoria y la reproducción de un paquete de renderizado anterior. El editor de materiales mide la reutilización del área de visualización. La demo de cuadriláteros de bajo nivel comprueba los bordes, los degradados, los recortes redondeados anidados, las sombras, la reutilización del búfer circular de carga y el cambio de tamaño de la superficie.

El diario compara capturas antes y después de redimensionar y liberar memoria. En una RTX 5060 con DX12, repetir la misma pasada con MSAA 4× podía cambiar algunos colores de los bordes en un nivel de la escala de 8 bits. Con DX12 y cuatro muestras, la prueba admite esa diferencia como máximo en el 0,01 % de los píxeles. El alfa debe coincidir. Las demás configuraciones y las comparaciones del atlas de la galería exigen coincidencia exacta. Las lecturas sincronizan deliberadamente la GPU. Para fotogramas normales usa `render` o `bundle` y mide la presentación por separado.
