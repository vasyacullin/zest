# Publicar Zest

[Zest](README.md) · [Documentación](index.md) · [English](../publishing.md) · [Русский](../ru/publishing.md) · [简体中文](../zh-CN/publishing.md) · **Español** · [日本語](../ja/publishing.md) · [Português (Brasil)](../pt-BR/publishing.md)

El repositorio divide Zest en crates internos y demos. Las aplicaciones instalan `zest-ui` y lo importan como `zest`. Al activar `widgets` se incluye la macro procedural correspondiente de `zest-ui-derive`. Ambos paquetes usan la versión del espacio de trabajo.

## Preparar una versión

Actualiza la versión del espacio de trabajo, el archivo de bloqueo y los ejemplos de instalación del [README](README.md), la [referencia](reference.md) y el [inicio rápido](quickstart.md). Comprueba todas las traducciones del [índice de documentación](index.md). Mantén los títulos `Run a demo`, `Build an app` y `Platform examples` en ese orden en el README en inglés. El script de exportación los usa para mostrar primero la instalación en crates.io. Ejecuta `python3 -B benchmarks/test_report.py`, prueba los ejemplos y confirma los cambios en Git.

Usa Python 3.11 o posterior, Git, rustfmt y un Cargo estable reciente compatible con `cargo publish --workspace`. Elige un directorio nuevo fuera del repositorio. El [script de exportación](../../tools/prepare_release.py) lee el commit elegido, agrupa los módulos y copia pruebas, documentación, shaders, archivos de plataforma, fuentes y licencias. Compila una vez el shader integrado, de modo que las aplicaciones solo necesitan el compilador WESL para materiales propios. La copia de trabajo queda intacta.

```sh
python tools/prepare_release.py ../zest-export --rev HEAD
cd ../zest-export
cargo test --workspace --all-features --locked
cargo check -p zest-ui --no-default-features --locked
cargo check -p zest-ui --features desktop --locked
cargo publish --registry crates-io --workspace --all-features --locked --dry-run
```

Si falla alguna comprobación, corrige el código o el script, guarda la corrección en un commit y exporta a otro directorio nuevo. Sube el commit probado a GitHub antes de publicar. El README y la documentación enlazan a esa revisión exacta.

## Publicar ambos paquetes

Desde la exportación verificada, ejecuta Cargo con credenciales para ambos crates.

```sh
cargo publish --registry crates-io --workspace --all-features --locked
```

Comprueba las versiones de [zest-ui](https://crates.io/crates/zest-ui) y [zest-ui-derive](https://crates.io/crates/zest-ui-derive). En otra aplicación, compila el [ejemplo del README](README.md#crear-una-aplicación) usando el registro y prueba a [derivar Inspect](extras.md#inspeccionar-datos-y-editar-código).
