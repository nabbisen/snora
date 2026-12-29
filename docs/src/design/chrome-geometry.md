# Token-derived chrome geometry

The colors of the prefab chrome follow the `iced::Theme`. Its spacing and corners cannot, because an `iced::Theme` carries
neither. `snora::design::widget::*` is a variant of each prefab chrome widget that takes `&Tokens` first and maps its padding, its
gaps, its corner radii and its text sizes to your tokens.

```rust,ignore
{{#include ../../../examples/book_snippets/src/design_pages.rs:chrome_header}}
```

Snora never calls these on the application's behalf, and `snora::widget::*` is not changed by them. Each widget's body is written
once and takes its geometry from either path, so the two cannot drift apart.

## The mapping

`Spacing::comfortable()` is `{xs: 4, sm: 8, md: 12, lg: 16, xl: 24, xxl:
32}`; `Radius::default_roles()` is `{sm: 4, md: 6, lg: 10, pill: 999}`.
Each value is mapped to the token whose meaning fits it.

| Widget | Value | `snora::widget` | `snora::design::widget` | Same? | Why |
|---|---|---|---|---|---|
| header | vertical padding | 8 | `Spacing::sm` | yes | compact internal gap fits a shallow bar inset |
| header | horizontal padding | 16 | `Spacing::lg` | yes | section spacing fits outer chrome padding |
| header | title↔menu / filler↔controls gap | 12 | `Spacing::md` | yes | ordinary component gap between sibling controls. The title is also followed by a fixed 20 px spacer, so the title's end to the first menu is 12 + 20 + 12 = 44 |
| header | corner radius | 0 | `Radius::sm` | **no** | see "Chrome radius" below |
| footer | horizontal padding | 16 | `Spacing::lg` | yes | same role as header |
| footer | vertical padding | 6 | `Spacing::sm` | **no** | 6 has no clean token; `sm` chosen for rhythm with header |
| footer | corner radius | 0 | `Radius::sm` | **no** | same as header |
| sidebar | icon-button gap | 16 | `Spacing::md` | **no** | reclassified — sibling controls in one list read as "ordinary component gap", not "section spacing" |
| sidebar | rail padding | 16 vertical (8 horizontal) | `Spacing::lg` | yes, vertical | outer chrome padding, same role as header/footer |
| sidebar | button radius | 6 | `Radius::md` | yes | `Radius::md` is documented "buttons, chips, notices" |
| tab bar | tab-to-tab gap | 2 | `Spacing::xs` | **no** | no clean equivalent; smallest available |
| tab bar | bar horizontal padding | 12 | `Spacing::md` | yes | ordinary component padding |
| tab bar | icon↔label gap | 6 | `Spacing::sm` | **no** | shared "inline gap" rhythm, see below |
| tab bar | per-tab horizontal padding | 12 | `Spacing::md` | yes | button padding |
| tab bar | per-tab vertical padding | 8 | `Spacing::sm` | yes | button padding, smaller than horizontal |
| tab bar | corner radius | 0 | none | — | a straight bar under a straight underline |
| breadcrumb | crumb-to-separator gap | 6 | `Spacing::sm` | **no** | shared "inline gap" rhythm, see below |
| breadcrumb | trail horizontal padding | 12 | `Spacing::md` | yes | ordinary padding |
| breadcrumb | trail vertical padding | 4 | `Spacing::xs` | yes | shallow strip padding |
| breadcrumb | per-crumb horizontal padding | 4 | `Spacing::xs` | yes | compact button padding |
| breadcrumb | per-crumb vertical padding | 2 | `Spacing::xs` | **no** | no token smaller than `xs`; used as the floor |
| breadcrumb | button radius | 3 | `Radius::sm` | **no** | smallest radius available |
| menu | icon↔label gap | 6 | `Spacing::sm` | **no** | shared "inline gap" rhythm, see below |

**Shared inline gap.** The tab bar's icon-to-label gap, the breadcrumb's crumb-to-separator gap and the menu's icon-to-label gap
are one kind of thing, so all three take `Spacing::sm`.

**Chrome radius.** The header and the footer have square corners on the engine path, and `Radius::sm` (4), the smallest, on the
design path: a full-width bar reads oddly with a stronger rounding. The dialog's card takes `Radius::lg`.

**Values that follow no token.** Each is the same on both paths, except the rows marked "(unstyled)", which say what the design
path does.

| Where | Literal | What it is |
|---|---|---|
| header | a fixed 20 px spacer | between the title and the first menu (title to menu is `gap + 20 + gap`) |
| header, footer | `radius: 0.0` (unstyled) | square corners (see *Chrome radius*) |
| sidebar | rail width 64, icon box 48 | with `Tooltip`, the rail is 64 wide and each button is the 48 square. With `Beneath` (the default) and `Beside`, the 48 square is the icon's box and the button adds the name; the rail is as wide as its longest name needs. An item grows past 48 where the control floor is larger, and the rail with it |
| sidebar | horizontal padding 8 | derived: `(64 − 48) / 2` |
| sidebar | labelled rail at most 240 wide | its widest form |
| sidebar | label gap `gap / 2` | between a button and its name; follows the mapped `gap` |
| sidebar | unstyled tooltip: radius 6, padding `[4, 8]`, gap 4, border 1 | the styled path maps these through `card_raised` |
| sidebar, breadcrumb | button padding 0, border width 0 | "no padding", "no border" |
| tab bar | underline 2 px; bottom edge 1 px | the active tab's indicator; the bar's edge (its container paints no border, which a test asserts) |
| tab bar | vertical padding 0 | tabs supply their own, through their button padding |
| tab bar | inactive label `mix(text, page, 0.3)` (unstyled) | on the design path the share is the first that holds the palette's level |
| breadcrumb | ancestor rule 1 px | under an ancestor crumb |
| breadcrumb | separator `mix(text, page, 0.5)` | held to 3:1 as a glyph |
| menu | iced's default button padding | a trigger's and an item's padding |

## Density

The geometry comes from `tokens.spacing` and `tokens.radius`, and not from `tokens.density`: `Density::Compact` is reserved and
resolves to nothing yet. To make the chrome denser, change `tokens.spacing`.
