# Comparación de tiempo de CPU por fotograma en Zest, GPUI, gpui-fast y dear-imgui-rs

[Zest](README.md) · [Documentación](index.md) · [English](../../benchmarks/README.md) · [Русский](../ru/benchmarks.md) · [简体中文](../zh-CN/benchmarks.md) · **Español** · [日本語](../ja/benchmarks.md) · [Português (Brasil)](../pt-BR/benchmarks.md)

**En esta página** · [Reproducir la tabla publicada](#reproducir-la-tabla-publicada) · [Ejecutar las pruebas](#ejecutar-las-pruebas) · [Qué hace cada prueba](#qué-hace-cada-prueba) · [Medición e interpretación](#medición-e-interpretación)

Los cuatro binarios de producción usan el mismo [generador de escenas](../../benchmarks/src/lib.rs). La comparativa tiene [su propio espacio de trabajo de Cargo](../../benchmarks/Cargo.toml) y archivo de bloqueo para que Zest se instale sin las dependencias de las pruebas. GPUI y gpui-fast compilan el [mismo adaptador](../../benchmarks/src/gpui.rs) con crates distintos.

## Reproducir la tabla publicada

Los [resultados de Windows](README.md#pruebas-de-tiempo-de-cpu-por-fotograma) se basan en las [muestras originales](../../benchmarks/windows-x64.csv) del repositorio. Solo necesitas Python para recalcular la tabla o cotejarla con el README.

```sh
python benchmarks/run.py --report benchmarks/windows-x64.csv
python -B benchmarks/test_report.py
```

## Ejecutar las pruebas

Desde la raíz del repositorio, usa una versión estable reciente de Rust, Python 3.11 o posterior y un compilador de C++. El enlace de Dear ImGui compila su biblioteca nativa desde el código fuente. En Windows usa MSVC. Las dependencias de las pruebas pueden exigir un Rust más reciente que Zest.

```sh
cargo build --manifest-path benchmarks/Cargo.toml --workspace --release --locked
cargo test --manifest-path benchmarks/Cargo.toml -p frame-bench --locked
python benchmarks/run.py --smoke
python -m pip install psutil
python benchmarks/run.py --cpu 10 --above-normal --output local.csv
python benchmarks/run.py --report local.csv
```

Si usas otro directorio de destino de Cargo, pasa `--bin-dir <target>/release` a los comandos de prueba rápida y medición.

La medición de Windows usó las opciones anteriores. `--cpu 10` fija el ejecutor y los cuatro programas al procesador lógico 10, contando desde cero, en un i7-6950X de 10 núcleos y 20 hilos. `--above-normal` aplica la prioridad Above Normal de Windows solo a los binarios de la prueba. Hubo otras compilaciones durante toda la medición. La afinidad limita los cambios de núcleo, aunque sigue habiendo competencia por núcleo físico, caché y memoria. Las diferencias pequeñas pueden variar entre ejecuciones.

Elige un procesador disponible u omite `--cpu` para la planificación normal. Omite `--above-normal` en otros sistemas. Para medir sin compilaciones simultáneas usa `python benchmarks/run.py --quiet --output idle.csv`. Este modo busca procesos de compilación, construcción y enlace cada 100 ms y descarta los ensayos que coincidan. Puede no detectar procesos breves. Usa `--timeout` para ajustar en segundos el límite de una hora. Solo `--cpu` y `--quiet` requieren psutil. Ninguna opción modifica otros procesos.

## Qué hace cada prueba

Cada escena mide 800 × 600 píxeles lógicos a escala 1. Todas las celdas son opacas. El puntero está inactivo. No hay etiquetas, iconos, transiciones ni sombras.

| Caso | Trabajo por fotograma |
| --- | --- |
| `canvas-1200` | Dibujar 40 × 30 cuadrados de 20 × 20 píxeles. Cambiar todos los colores. |
| `canvas-4800` | Dibujar 80 × 60 cuadrados de 10 × 10 píxeles. Cambiar todos los colores. |
| `buttons-240` | Distribuir 12 filas de 20 muestras interactivas de 40 × 50 píxeles. Cambiar todos los colores y conservar las claves. |
| `reflow-240` | Conservar las claves. Intercambiar anchos de columna de 32 y 48 píxeles y cambiar todos los colores. |
| `scroll-240` | Avanzar una fila en una ventana de 12 filas. Conservar claves y colores de 220 celdas, quitar 20 y añadir 20. El generador solo entrega el intervalo visible. |

Los dos casos de dibujo usan un solo lienzo o lista de dibujo. Para las celdas interactivas, [Zest](../../benchmarks/src/zest.rs) usa regiones con clave y semántica de botón, GPUI usa filas flexibles de divs con claves y manejadores de clic y [dear-imgui-rs](../../benchmarks/src/imgui.rs) usa su disposición por cursor, ID numéricos y botones invisibles con rectángulos rellenos. Se mide el registro de entrada en reposo. Quedan fuera los clics, la rueda y la virtualización de listas.

El banco de pruebas contrasta la cantidad, geometría y color de los rectángulos con el generador en dos fotogramas de calentamiento y otro posterior a la medición. Inspecciona la lista de Zest, los cuadriláteros de GPUI y los vértices y el número de índices de Dear ImGui. `--smoke` valida cada fotograma sin guardar tiempos.

## Medición e interpretación

Se mide el tiempo transcurrido durante la llamada completa al adaptador de CPU, incluidos el código de aplicación, la distribución, el dibujo y la limpieza al final del fotograma dentro de esa llamada. El inicio, la creación de ventanas, la validación y la impresión quedan fuera.

- Zest llama a `Context::frame` y descarta la instantánea devuelta.
- Ambas versiones de GPUI usan `test-support`, una ventana de prueba, `Window::refresh`, `Window::draw` y la limpieza de memoria de la arena. La validación consulta `painted_quads()` fuera de la medición.
- Dear ImGui llama a `Context::frame` y `render_legacy` con el atlas de fuentes inicializado de antemano. El resultado ya contiene vértices e índices.

Estos puntos de medición tienen costes internos diferentes. Zest genera una lista de dibujo con datos propios y mantiene un árbol semántico. GPUI conserva una escena. Dear ImGui genera datos de triángulos. Las ventanas de prueba usan un sistema de fuentes simulado, así que todos los motores omiten el texto. Se excluyen el trabajo de GPU, la presentación, la latencia de entrada y las políticas de redibujado en reposo. Consulta la [prueba de fotogramas de Zest](performance.md) para texto y desplazamiento.

Cada binario ejecuta los cinco casos en orden. Cada caso tiene 80 fotogramas de calentamiento y 500 medidos. En ocho rondas, cada binario ocupa dos veces cada posición y cada par ordenado de vecinos aparece con la misma frecuencia. El CSV conserva los tiempos en nanosegundos en su orden original y los p50, p95 y p99 de cada ensayo por el método del rango más próximo. El informe comprueba los rangos, el orden y los recuentos antes de mostrar en microsegundos la mediana de los ocho p50 y la de los ocho p95. Un tiempo menor indica menos tiempo de CPU para ese trabajo en esa máquina.
