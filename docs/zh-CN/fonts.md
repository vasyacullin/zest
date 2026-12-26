# Zest 内置字体

[Zest](README.md) · [文档](index.md) · [English](../../assets/fonts/README.md) · [Русский](../ru/fonts.md) · **简体中文** · [Español](../es/fonts.md) · [日本語](../ja/fonts.md) · [Português (Brasil)](../pt-BR/fonts.md)

`zest-widgets` 的 `default-fonts` 特性会为 `Context::new()` 嵌入这些未经修改的可变字体。组件库、文本示例和测试也使用它们。`zest-text` 可直接接收字体字节。各字体的版权声明及完整的 SIL Open Font License 1.1 见[许可证目录](../../assets/fonts/licenses)。分发嵌入字体的构建产物时，请附带相应的 [Noto Sans](../../assets/fonts/licenses/NotoSans.ttf.OFL.txt) 和 [Noto Sans Arabic](../../assets/fonts/licenses/NotoSansArabic.ttf.OFL.txt) 声明。

字体来自 [Google Fonts](https://github.com/google/fonts/tree/6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec/ofl)，提交为 `6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec`。

| 本地文件 | `ofl/` 下的源文件 | SHA-256 |
|---|---|---|
| NotoSans.ttf | `notosans/NotoSans[wdth,wght].ttf` | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| NotoSansArabic.ttf | `notosansarabic/NotoSansArabic[wdth,wght].ttf` | `63111b5b2e074dd48cc67692e0a2726d86ee94c1c37fe8598257b7b4e87e869e` |

第一个字体涵盖示例中的拉丁文和西里尔文，第二个是阿拉伯文备用字体。这两种字体不能全面覆盖中日韩文字和表情符号。
