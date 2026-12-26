# Lista de tareas de desarrollo de Zest UI

[Zest](README.md) · [Documentación](index.md) · [English](../checklist.md) · [Русский](../../todo.md) · [简体中文](../zh-CN/checklist.md) · **Español** · [日本語](../ja/checklist.md) · [Português (Brasil)](../pt-BR/checklist.md)

**En esta página** · [1. Herramientas de desarrollo](#1-herramientas-de-desarrollo) · [2. Componentes nuevos](#2-componentes-nuevos) · [3. Estilos similares a CSS](#3-estilos-similares-a-css) · [4. Renderizado y efectos](#4-renderizado-y-efectos) · [5. Funciones para editores](#5-funciones-para-editores) · [6. Plataformas](#6-plataformas)

## 1. Herramientas de desarrollo

- [x] Integrar el [inspector de Gallery](../../demos/gallery/src/demo.rs) en la biblioteca y abrirlo con [F12](devtools.md).
- [x] Seleccionar un widget con el ratón y resaltar sus límites en pantalla.
- [x] Mostrar el árbol ECS, el ID del widget, los estilos, las dimensiones y el estado del foco.
- [x] Añadir gráficas del tiempo por fotograma, la carga de CPU y GPU y el consumo de memoria.
- [x] Resaltar las áreas redibujadas y mostrar qué provocó el redibujado.
- [x] Añadir un visor del atlas de texturas.
- [x] [Grabar y reproducir](devtools.md#grabar-una-secuencia) las acciones del usuario para repetir las pruebas.

## 2. Componentes nuevos

- [x] Admitir **[menús multinivel](quickstart.md#menús-anidados)** con barra horizontal, lista vertical, submenús, menús contextuales, navegación por teclado y opción de volver en pantallas estrechas.
- [x] Ampliar **[`DataGrid`](extras.md#tablas-editables-y-fechas)** con edición de celdas, reordenación de columnas y filtros en la [tabla virtual](../../crates/zest-extras/src/table.rs).
- [x] Añadir resaltado de sintaxis, números de línea y autocompletado a **[`CodeEditor`](extras.md#inspeccionar-datos-y-editar-código)**.
- [x] Añadir a **`DatePicker`** un calendario para elegir una fecha o un intervalo.
- [x] Añadir notificaciones animadas con **`Toast`**.
- [x] Permitir aplicar formato y enlaces a fragmentos individuales en **`RichText`**.
- [x] Añadir gráficos y diagramas interactivos con **`Plot`**.
- [x] Conectar **`FileDialog`** con los selectores de archivos y carpetas del sistema.
- [x] Editar las paradas de color de **[`GradientEditor`](widgets.md#edición-de-degradados)** con ratón, pantalla táctil o teclado y [exportar código desde Gallery](demos.md#editor-de-degradados).

## 3. Estilos similares a CSS

- [x] Encadenar métodos para configurar el fondo, el radio de las esquinas, el espaciado interior, la sombra y las transiciones.
- [x] Admitir [CSS Grid](widgets.md#cuadrícula-y-estilos-de-controles) junto con Flexbox.
- [x] Permitir que los temas redefinan los estilos de componentes individuales.
- [x] Crear un editor visual de temas con [recarga en vivo](themes.md#recarga-en-vivo).

Ejemplo de estilo de botón

```rust
ui.add(
    Button::new("Save")
        .bg(Color::rgb(0x0067c0))
        .rounded(12.0)
        .padding(16.0)
        .shadow(Shadow::medium())
        .transition(150),
);
```

## 4. Renderizado y efectos

- [x] Añadir [carga de imágenes](widgets.md#paneles-imágenes-y-efectos) PNG, JPEG, WebP y SVG.
- [x] Implementar degradados, desenfoque del fondo y paneles de cristal.
- [x] Admitir [rellenos lineales, radiales y cónicos](paths.md#degradados-con-varias-paradas) con varios colores, cortes bruscos y repetición.
- [x] Añadir [opacidad de grupo y filtros de color](paths.md#capas-aisladas) al dibujo, los paneles y las ventanas integradas. Verificar las [capas en Gallery](demos.md#mezclador-de-capas) y la actualización de texturas en la pasada de renderizado de la aplicación.
- [x] Admitir la rotación y el escalado de widgets y tener en cuenta estas transformaciones al procesar la entrada.
- [x] Permitir que los componentes utilicen [shaders WESL](devtools.md#materiales-wesl) personalizados.
- [x] Medir el tiempo de GPU de cada etapa del fotograma.
- [x] Repetir las [mediciones de desplazamiento sin compilaciones en segundo plano](performance.md#scroll-sin-compilaciones-en-segundo-plano). Con la caché, p95 bajó de 0,396 a 0,333 ms y de 0,397 a 0,334 ms en las dos series. La [ralentización inicial](performance.md#ejemplo-de-resultados) no se repitió.

## 5. Funciones para editores

- [x] Guardar y restaurar la disposición, el tamaño y las pestañas activas de los [paneles acoplados](extras.md#paneles-divididos-y-acoplamiento).
- [x] Permitir [arrastrar pestañas entre ventanas](demos.md#acoplar-pestañas-entre-dos-ventanas).
- [x] Añadir una API común de arrastrar y soltar para transferir datos entre widgets.
- [x] Implementar `#[derive(Inspect)]` para generar automáticamente inspectores de propiedades de estructuras de Rust.

Ejemplo de inspector de propiedades

```rust
#[derive(Inspect)]
struct Material {
    color: Color,
    roughness: f32,
    metallic: f32,
    enabled: bool,
}

ui.inspect(&mut material);
```

## 6. Plataformas

- [x] **[Tema nativo](quickstart.md#apariencia-del-sistema)** — permitir activar los colores, fuentes y estilos de controles del sistema actual con `WindowOptions::with_native_theme(true)`. Mantener el tema de la aplicación por defecto.
- [x] **[Web](webgpu.md)** — crear una aplicación Zest completa para el navegador con WebAssembly y WebGPU.
- [x] **[Android](android.md)** — mejorar la entrada mediante IME y los tiradores de selección de texto del sistema.
- [x] **Android** — conectar TalkBack al árbol de accesibilidad de Zest.
- [x] **[iOS](ios.md)** — añadir selección de texto del sistema y compatibilidad con VoiceOver.
- [ ] **iOS** — comprobar la entrada, la selección y la accesibilidad en un dispositivo físico. Aplazado a petición del usuario.
- [x] **[Escritorio](widgets.md#decoración-de-ventanas-y-servicios-de-escritorio)** — añadir menús del sistema, un icono de bandeja y notificaciones nativas.
- [x] **Escritorio** — admitir barras de título de ventana personalizables.
