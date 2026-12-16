# Soft presets

`Tokens::soft_light()` and `Tokens::soft_dark()` (0.69, RFC-144) are for readers who find full contrast glaring:
**low glare, not low contrast.** The page is a warm grey rather than white or black, the text a softer grey, the
accents desaturated. Every declared text pair is still held at AA.

| | `text_primary` on the three surfaces | `text_muted` |
|---|---|---|
| `light` (Standard) | 16.4 to 17.8:1 | |
| `dark` (Standard) | 14.0 to 16.9:1 | |
| `soft_light` | 10.3 to 11.9:1 | 5.5 to 6.4:1 |
| `soft_dark` | 10.1 to 11.7:1 | 5.4 to 6.3:1 |

**Soft keeps body text between 4.5:1 and 13:1.** No standard sets a ceiling; 13:1 is snora's, chosen so that Soft is
clearly softer than Standard (14.0 to 17.8:1). The ceiling is checked for this pair only: it is not in
`Palette::check()`, which holds floors.

## Choosing one

Store an `Appearance { scheme, contrast }` and call `tokens()`; keep constructors for naming a preset in code.

<!-- not compiled: a two-line fragment; `examples/starter` (its Settings tab) compiles the whole recipe -->
```rust,ignore
let appearance = Appearance::new(Scheme::Dark, ContrastLevel::Soft);
let tokens = appearance.tokens(); // soft_dark
```

`ContrastLevel` is `Soft`, `Standard`, `Enhanced` (the AAA presets) or `High` (high contrast), and is
`#[non_exhaustive]`. The starter's Settings tab shows it: two `design::radio_group`s for this (one Tab stop each;
the arrow keys choose), two more for [text size and target size](text-and-target-size.md), and
`.theme(|app| snora::design::theme(&app.tokens))`. Its labels are the application's own.

<!-- The heading said "colour" until 0.72; the old anchor still works. -->
<a id="what-the-soft-pair-changes-beyond-colour"></a>

## What the soft pair changes beyond color

- The breadcrumb separator is held at 3:1 on every surface: `soft_light` takes a share of 0.57 (the earlier presets keep 0.5).
- `design::theme` holds every derived tier to the body text's contrast, so that iced's own marks (a radio dot) are not
  stronger than the text: [what iced's own styles draw](theme.md#what-iceds-own-styles-draw).
- Both presets draw a raised card's shadow at 0.12 (`Tokens::elevation`), as the standard presets do.

For text held at 7:1 see [AAA presets](aaa-presets.md); for the strongest, [High contrast](high-contrast.md).
