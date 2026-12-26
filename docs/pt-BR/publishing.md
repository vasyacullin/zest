# Publicação do Zest

[Zest](README.md) · [Documentação](index.md) · [English](../publishing.md) · [Русский](../ru/publishing.md) · [简体中文](../zh-CN/publishing.md) · [Español](../es/publishing.md) · [日本語](../ja/publishing.md) · **Português (Brasil)**

O repositório divide o Zest em crates internos e demonstrações. Os aplicativos instalam `zest-ui` e importam como `zest`. Ativar `widgets` inclui a macro procedural correspondente de `zest-ui-derive`. Os dois pacotes usam a versão do workspace.

## Preparar uma versão

Atualize a versão do workspace, o arquivo de bloqueio e os exemplos de instalação no [README](README.md), na [referência](reference.md) e no [início rápido](quickstart.md). Confira todas as traduções no [índice da documentação](index.md). Mantenha os títulos `Run a demo`, `Build an app` e `Platform examples` nessa ordem no README em inglês. O script de exportação usa esses títulos para colocar a instalação primeiro no crates.io. Execute `python3 -B benchmarks/test_report.py`, teste os exemplos e faça o commit.

Use Python 3.11 ou posterior, Git, rustfmt e uma versão estável recente do Cargo com suporte a `cargo publish --workspace`. Escolha um diretório novo fora do repositório. O [script de exportação](../../tools/prepare_release.py) lê o commit selecionado, reúne os módulos e copia testes, documentação, shaders, arquivos das plataformas, fontes e licenças. Ele compila o shader integrado uma vez, então os aplicativos só precisam do compilador WESL para materiais próprios. A cópia de trabalho permanece intacta.

```sh
python tools/prepare_release.py ../zest-export --rev HEAD
cd ../zest-export
cargo test --workspace --all-features --locked
cargo check -p zest-ui --no-default-features --locked
cargo check -p zest-ui --features desktop --locked
cargo publish --registry crates-io --workspace --all-features --locked --dry-run
```

Se alguma verificação falhar, corrija o código ou o script, faça o commit e exporte para outro diretório novo. Envie o commit testado ao GitHub antes de publicar. Os links do README e da documentação apontam para essa revisão exata.

## Publicar os dois pacotes

Na exportação testada, execute o Cargo com credenciais para os dois crates.

```sh
cargo publish --registry crates-io --workspace --all-features --locked
```

Confira as versões de [zest-ui](https://crates.io/crates/zest-ui) e [zest-ui-derive](https://crates.io/crates/zest-ui-derive). Em outro aplicativo, compile o [exemplo do README](README.md#criar-um-aplicativo) com os pacotes do registro e experimente [derivar Inspect](extras.md#inspecionar-dados-e-editar-código).
