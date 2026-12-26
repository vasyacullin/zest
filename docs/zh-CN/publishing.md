# 发布 Zest

[Zest](README.md) · [文档](index.md) · [English](../publishing.md) · [Русский](../ru/publishing.md) · **简体中文** · [Español](../es/publishing.md) · [日本語](../ja/publishing.md) · [Português (Brasil)](../pt-BR/publishing.md)

仓库中的 Zest 分为内部 crate 和示例。应用安装 `zest-ui`，以 `zest` 的名称导入。启用 `widgets` 会引入配套的过程宏 `zest-ui-derive`。两个包都使用工作区版本号。

## 准备发布

更新工作区版本、锁文件以及 [README](README.md)、[参考手册](reference.md)和[快速入门](quickstart.md)中的安装示例。检查[文档索引](index.md)中的所有译文。保留英文 README 中的 `Run a demo`、`Build an app`、`Platform examples` 标题及其顺序。导出脚本借此在 crates.io 页面上优先展示安装步骤。运行 `python3 -B benchmarks/test_report.py`，测试示例并提交更改。

使用 Python 3.11 或更新版本、Git、rustfmt 和支持 `cargo publish --workspace` 的近期稳定版 Cargo。在仓库外选择一个新目录。[导出脚本](../../tools/prepare_release.py)读取指定的 Git 提交，合并库模块，复制测试、文档、着色器、平台文件、字体和许可证。它会预先编译内置着色器，因此应用只在使用自定义材质时需要 WESL 编译器。工作副本保持不变。

```sh
python tools/prepare_release.py ../zest-export --rev HEAD
cd ../zest-export
cargo test --workspace --all-features --locked
cargo check -p zest-ui --no-default-features --locked
cargo check -p zest-ui --features desktop --locked
cargo publish --registry crates-io --workspace --all-features --locked --dry-run
```

若检查失败，修复源码或导出脚本，提交更改并导出到另一个新目录。发布前将测试过的提交推送到 GitHub。README 和文档会链接到该提交。

## 发布两个包

在已测试的导出目录中，使用有权发布这两个 crate 的凭据运行 Cargo。

```sh
cargo publish --registry crates-io --workspace --all-features --locked
```

核对 [zest-ui](https://crates.io/crates/zest-ui) 和 [zest-ui-derive](https://crates.io/crates/zest-ui-derive) 的版本。在独立应用中从注册表安装依赖，构建 [README 示例](README.md#构建应用)并尝试[派生 Inspect](extras.md#检查数据与编辑代码)。
