# AAA presets

`Tokens::light_aaa()` and `Tokens::dark_aaa()` hold **every declared text pair at
7:1** (WCAG 1.4.6, AAA), while keeping Light's and Dark's character. They
are for applications that hold their text to AAA, for instance for older readers.

## Which preset

| Preset | Text | Non-text | For |
|---|---|---|---|
| `light`, `dark` | AA, 4.5:1 | 3:1 | general use |
| `light_aaa`, `dark_aaa` | **AAA, 7:1** | 3:1, as their parents | Light's or Dark's character at AAA text |
| `soft_light`, `soft_dark` | AA, 4.5:1, and `text_primary` **at most 13:1** | 3:1 | less glare ([Soft presets](soft-presets.md)) |
| `high_contrast_light`, `high_contrast_dark` | ≥ 8.38:1 | borders at 21:1 against the page (19.80:1 on `high_contrast_dark`'s raised surface) | maximum contrast ([High contrast](high-contrast.md)) |

`Tokens::presets()` lists every preset, in this order. Each declares its level as
[`Palette::text_contrast`](tokens.md#the-palettes-text-level): `Aa` for `light`, `dark` and the soft pair, `Aaa` for the other four.

## In every state

**The 7:1 holds while the reader points at a control or presses it,** not only at rest:
- for every `design::button` variant, both chips, `button::link` and a notice's action;
- hovered and pressed;
- on every neutral surface (`background`, `surface`, `surface_raised`);
- measured on the pixels drawn.

**Every word snora draws is measured as drawn:** tab labels, crumbs, sidebar names, menu items, tooltips, a notice's title and
body, toasts and the rest. An inactive tab's label is held at 7:1 too, so it is close to the active one: the tab's state is carried
by its underline, held at 3:1, and **the muted label is a secondary cue.** Every state also differs visibly from rest.

## How they were made

Each keeps its parent's background, surfaces and border. A role moves **only if one
of its declared text pairs is under 7:1**, and then by the smallest step that reaches
it:
- a lightness-only shift in OKLCh, holding chroma and hue as far as the sRGB gamut
  allows (the hue shifts below show where it does not; no role's hue moves more than
  6°, asserted; chroma is held to within 0.010, asserted, except `dark_aaa`'s accent
  and info, where the gamut clips it from 0.162 to 0.131, 19 %);
- bisected to the floor.

**One role moves with another:** `light_aaa`'s `focus` is its accent, as Light's is, so it
moved when the accent did (`#1544ce`). `dark_aaa`'s `focus` is unchanged.

A fill moves only when its *own text* needed it, never because its boundary against a
surface was low: that pair is non-text, at 3:1. Two properties are asserted, besides
the 7:1 sweep:
- **the hierarchy keeps its order:** `text_primary` ≥ `text_secondary` ≥
  `text_muted`, on every surface;
- **no role's hue moves more than 6°.**

### `light_aaa` against `light`

| Role | Parent | AAA | Hue shift | Lowest declared text pair |
|---|---|---|---|---|
| `text_muted` | `#6a717e` | `#4d5461` | 0.0° | 7.05:1 |
| `accent, info` | `#1d4ed8` | `#1544ce` | 0.0° | 7.05:1 |
| `success` | `#15803d` | `#006725` | 2.3° | 7.05:1 |
| `warning` | `#9a5b00` | `#874900` | 5.1° | 7.05:1 |
| `danger` | `#b3261e` | `#ad1f18` | 0.0° | 7.05:1 |

`text_primary` and `text_secondary` are unchanged, at 16.44 and 8.12.

### `dark_aaa` against `dark`

| Role | Parent | AAA | Hue shift | Lowest declared text pair |
|---|---|---|---|---|
| `text_muted` | `#828b97` | `#a6afbc` | 0.0° | 7.05:1 |
| `accent, info` | `#5b9bff` | `#70b2ff` | 5.4° | 7.05:1 |
| `danger` | `#ff6b6b` | `#ff7372` | 0.3° | 7.05:1 |

`text_primary`, `text_secondary`, `success` and `warning` are unchanged.

## The hierarchy is quieter at AAA

Muted text at 7:1 sits close to secondary text: 7.05 against 8.12 in `light_aaa`,
and 7.05 against 7.62 in `dark_aaa`. Color then carries less of the hierarchy. **In
an AAA application, let size and weight carry it** ([Typography](typography.md)),
not color alone. That is better for older readers anyway.

Set the weight on the `Font` you draw with, and prefer `Bold` to `Semibold`
([why](typography.md#weight-is-yours-and-bold-is-the-safe-one)).
