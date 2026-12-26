# Fonts bundled with Zest

[Zest](../../README.md) · [Documentation](../../docs/index.md) · **English** · [Русский](../../docs/ru/fonts.md) · [简体中文](../../docs/zh-CN/fonts.md) · [Español](../../docs/es/fonts.md) · [日本語](../../docs/ja/fonts.md) · [Português (Brasil)](../../docs/pt-BR/fonts.md)

The `default-fonts` feature of `zest-widgets` embeds these unmodified variable
fonts for `Context::new()`. The gallery, text demos and tests also use them.
`zest-text` accepts explicit font bytes. Each font's copyright and complete
SIL Open Font License 1.1 are in [licenses](licenses). Include the corresponding
[Noto Sans](licenses/NotoSans.ttf.OFL.txt) and
[Noto Sans Arabic](licenses/NotoSansArabic.ttf.OFL.txt) notices with builds
that embed these fonts.

The fonts come from [Google Fonts](https://github.com/google/fonts/tree/6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec/ofl),
commit `6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec`.

| Local file | Source file under `ofl/` | SHA-256 |
|---|---|---|
| NotoSans.ttf | `notosans/NotoSans[wdth,wght].ttf` | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| NotoSansArabic.ttf | `notosansarabic/NotoSansArabic[wdth,wght].ttf` | `63111b5b2e074dd48cc67692e0a2726d86ee94c1c37fe8598257b7b4e87e869e` |

The first font covers the Latin/Cyrillic demo text; the second supplies the
Arabic fallback. These two fonts do not provide general CJK or emoji coverage.
