# Шрифты в комплекте с Zest

[Zest](README.md) · [Документация](index.md) · [English](../../assets/fonts/README.md) · **Русский** · [简体中文](../zh-CN/fonts.md) · [Español](../es/fonts.md) · [日本語](../ja/fonts.md) · [Português (Brasil)](../pt-BR/fonts.md)

Функция `default-fonts` крейта `zest-widgets` встраивает эти вариативные шрифты без изменений для `Context::new()`. Их используют галерея, текстовые демо и тесты. `zest-text` принимает байты шрифтов напрямую. Уведомления об авторских правах и полный текст SIL Open Font License 1.1 для каждого шрифта находятся в [каталоге лицензий](../../assets/fonts/licenses). При встраивании шрифтов приложите к сборке соответствующие уведомления [Noto Sans](../../assets/fonts/licenses/NotoSans.ttf.OFL.txt) и [Noto Sans Arabic](../../assets/fonts/licenses/NotoSansArabic.ttf.OFL.txt).

Источник шрифтов — [Google Fonts](https://github.com/google/fonts/tree/6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec/ofl), коммит `6c1dbe27dcf7d817d4b62cec033ba77fa8e2a5ec`.

| Локальный файл | Исходный файл в `ofl/` | SHA-256 |
|---|---|---|
| NotoSans.ttf | `notosans/NotoSans[wdth,wght].ttf` | `bfb7bb691513f12e734dc346c03a03f784912432d7e3fa8e56efcf906fe86b3d` |
| NotoSansArabic.ttf | `notosansarabic/NotoSansArabic[wdth,wght].ttf` | `63111b5b2e074dd48cc67692e0a2726d86ee94c1c37fe8598257b7b4e87e869e` |

Первый шрифт покрывает латиницу и кириллицу примеров, второй служит запасным для арабского письма. Для китайского, японского, корейского и эмодзи понадобятся дополнительные шрифты.
