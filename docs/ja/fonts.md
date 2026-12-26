# Zest の同梱フォント

[Zest](README.md) · [ドキュメント](index.md) · [English](../../assets/fonts/README.md) · [Русский](../ru/fonts.md) · [简体中文](../zh-CN/fonts.md) · [Español](../es/fonts.md) · **日本語** · [Português (Brasil)](../pt-BR/fonts.md)

`zest-widgets` の `default-fonts` 機能は、`Context::new()` 用にこれらの可変フォントを無改変で埋め込みます。ギャラリー、テキストデモ、テストでも使用します。`zest-text` にはフォントのバイト列を直接渡せます。各フォントの著作権表示と SIL Open Font License 1.1 の全文は[ライセンス一覧](../../assets/fonts/licenses)にあります。フォントを埋め込んだビルドには該当する [Noto Sans](../../assets/fonts/licenses/NotoSans.ttf.OFL.txt) と [Noto Sans Arabic](../../assets/fonts/licenses/NotoSansArabic.ttf.OFL.txt) の告知を同梱してください。

フォントの入手元は [Google Fonts](https://github.com/google/fonts/tree/6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec/ofl) のコミット `6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec` です。

| ローカルファイル | `ofl/` 以下の元ファイル | SHA-256 |
|---|---|---|
| NotoSans.ttf | `notosans/NotoSans[wdth,wght].ttf` | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| NotoSansArabic.ttf | `notosansarabic/NotoSansArabic[wdth,wght].ttf` | `63111b5b2e074dd48cc67692e0a2726d86ee94c1c37fe8598257b7b4e87e869e` |

一つ目はデモのラテン文字とキリル文字、二つ目はアラビア文字のフォールバック用です。この 2 書体だけでは日本語、中国語、韓国語や絵文字を広くカバーできません。
