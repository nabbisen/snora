# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

While the crate version is below 1.0, breaking changes are signaled by a
**minor** bump (e.g. `0.7.0` → `0.8.0`); patch releases (`0.7.0` → `0.7.1`)
are bug fixes and additive changes only.

**This file holds the current series, 0.60 onward.** Each closed series of
ten minors has its own file, which does not change (RFC-107):

| Series | File |
|---|---|
| 0.50 – 0.59 | [`changelog/0.5x.md`](changelog/0.5x.md) |
| 0.40 – 0.49 | [`changelog/0.4x.md`](changelog/0.4x.md) |
| 0.30 – 0.39 | [`changelog/0.3x.md`](changelog/0.3x.md) |
| 0.20 – 0.29 | [`changelog/0.2x.md`](changelog/0.2x.md) |
| 0.10 – 0.19 | [`changelog/0.1x.md`](changelog/0.1x.md) |
| 0.7 – 0.9 | [`changelog/0.0x.md`](changelog/0.0x.md) |

History begins at 0.7.0. Earlier release notes are recorded in the
per-version migration guides under [`docs/guides/`](docs/src/guides/).

## [Unreleased]

### Changed

- **The toast stack keeps each toast's time, and publishes its `on_dismiss` when it runs out** (RFC-148). Nothing needs
  wiring: no subscription, no attention message, no sweep. A toast's time runs only while it is shown and nobody is on
  it, by pointer or keyboard, and then starts again in full, so **a toast waiting for room no longer expires unseen**.
  `on_dismiss` is now sent for expiry as well as for the ×. A toast replaced under its id by another title, message or
  lifetime gets its whole time; a rebuilt stack gives every toast its whole time. Nothing stops compiling. See the
  [migration guide](docs/src/guides/migration-0.69-to-0.70.md). The examples drop their wiring.
- **`snora::toast::Holds::sweep` and `Holds::attend` do nothing:** they remove nothing and change nothing, so upgrading
  alone is enough. A test that expires toasts through `sweep` now fails, and an application that removes toasts only
  by sweeping, with nothing on `on_dismiss`, keeps them.
- **The `workbench`, `breadcrumb` and `responsive_body` examples give their controls an id that stays the same**
  (RFC-149): focus stays on a button when the page changes around it, and a debug build says nothing about them. **If
  your application began as a copy of one of them,** give your rows' controls ids the same way: name the row, not its
  place.

### Deprecated

- `AppLayout::on_toast_attention`, `ToastAttention`, `snora::toast::subscription`, `snora::toast::Holds` (`sweep`,
  `attend`), `Toast::with_created_at` and `Toast::is_expired`. Each still compiles; the two `Holds` methods do
  nothing, and the others work as before. Removed in 0.73, the third minor after this one (the versioning policy).

### Fixed

- **Focus stays on a control with the same id, wherever its row went** (RFC-149). Before, rows arriving above the
  focused control with no press (a feed, a background load, a filter, a re-sort) left focus on another row, because
  iced keeps widget state by place, and the next Enter pressed what the reader had not chosen. A `snora::control`,
  `text_input` or `text_editor` **with an id that stays the same** now keeps focus. Nothing scrolls, and your own
  `focus(id)`, a click, Tab and Escape win. A followed input's caret goes to its end. **A control without such an id
  behaves as before**, above all one of several with the same words: give it an id (one made in `view` counts as
  none). **In a debug build** snora says so on standard error, once per control; a release build says nothing. The
  book's [limit](docs/src/guides/keyboard.md#rows-that-arrive) says it plainly, and a list of snora's that needs no id
  is planned (RFC-149 part 2). This changes where focus lands in any application whose lists update. See the
  [migration guide](docs/src/guides/migration-0.69-to-0.70.md).
- **`design::button`'s variants and the chips take an id, so the warning's fix can always be made** (RFC-149).
  **Breaking, one line per site:** they return `Button`, `Chip` and `Removable` instead of an `Element`, each with
  `.id(..)` (and `.remove_id(..)` for a removable chip's ×) and nothing else; add `.into()` where you returned,
  stored or collected one. The warning is never about a control an application cannot name: breadcrumb crumbs,
  menu items and a notice's buttons. `snora-interaction` gains `unwarned` (for snora's own crates). **A toast's close
  mark stays on its own toast, because the stack keeps each toast by its id; it is also named from that id**
  (`snora-toast-{id}-close`, on the rendered-surface identifiers page), so the warning never asks it for one and
  your `focus(id)` can reach it.

## [0.69.0] — 2026-12-07

**Upgrading from 0.68:** read the [0.68 → 0.69 migration guide](docs/src/guides/migration-0.68-to-0.69.md).

> **In short:** **focus that moves without the pointer is scrolled into view** (RFC-147, from aaai): Tab, a removal, a
> closing dialog or your own `focus(id)` no longer leaves the focused control outside a scrollable's view. **Two soft
> presets, and a way to choose** (RFC-144 step 1): `soft_light` and `soft_dark` for readers who find full contrast
> glaring, `Appearance { scheme, contrast }` with the starter's Settings tab as the recipe, and `Palette::check()` for a
> palette of your own. **snora's tick, chevron and × come from its own font** (RFC-145), so they are drawn on a machine
> with no font for them. A tab or side bar item keeps focus after it switches the view, and a toast stack taller than
> the window shows the newest toasts that fit whole. **Every action in the examples can be taken from the keyboard.**
>
> **Code:** none required. `Tokens::presets()` lists eight presets, not six (the soft pair is appended). The task
> `traverse` and `focus_zone` return has a second action, a redraw. `snora_interaction::Keyed` is deprecated.
> `cargo-semver-checks` against 0.68.0 found one thing, on six crates: that deprecation (a warning, not a break). **If your application began as a copy of an
> example,** add what [the migration guide's §7](docs/src/guides/migration-0.68-to-0.69.md#7-if-your-application-began-as-a-copy-of-an-example)
> lists: toast holds, Tab, and `snora::control` for iced's `button`.
>
> **Appearance:** the two high-contrast presets draw no shadow under a raised card or a tooltip. The ×'s and the
> select chevron's boxes are about 3 px wider. A toast stack taller than the window shows fewer toasts, all whole. A
> control that takes focus from the keyboard inside a `scrollable` is scrolled into view. The six earlier presets
> otherwise draw what they drew.
>
> **Security:** no third-party crate changed since 0.68.0: `snora-interaction` now names `iced_graphics`, which was
> already in every dependency tree. The advisory gate is clean, with the same accepted advisories.

### Fixed

- **Focus that moves without the pointer is scrolled into view** (RFC-147; reported by aaai, 2026-12-02). Before, Tab, a
  removal, a closing dialog or your own `focus(id)` could leave focus, and its ring, outside a scrollable's view.
  Nothing to call. A pointer press never scrolls; rows added around the focused control never move the page, except
  that a `keeps_focus` control pressed from the keyboard is in view afterwards. Closing a dialog or a menu scrolls to
  the control focus returns to, even if the reader had scrolled away. An `on_scroll` handler hears snora's scroll too.
  A `text_input` or `text_editor` is told from another by its id: make it once, in your state, not in `view`, or the
  focused input is pulled back into view after each message.
  See [the keyboard guide](docs/src/guides/keyboard.md#focus-is-scrolled-into-view) for the limits.
- `traverse` and `focus_zone` ask for a redraw after they move focus, so a move made by a task with no message in front
  of it is drawn. **Their task now has two actions:** a test that runs it by hand must let the second pass.
  `snora-interaction` gains `Inert::right_to_left` (for snora's own crates).
- **A tab or side bar item keeps focus after it switches the view, and a header menu's title gets it back when its
  menu closes,** whatever the page gained or lost. Before, if the page then had another number of controls (a view
  switched, or a menu item such as "Open" changed the page), nothing was focused and the next Tab started again at the
  header. The same holds when one of them led to a dialog or sheet. Both paths. Nothing to change. One whose own label
  changes (a count in it) keeps focus. If the press, or the menu item, changes the bar itself, focus stays on the item
  with the same name in its place, or nowhere; before, such a press could put focus on another item. A press that
  takes the side bar away now leaves nothing focused; before, a control of the page could receive focus.
  `snora-interaction` gains `keeps_place` (for snora's own crates).
- **A toast stack taller than the window** now shows the newest toasts that fit whole. Before, the
  rest were squeezed to nothing and could still take focus, so Enter closed a toast nobody had seen;
  at the bottom positions it was the **newest** that vanished, and with enough toasts none was drawn.
  A toast the reader is on is never pushed out, and at least one is always shown. A waiting toast's
  time runs, as a squeezed toast's did: use `persistent()` for anything the reader must not miss
  (every error is persistent by default).
- A toast held by keyboard focus is released when the view around `snora::render` is rebuilt; before,
  it never expired.
- **Opening or closing a menu or a modal no longer rebuilds the toast stack.** Before, focus on a
  toast was lost, and a toast held by keyboard focus was never released and so never expired.

### Added

- **Two soft presets, `soft_light` and `soft_dark`** (RFC-144 step 1), for readers who find full contrast glaring. Body
  text is held between 4.5:1 and 13:1 on all three surfaces (no standard sets a ceiling; 13:1 is snora's, chosen so Soft is
  clearly softer than Standard, 16.9 to 17.8:1). They are appended to `Tokens::presets()`, which now lists **eight**.
- **`Appearance { scheme, contrast }`** (`Scheme`: `Light`/`Dark`; `ContrastLevel`: `Soft`/`Standard`/`Enhanced`/`High`),
  `Copy`, with `Appearance::tokens()` resolving the choice to a preset. Choose with `Appearance`; name a preset with its
  constructor. The starter's Settings tab shows it: two `design::radio_group`s and `.theme(..)`.
- **`Palette::check()`** reports, per role pair, a contrast that falls under its floor, and a colour that is not opaque or is
  out of range, as a `PaletteReport` (`PaletteFailure`, `PaletteProblem`). For applications that build their own palette.
- **`Tokens::elevation`** (`Elevation { shadow_alpha }`): the shadow a raised card casts. 0.12 in `light`, `dark`, the two AAA
  presets and the soft pair; 0.0 in both high-contrast presets (see Changed).
- `snora_interaction::ToastStack`, the widget the engine builds the stack from.

### Changed

- **The two high-contrast presets draw no shadow under a raised card or a tooltip.** A blurred shadow is neither a border nor a
  flat fill, and those presets separate a surface from the page by its border alone; the border is no longer firmed against a
  shadow that is not there. **Re-check screenshots of a raised card or tooltip in either high-contrast preset.** To keep the
  shadow, set `tokens.elevation.shadow_alpha = 0.12`. The other presets draw what they drew.
- **The breadcrumb separator is held at 3:1 on every surface in every preset** (RFC-144): from a share of 0.5 upward, the
  smallest that does. The six earlier presets keep 0.5 and draw what they drew; `soft_light` takes 0.57.
- **`design::theme` holds a derived tier to the body text's contrast.** A tier the shift would take further from the page
  than `text_primary` is mixed back toward its base. In the six earlier presets none reaches that line, so nothing moves;
  in `soft_dark` three `strong` tiers are held (iced's radio dot was 13.17:1 against the text's 11.73).
  `docs/src/design/theme.md` now says what iced's own styles draw, and names the three that stay low:
  `text::secondary` and a `text_input`'s placeholder (1.00 to 1.10:1, the same colour; the page gives the one-line style that
  reads `text_muted` instead), and a disabled input's value (exempt).
- **The `context_menu` example opens from the keyboard:** Shift+F10 and the Menu key open it at the focused control, and
  its menu is snora's `render_menu`, so ↓ ↑ Home End move in it. It now draws a heading above its items. snora binds
  neither key: copy the example's lines if your application began from it.
- **The checkbox tick, the select chevron and the × are drawn from snora's own font** (RFC-145), not from the machine's.
  They are there on a machine with no font for "✓", "▾" or "×", where before nothing was drawn; the × is as large as
  Lucide's "X", and no mark is smaller, in either direction, than its character was in DejaVu. Nothing to change: snora
  loads the font, and tests and selectors still find the old characters. At default sizes the ×'s and the chevron's
  boxes are about 3 px wider than before, and the tick's about the same. Windows, macOS and the web are untested. `snora-interaction` gains `MarkGlyph` (for snora's own crates) and names
  `iced_graphics`, already in every dependency tree. About 2 KB.
- A toast stack just built (an application's first frame, or a rebuilt view) reports `FocusLost` and
  `PointerLeft` once for every toast the reader is not on.
- `Holds::attend`: a `PointerLeft` or `FocusLost` for a hold the toast does not have no longer
  restarts its countdown.
- The `starter`, `workbench` and `rtl` examples wire `on_toast_attention`. **If your application began
  as a copy of one of them, add the same lines:** without them no toast is held, so one can expire while
  it is read.
- The `rtl`, `breadcrumb`, `design_workbench`, `header_menu`, `multi_view`, `responsive` and `skeleton` examples route
  Tab and Shift+Tab (`snora::keyboard::traverse`), as `starter`, `tab`, `toast` and `workbench` did: before, Tab reached
  none of their controls. **If your application began as a copy of one of them, add the same arm and subscription:**
  iced binds no Tab of its own.
- **Every action in the examples can be taken from the keyboard.** `starter`, `tab`, `toast`, `workbench`,
  `breadcrumb`, `multi_view`, `rtl`, `dialog`, `sheet`, `context_menu` and `responsive_body` used iced's `button`, which
  takes no keyboard input: in `starter`, no key opened the dialog or added a toast. They use `snora::control` now, and
  the last four route Tab. **If your application began as a copy of one of them, replace `button(…)` with
  `snora::control(…)`:** the builder is the same. The book's and the style modules' examples say the same.

### Deprecated

- `snora_interaction::Keyed`: nothing in snora uses it.

## [0.68.0] — 2026-12-03

**Upgrading from 0.67:** read the [0.67 → 0.68 migration guide](docs/src/guides/migration-0.67-to-0.68.md).

> **In short:** **every keyboard, focus and overlay claim in the book now has a test** (the 0.68 coverage work), and
> the tests found six defects, all fixed here: **the focus ring sits 2 px off every control** so it can be seen on a
> filled one; **a dropdown with no room below opens above** instead of opening an empty list; **a select's chevron and
> a removable chip's × keep their width**; the labelled side bar's names keep an inset from their highlight; every
> `radio_group` option and the icon-only rail reach the minimum target size; and a saturated page colour's control
> border clears 1.5:1. The tests also corrected more than twenty sentences of the book.
>
> **Code:** none required. Additions in `snora-interaction`, for snora's own crates: `MinTarget`, `YieldingRow`,
> `target_floor`. `cargo-semver-checks` against 0.67.0 found nothing, on all six crates. Two token values changed:
> every preset's `FocusTokens::ring_offset` is 4, or 5 in the high-contrast presets (was 2).
>
> **Appearance:** a focused control's ring is 2 px further out, and a header menu's open dropdown is 2 px roomier and
> lower. A labelled side bar with a long name is wider. A long label in a select or removable chip wraps. A dropdown on
> the window's bottom edge opens above. With `targets.min` above the default, radio options and the icon-only rail are
> larger. Unfocused frames at the default tokens are otherwise unchanged.
>
> **Security:** one third-party crate changed since 0.67.0: `pin-project-lite` 0.2.17 was yanked upstream, so the
> lockfile takes 0.2.19 (it reaches snora through `zbus`, for the Linux theme detection). If your own `cargo deny` or
> `cargo audit` reports the yank, run `cargo update -p pin-project-lite`: our lockfile does not bind yours. The advisory
> gate is clean, with the same accepted advisories. `deny.toml` and the threat model now say that `paste` is absent from **snora's** Linux graph, not from
> yours.

### Added

- **`snora_interaction::MinTarget`: a pointer target that is not a focus target, grown to the control floor** (used by `snora-widgets`; applications use `snora`, as the crate's own documentation says). `Control` reaches
  `max(24 px, 1.5 x its text, the minimum-target token)` by growing its own box; `MinTarget::new(content, token)` puts the same
  floor (one function, read by both) around content that a `mouse_area` or another widget makes interactive. The box grows
  around the content: in height half above and half below, in width at the end only (`align_x` says which end, for a right-to-left
  group), so a column of short and long options keeps its dots in line. `text_size` measures the `1.5 x` term against the text the content carries, as `Control`'s does. The floor is resolved inside the parent's limits, as `Control`'s is: in a room narrower than the floor the box is the room.
  `radio_group`'s options use it (see Fixed).
- **`snora_interaction::YieldingRow` and `snora_interaction::target_floor`**, for snora's own crates, not for applications,
  as `MinTarget` is.
  - `YieldingRow` is a row whose first child takes the room the others leave. The select and the removable chip use it,
    so their chevron and × keep their width (see Fixed, finding 5).
  - `target_floor(text, min_target)` is the control floor, `max(24, 1.5 × text, min_target)`: the one function `Control`,
    `MinTarget` and the chip's corner radius all read.

### Fixed

- **A select or removable chip with a long label in a narrow space lost its chevron or ×; its text now wraps and the control grows** (reported by aaai, 2026-12-02).
  A control's fixed parts (a chevron, a ×) keep their width; its text takes what is left and wraps, and the control grows to hold the wrapped text.
  Squeezed to 150 px the select's chevron (8 px on the engine path, 7 px on the design path) and the chip's × (8 px) were laid out 0 px wide, in both
  directions: the label came first in its row and took all the room. The label now yields to the part after it. A wrapped chip's pill keeps the corner radius of
  the one-line pill (it was a stadium that grew with the text); a control at its natural width, and a `Shrink` select or chip in a wide container, draw and measure as before.
  The notice's dismiss, the toast's × and the checkbox, toggle and radio marks were measured and were never affected.

- **A dropdown or select near the bottom of the window no longer opens an empty list: it opens above when there is more room there** (found by the 0.68 coverage work).
  A trigger on the window's bottom edge opened a list 0 px tall (the open select drew the same pixels as the closed one) that the arrow keys could still walk; a trigger 10 px
  from the bottom opened one too short to show an item. **The list opens below its trigger; if it does not fit below and there is more room above, it opens above instead.
  Either way it is no taller than the room on its side, and the rest scrolls.** Below wins a tie and wins whenever the whole list fits below, so **nothing that opened normally moves**
  (every frame of the suites that draws one is identical before and after). Above, the list's bottom edge is one ring's reach over the trigger, the same clearance as below, so a
  focused trigger's ring is clear on either side. It is one change in `MenuAnchor`'s placement, which both the header menus and the design `select` use, and the arrow keys' walk
  computes its list with the same function.

- **A labelled side bar's active highlight no longer presses against its longest name** (reported by arama, 2026-11-16, on 0.57).
  A labelled rail item (names beneath or beside their icons) was one button with no padding, so its highlight ended at the name's own box:
  1.5 to 2.5 px from the ink of the longest name, on both sides, on the unstyled and the design path, at the default text size and at 1.5 times it,
  and it happened to the item most likely to be active, the first and often the longest. **A name is now never closer than the rail's own `label_gap` to its
  highlight's edge** (half the gap between two items: 8 px unstyled, half the spacing token on the design path, 6 at the default), and an item is never narrower than
  its 48 px icon box. Beneath, the item is `max(48, name + 2 x label_gap)` wide, the name centred; beside, the inset is after the name, at the end only (the right
  under left-to-right, the left under right-to-left), and the icon does not move. **What adopters will see:** a rail whose names all fit the icon box with an inset to
  spare does not change; a rail with a longer name is one inset wider beside and two beneath (8 and 16 px unstyled, 6 and 12 at the default design spacing); and a
  name that was within one inset of the rail's cap (240 px less the rail's own padding) now wraps. The icon-only rail (names in tooltips) is unchanged.

- **A `radio_group` option reaches the control floor, as every other pointer target snora draws does** (reported by orbok, 2026-11-30).
  Each option is a pointer target inside a group that is one focus stop, and was its dot and label with 6 px above and below: 30.2 px tall
  on the design path and 32.8 on the unstyled one at the default text, so it cleared the default floor of 24 and **no larger one**.
  An application that set `Tokens::targets.min` to 44 (orbok's) had options of 60.4 x 30.2 while the group as a whole reached 44; at 60, 30.2.
  Every option is now at least `max(24, 1.5 x its text, targets.min)` high and wide, in a column and in a row, on both paths and under both directions;
  a short label made wider than itself keeps its dot at the start edge. **At the default token and text nothing moves**:
  all 64 frames of the group (six presets and two stock themes, both directions, column and row, with and without a selection) are identical
  before and after. `every_control.rs` read focus targets only, which is why no test saw an option.

- **`snora-style`: a theme's `Background.strong`, the border iced draws between a control and its page, now clears 1.5:1 against
  the page for every background colour.** The search that grows the shift until the floor is met stopped at its cap with the floor
  unmet when the background was a saturated red, magenta, violet or blue: lightening such a colour clips a channel and changes the colour, so the
  contrast fell as the shift grew (`#cc5252` ended at `#ff0000`, 1.07:1). **Who could have seen it:** an application that built a
  theme from a custom palette whose page is a saturated red or magenta, or, rarely, a violet or blue (198 of 28,800 sampled
  colours, hue every 5 degrees, saturation and value 0.05 to 1.0, were under 1.5:1: 164 of them at hue 335 to 25 degrees; the worst
  1.06:1); **no built-in preset is affected** and every preset's, and every
  grey's, border is unchanged, as is every colour whose search met the floor. The search now has three steps: away from the seed's own
  tone as before; if the cap is reached with the floor unmet, the other direction by the same steps; and if neither clears, black or
  white, whichever contrasts more with the page (at least 4.58:1, so the floor holds for every colour by construction).

- **A focused button is told from an unfocused one in every theme: every control's focus ring now sits 2 px off the control.** The
  ring was drawn flush with the control, so on a filled control it had two neighbours (the page and the control's own fill) and no
  one colour clears 3:1 against both: in the default light preset a focused primary button's ring was `#1d4ed8` on a `#1d4ed8` fill
  (1.00:1), the same button 2 px larger. It affected `button::primary`, `button::danger` and the primary design control in all six
  presets, a filled `snora::control` in 17 of the 22 stock themes (down to 1.05:1), the design tabs' underline and the breadcrumb.
  A ring now keeps a band of the surface between itself and its control, so its one neighbour is the surface it was always chosen
  against (the same rule as the side bar's, now every control's), and it clears 3:1 against what its inner edge touches in every
  target of the sweep (0 of 1060 under 3:1; 217 before). **Token values changed, which an application may read:** every preset's
  `FocusTokens::ring_offset` is now its `ring_width` plus 2: **4** in `light`, `dark`, `light_aaa` and `dark_aaa` (was 2), **5** in
  `high_contrast_light` and `high_contrast_dark` (was 2; the 3 px ring no longer overlaps the control by 1 px). The
  engine path's rings (`snora::control` and the controls built on it) are 4 out (was 2). The meaning of `ring_offset` is unchanged:
  the distance of the ring's outer edge from the control. An application that builds its own `FocusTokens` should keep
  `ring_offset >= ring_width + 2`. **Visible changes beyond the ring itself:** a focused control's ring is 2 px further out, so
  the room a layout reserves around a control grows by 2 px, and a header menu's open dropdown is 2 px roomier on each side (the
  inset that keeps its items' rings from being clipped follows the offset; the pick-list's dropdown the same). Unfocused
  frames are otherwise identical to what they were.
- **The side bar's focus ring is visible on its active item, and sits 2 px off every item.** The ring of the rail's active item was
  chosen against the item's own highlight, but it is drawn outside the item, on the rail, so it was a black stroke on a near-black
  rail (1.05:1 in Moonfly; 15 of the 22 stock themes were under 3:1) and white on white in the light design preset, where the focused
  and the unfocused frames could not be told apart: **a keyboard user could not see which item had focus when it was the active one,**
  on both paths (the three forms of the rail share the one item). Every rail item's ring is now chosen against the rail and
  held off the item by a band of the rail (2 px on every preset; since the entry below, the same band every control's ring has), so its
  one neighbour on each side is the rail and it clears 3:1 against it in all 22 stock themes and all six presets, active item or not.
  Reported by arama on 2026-11-19, from a capture on the Light preset (1.08:1).
  **The only visible change is the focused frame, and only on the rail:** unfocused frames are identical to what they were.
  (`focus_ring.rs` read the active item's ring against its highlight, a pairing the
  ring is not on, and passed; it now reads the rail and the band.)
- **The design side bar's tooltip form now follows `Tokens::targets.min` above 48 px, and the rail grows with its items.** The
  tooltip form (`SideBarLabels::Tooltip`, the icon-only rail) fixed its items' width at 48 px and the rail's at 64 px, so a
  minimum-target token above 48 (a touch size, 60 for example) raised the items' height and never their width: 48 x 60 px, where
  the other two forms gave 60 x 60. The accessibility guide's promise that the token raises **every** control's floor on the design
  path was therefore false for that one form (the 0.63 audit's A-049). An item is now never under the control floor (24 px,
  1.5 x its text, the token) in either direction, and the rail is as wide as its widest item plus its padding. **The unstyled path moves
  the same way where 1.5 x the host's text is above 48:** at a host text size of 40 its tooltip-form items were 48 x 60 and are now 60 x 60,
  in a 76 px rail. **Nothing moves for an
  application whose token is 48 or less:** the default rail is 64 px wide with 48 px items, and its frames are identical to what they
  were before the change, on both renderers.

## [0.67.0] — 2026-11-30

**Upgrading from 0.66:** read the [0.66 → 0.67 migration guide](docs/src/guides/migration-0.66-to-0.67.md).

> **In short:** **every toast and status notice carries a mark that says its kind by shape, not only by colour**
> (RFC-143, WCAG 1.4.1); **`chip::tag`**, a read-only tag (RFC-141); **`Icon` is `#[non_exhaustive]`**, because a
> feature turned on by another crate added a variant to it (RFC-142); a form control's label no longer runs past the
> window's edge; and the third audit of the book corrected 125 claims.
>
> **Code:** one break: a `match` on `Icon` needs a `_` arm. Additions: `chip::tag`, `AppLayout::toast_marks`,
> `Notice::mark`, and `ShortcutRoute`, `TargetRole` and `TextContrast` nameable through `snora`.
>
> **Appearance:** every default toast and every `Info`, `Success`, `Warning` and `Danger` notice gains a mark at its
> start edge; a toast is 360 px wide with it (340 without). A form control's long word now breaks inside the word.
>
> **Security:** no third-party crate changed since 0.66.0, and the advisory gate is clean, with the same accepted
> advisories. How snora is published was hardened (RFC-140): every GitHub Action is pinned by commit, and the release
> workflow refuses a tag the release key did not sign.

### Added

- **`ShortcutRoute` and `TargetRole` are re-exported from `snora::keyboard`**, beside `Shortcuts`, `Digits`, `Escape`, `Platform` and
  `ShortcutAction`. `Shortcuts::routes()` returns `ShortcutRoute`s, and each carries a `TargetRole`, but neither could be named
  through `snora` (only through `snora_core`, which an application that depends on `snora` alone does not have). Additive; a doc-test
  on the module names both.
- **`TextContrast` is re-exported from `snora::design`**, beside `Palette`. It is the type of `Palette`'s public field `text_contrast`,
  and the palette's own documentation tells an application to write `palette.text_contrast = TextContrast::Aa`, which could not be
  written through `snora` (only through `snora_design`). Found by the new guard that every type in a public signature is
  nameable through `snora`. Additive; a doc-test on `snora::design` names it.
- **`snora::design::chip::tag(tokens, label)`: a read-only tag** (RFC-141). A label that is **information, not a control**:
  a file's type, a result's status, a category. **It is not a Tab stop, takes no press, and has no hover or pressed
  state**, and it is **drawn at full contrast** (its label held at the palette's `text_contrast`, its boundary at 3:1), as an
  unselected chip at rest, in the same height and padding as `filter`, so a row of tags and chips lines up. It never looks
  selected. The book's advice for a read-only tag, `chip::filter(.., None)`, drew a *disabled* chip: its label measured **1.52
  to 1.97:1** against its own fill, under the text floor that exempts a disabled control. A tag is the primitive for that.
  - It takes no `direction` (a single label has nothing to order) and is on the design path only.
  - **It does not grow to `targets.min`**: the minimum target is for what the pointer must hit, so in a design that raises
    it a filter chip is taller than a tag beside it.
  - `snora_style::chip::tag(tokens)` is its container style, derived from `unselected(tokens, Status::Active)`.
- **`AppLayout::toast_marks(bool)` and `Notice::mark(bool)`** (RFC-143): the two switches for the marks below, **on by
  default**. They are for one case only: an application that already supplies its own non-colour channel for a toast's
  intent or a notice's tone (an icon of its own, say), so that it does not show two. Off, a toast is exactly the toast
  of 0.66 (340 px wide, no mark), and a notice is its 0.66 self.

### Changed

- **Breaking: `snora::Icon` is `#[non_exhaustive]`** (RFC-142). **What breaks:** a `match` on an `Icon` that has no `_` arm no longer
  compiles (E0004). **Why:** `Icon::Lucide` and `Icon::Svg` exist only under the features `lucide-icons` and `svg-icons`, and Cargo
  unifies features across the dependency graph, so *another crate* turning on `snora/svg-icons` added a variant to your enum and broke
  a match you had not touched (RFC-139's class of failure, in the type system). **The fix is one line:** add `_ => ...` to the match;
  it stays correct whichever features the graph turns on. `snora-widgets` has the same arm in both of its renderers, drawing nothing
  (never an `unreachable!`, which would take the window down), and a test, `tests/icon_variants.rs`, fails if any variant reaches it.
  A `compile_fail` doctest on `Icon` keeps the attribute from being removed.
- **Every toast and every status notice now carries a mark that says what kind of message it is, by shape** (RFC-143,
  WCAG 1.4.1, Use of Colour, Level A). A toast's intent and a notice's tone were said by colour alone: a reader who cannot
  tell the colours apart could not tell an error from a success. **A visible change on every default toast and every
  `Info`, `Success`, `Warning` and `Danger` notice.** It reverses RFC-093's "no cue" ruling: the owner ruled on 2026-11-27 that snora
  serves older and visually impaired people as a standard feature, and on 2026-11-28 that the mark is on by default.
  - **The marks** (each its own outline, so that the five survive blur; filled means *attention*, hollow means *calm*):

    | Intent / tone | Mark |
    |---|---|
    | `Error` (`Danger`) | a filled disc with a bar cut out |
    | `Warning` | a filled rounded square with a "!" cut out |
    | `Info` | a ring with an "i" |
    | `Success` | a ring with a filled disc in its middle |
    | `Debug` (toasts only) | a small dot |

    `Neutral` and `Accent` notices say no status, so they have no mark.
  - **Drawn by snora, needing no font:** rounded rectangles, so a Cargo feature or a missing font cannot take a mark
    away (an uncovered glyph draws nothing at all, which would have made the toast colour-alone again). Drawn in the
    text colour of the toast's own `(fill, text)` pair, or the notice's text colour on its surface, so the mark holds
    at least 3:1 wherever the text does.
  - **A mark is information, not a control:** no Tab stop, no press.
  - **It is 1 em of the text it sits with, at the start edge,** and so on the right under right-to-left, with the
    text and the close mark mirrored around it. **It is level with the first line** (the title's, or a notice's
    body's when it has no title), not the middle of the block, so on a message that wraps it stays beside the title.
  - **A toast with its mark is 360 px wide** (it was 340: the 20 px is the mark and its gap), so its message keeps the
    288 px column it always had. With `toast_marks(false)` it is 340 px.
  - **A notice's text has less room by the mark and its gap** (a body line and 8 px at the stock tokens), because a
    notice takes its width from its parent. `Notice::mark(false)` gives the room back.

### Fixed

- **A form control's label breaks inside a word when the word cannot fit,** rather than spilling past the control and being cut at the
  window's edge (RFC-105's rule, now on the form controls too). The checkbox, the toggle, the radio group and the select wrapped their
  label with iced's default, which breaks between words and never inside one, so a word wider than the room (a long word in a narrow
  window, a path, an identifier) was drawn past the control's own focus target and cut by the window: on both paths and both renderers, in
  windows of 100 to 150 px (by control) and narrower, for a 108-character label. The accessibility
  guide's promise that caller text "wraps and is never clipped" now holds for them. A line still breaks between words wherever it can; only a
  word that does not fit on a line of its own is broken.
  **A horizontal radio group's limit changes with it** (0.66's "an option that alone is wider than the room is laid out as the column lays it
  out"): that option is still laid out as the column lays it out, and its label now wraps inside a word instead of being cut.
- **`responsive_body`'s two unit tests run in CI** (they are the check for RFC-051's right-to-left bug in that example, and no CI command ran
  them). No change to any crate.

## [0.66.0] — 2026-11-27

**Upgrading from 0.65:** read the [0.65 → 0.66 migration guide](docs/src/guides/migration-0.65-to-0.66.md).

> **In short:** **`keeps_focus(id)`** keeps focus on a control that shows or hides others after it, such as a
> disclosure or a tree node (RFC-137). **A radio group can be laid out in a row** (`.horizontal(true)`,
> RFC-138). **The marks snora draws itself no longer break when `lucide-icons` is on and its font is not
> loaded** (RFC-139), and focus no longer lands on a control nobody pressed.
>
> **Code:** additions only; nothing breaks.
>
> **Appearance:** unchanged, except under `lucide-icons` with its font loaded: the toast's ×, a notice's dismiss,
> a chip's remove, the checkbox's tick and the select's chevron become "×", "✓" and "▾", and those controls
> narrow by a few pixels.
>
> **Security:** none. No third-party dependency changed since 0.65.0, and the advisory gate is clean, with the
> same accepted advisories.

### Added

- **`keeps_focus(id)` on `snora::Control`** (RFC-137), for a control that stays where it is when
  pressed and shows or hides others after it: a disclosure ("Advanced settings"), a tree node, a
  "show details" row. Built by `snora::control` and `snora::design::control` alike.
  - **The fix.** After a press from the keyboard such a control used to leave **nothing**
    focused whenever the press changed how many controls followed it (RFC-120: position and
    count cannot tell a disclosure, which stays, from a replacement, which goes), so the next
    Tab started at the top of the window. Declared with `keeps_focus(id)`, focus stays on it.
  - **It is found by `id`,** wherever it now is in Tab order, so controls added or removed before it
    do not matter; name the item (a node's path), not its row number. It is `.id(id)` plus the
    declaration, so `focus(id)` reaches it too.
  - **Misuse is safe.** If no target has the id after the rebuild (the control went away after all),
    or two have it, nothing is focused: never the neighbour that moved into the place.
  - **Unchanged:** an undeclared press, a click (it focuses nothing; Tab carries on from the clicked
    control, RFC-121), and the application's own focus (a focus task, a click into a text input),
    which still wins.
  - Nothing breaks: a control that does not call it behaves as in 0.65.0.

- **`horizontal(bool)` on the radio group** (RFC-138), on `snora::radio_group` and `snora::design::radio_group`:
  `.horizontal(true)` lays the options out in a row, as iced's separate radios could be, for two or three
  short options ("View as: List, Grid") that would sit on one line.
  - **The column stays the default.** `horizontal(false)`, or no call, is today's group, pixel for pixel. The
    argument is a `bool` like `disabled(bool)`, so a responsive layout can pass its own condition.
  - **The row always wraps**, at the room the group has: a line breaks between options, in logical order, and the
    options sit at the start edge of each line. Under right-to-left each line is mirrored. The lines stack at
    the column's pitch. There is no setting to turn wrapping off.
  - **The space between options is twice the space between a mark and its label** (16 px with the stock
    tokens), on both paths, so a label never reads as belonging to the next option. It follows the token set's
    own `sm`, so the rule holds for any tokens.
  - **The keys are unchanged**: one Tab stop; ↓ and → move to the next option and ↑ and ← to the previous one,
    with ← → following the screen. In a wrapped row ↓ is "next", not "the option below".
  - **One limit, shared with the column:** an option that alone is wider than the room is laid out as the column
    lays it out (it is not wrapped inside, and it can reach the window's edge).

### Changed

- **The five marks snora draws itself are the same in every build, so turning on `lucide-icons` no longer changes
  them** (RFC-139): the toast's close mark, the design notice's dismiss mark, the design chip's remove mark, the
  checkbox's tick and the select's chevron. They are "×", "✓" and "▾" in the text's own font, which is what they
  already were with the feature off.
  - **A visible change for an application that loads `LUCIDE_FONT_BYTES`:** its five marks change from Lucide's
    `X`, check and chevron to the text glyphs, and the controls around them change size by a few pixels (a notice's
    dismiss control was 34.0 px wide with the font loaded and is 28.0, a select up to 8 px narrower), because the
    layout no longer follows the font.
  - **`lucide-icons` now means what its name says:** it adds the Lucide set for the application's own icons
    (`Icon::Lucide`, `snora::lucide`), and nothing else. A Cargo feature can be turned on by any crate in the
    dependency graph, so it may only make an API available; it never changes how something snora already draws
    looks or behaves.

### Fixed

- **Turning on `lucide-icons` no longer breaks the marks snora draws itself** (RFC-139). With the feature on and
  `LUCIDE_FONT_BYTES` not loaded (the state of an application that never asked for Lucide, because another crate in its
  graph enabled the feature), the toast's close mark, the notice's dismiss mark and the chip's remove mark drew a
  missing-glyph box, **a checked checkbox drew a "1" and the select's arrow a "3"**, and each of those controls was laid
  out at a different size. snora never loads the font, and no page said an application must. All five marks now draw
  the text glyph in every build.

- **A press that also changes how many controls come *before* the pressed one no longer hands focus to
  a stranger** (RFC-137 review). iced keeps a control's state by its place in the tree, which is not its
  place in Tab order, so after such a rebuild the focus the pressed control's state carried could sit
  on another control, and one more Enter pressed it. The tracker now recognises that focus by a flag the
  press leaves on the state itself, not by a Tab index, so it is the tracker's to move. It affects
  RFC-120's removal path as well as `keeps_focus` (measured on a chip's ×): in a page whose
  toolbar grows in the same press, focus used to land on a control that was never pressed; it now goes
  to the neighbour, or to nothing where snora cannot tell. When the press leaves the count unchanged
  (it removes as many controls before as it adds), focus goes back to the old place only if the pressed
  control's own state is still there, and otherwise nowhere. A control replaced by one of the same kind
  in the same place (Play becomes Pause) gives its focus to the replacement.

## [0.65.0] — 2026-11-18

**Upgrading from 0.64:** read the [0.64 → 0.65 migration guide](docs/src/guides/migration-0.64-to-0.65.md).

> **In short:** **a checkbox, a toggle, a radio group, a select and a slider that the keyboard can
> reach** (RFC-134), on both paths: `snora::{checkbox, toggler, radio_group, select, slider}` and
> `snora::design::…`. iced 0.14's own form controls cannot be reached by the keyboard. Each is one
> snora control, with iced's shape and `direction` last.
>
> **Code:** additions only; nothing breaks.
>
> **Appearance:** unchanged for everything that existed in 0.64.
>
> **Security:** none. No dependency changed since 0.64.0, and the advisory gate is clean, with the
> same accepted advisories.

### Added

- **Five form controls the keyboard can reach (RFC-134): a checkbox, a toggle, a radio group, a
  select and a slider.** iced 0.14's `checkbox`, `toggler`, `radio`, `pick_list` and `slider`
  register no focus target (Tab cannot land on them and no key does anything to them; a slider
  takes ↑ ↓ only while the pointer is over it), so snora draws its own. Each is **one** `Control`
  around its own marks: Tab lands on it once, the focus ring shows, Enter and Space press it
  (never a chord, once per press), a disabled one is no stop, the target is at least 24 px, and a
  click and a key publish the same message. On both paths: `snora::checkbox`, `snora::toggler`,
  `snora::radio_group`, `snora::select` and `snora::slider` (coloured by the host's iced theme),
  and `snora::design::…` the same five, which take the tokens first. Every constructor takes the
  `LayoutDirection` last, as every widget with a reading order does since 0.64.

  | Control | Keys |
  |---|---|
  | `checkbox(is_checked, direction).label(..).on_toggle(Fn(bool) -> Message)` | Enter or Space toggles |
  | `toggler(is_toggled, direction)` (the same builder) | Enter or Space flips it |
  | `radio_group(options, selected, on_select, direction)` | **one stop for the group**; ↑ ↓ ← → move **and select**, wrapping; ← → follow the screen. A click on the option already selected, and Space or Enter, publish nothing |
  | `select(options, selected, on_select, direction).opened(open).on_open_change(..)` | Enter, Space or ↓ opens; inside, ↓ ↑ Home End, Enter chooses, Escape closes, and focus returns to the trigger |
  | `slider(range, value, on_change, direction).step(..)` | ← → ↑ ↓ one step, Page Up and Page Down ten, Home and End the ends; ← → follow the screen. The step is a hundredth of the range unless set |

  Without a handler a checkbox or a toggle is disabled, as iced's is (`on_toggle_maybe(None)`); the
  radio group, the slider and the select have `.disabled(bool)` or take their handler as the
  select's `on_open_change`. A held arrow keeps moving; a held press presses once.

  **The select is open when the application says so**, as a header menu is, and inside
  `snora::render` it gets its ↓ ↑ Home End, its cover over the page and its click-outside; outside the
  engine it gets Tab, Enter, Space and Escape. With two selects, map the one `on_close_menus`
  message to "close whichever is open". Choosing an item publishes `on_select(item)` and nothing
  else: close the list there.

  A click on the slider means the value whose thumb is at that point, snapped to the step; a drag
  follows the pointer outside the bar and the window and ends with the release, wherever it is, or
  when the window loses focus. Slider values are `f32`.

  **Not in this release:** validation, form layout, a key handler for an application's own
  `snora::control`, and a select with its own cover outside the engine. The keyboard guide's
  workaround stays the route for an iced control snora does not replace.

  With the `lucide-icons` feature the tick and the select's chevron are lucide's `Check` and
  `ChevronDown`, so the application loads the lucide font as it already does for lucide icons;
  without it they are the text glyphs `✓` and `▾`.

## [0.64.0] — 2026-11-17

**Upgrading from 0.63:** read the [0.63 → 0.64 migration guide](docs/src/guides/migration-0.63-to-0.64.md).

> **In short:** a breaking release, on purpose, so adopters migrate once. The F6 types deprecated in
> 0.61 are removed. **Every snora widget with a reading order now takes the direction**, so under
> right-to-left the removable chip, the notice, the progress bar (its fill too), the footer and a
> menu (the context menu included) mirror, and snora's own text aligns to the start edge. Every
> left-to-right frame is unchanged.
>
> **Code:** **breaking.** `next_zone`, `FocusZone` and `ZonePresence` are removed; use `focus_zone`.
> Eight functions and `Notice::new` take a required `direction` as their last argument; pass
> `LayoutDirection::Ltr` where you have none. `Shortcuts::routes()` takes no argument.
>
> **Appearance:** unchanged under left-to-right. Under right-to-left the widgets above mirror:
> retake those screenshot baselines.
>
> **Security:** none. No dependency changed since 0.63.0, and the advisory gate is clean, with the
> same accepted advisories.

### Changed

- **Breaking: every snora widget that has a reading order now takes the direction (RFC-133).** Eight
  functions and one builder take a required `direction: snora::LayoutDirection` as their **last**
  argument, and lay out from the start edge (the left under LTR, the right under RTL). Pass the
  direction you already pass to `AppLayout::direction`:

  | Was | Now |
  |---|---|
  | `design::chip::removable(t, label, selected, on_toggle, on_remove)` | `… , on_remove, direction)` |
  | `design::chip::removable_with_tooltip(t, label, selected, on_toggle, on_remove, tip)` | `… , tip, direction)` |
  | `design::progress::row(t, label, value, tone)` | `… , tone, direction)` |
  | `design::progress::card(t, label, value, tone)` | `… , tone, direction)` |
  | `widget::app_footer(content)` | `app_footer(content, direction)` |
  | `design::widget::app_footer(t, content)` | `app_footer(t, content, direction)` |
  | `widget::render_menu(menu, &on_action, is_active)` | `… , is_active, direction)` |
  | `design::notice::Notice::new(t, tone, body)` | `Notice::new(t, tone, body, direction)` |

  A call that has no direction of its own passes `LayoutDirection::Ltr`, which draws exactly what it
  drew before: every left-to-right frame of the eight is unchanged (756 frames).
- **`Shortcuts::routes()` takes no argument.** Its `direction` was ignored since 0.63 (RFC-132);
  delete it.
- **The progress bar is drawn by snora, not by iced's `progress_bar`,** because iced's has no
  direction and always fills from the left. Under left-to-right it is pixel-identical to iced's (every
  preset, tone and value, `five_widgets_mirrored.rs`); the fill is a ratio in ten-thousandths of the
  track, under 0.1 px off at any width up to 10,000 px.

### Removed

- **`snora::focus::next_zone`, `FocusZone` and `ZonePresence`**, deprecated since 0.61.0 (RFC-126).
  They only returned a zone, from a zone your application held, and could not move focus. Replace the
  call with `focus_zone`, and delete the field and the presence helper you kept for it:

  ```rust,ignore
  if let Some(cycle) = snora::keyboard::cycle_zones(key, modifiers) {
      return snora::keyboard::focus_zone(cycle);
  }
  ```

  `Cycle`, `cycle_zones` and `focus_zone` are unchanged. See the
  [0.60 → 0.61 migration guide](docs/src/guides/migration-0.60-to-0.61.md#1-f6-moves-focus-rfc-126).

### Fixed

- **Under right-to-left, eight more things are mirrored (RFC-133).** The removable chip puts its
  label first and the × after it; a notice has its accent bar at the start edge and its controls at
  the end; a progress bar fills from the right and its label starts there; both footers put their
  content at the start edge; and a bare `render_menu` puts the icon at the start of the label and
  keeps its trigger and items at the start edge of the menu. **The engine's context menu is a `render_menu`,** so under
  RTL its items now sit at the menu's right edge. **Retake RTL screenshot baselines** of each of
  these.
- **Snora's own text aligns to the start edge of its cell (RFC-133 R-4).** Twenty-five text runs in
  four widgets stayed at the left of a mirrored cell under RTL: the notice's title and body, the
  progress label, the footer's content, and the toast's title and message. A new test reads where
  the ink sits in every text run of the text sweep.

## [0.63.0] — 2026-11-16

**Upgrading from 0.62:** read the [0.62 → 0.63 migration guide](docs/src/guides/migration-0.62-to-0.63.md).

> **In short:** 0.63 is the release of a second audit, of every visual guarantee in the book.
> **Right-to-left layouts are mirrored for real**: the header is a mirror image, Tab follows reading
> order, and a direction change keeps focus. **Every word snora draws on the design path holds its
> palette's contrast level, and every non-text element 3:1, measured on the drawn pixels.** That fixes
> an inactive tab on `light_aaa`, a progress track that was invisible on the high-contrast presets,
> a `Debug` toast, a long menu's scrollbar and a raised card's border.
>
> **Code:** one compile-time break: `row_dir` and `row_dir_three` return a `LogicalRow`. Code that
> names `Row` or calls `wrap`, `clip` or `extend` on the result must change. New:
> `snora::design::style::tab`. Under RTL, Tab and `Ctrl+Tab` now go start to end.
>
> **Appearance:** **changed.** RTL headers, breadcrumbs, toasts and icon rows; an inactive tab on
> `light_aaa`; a progress bar's outline, a `Debug` toast's outline (both paths), a long menu's
> scrollbar, and a raised card's border on `light` and `light_aaa`. Retake those screenshot baselines.
>
> **Security:** none. No dependency changed since 0.62.0, and the advisory gate is clean, with the
> same accepted advisories.

### Added

- **`snora::direction::LogicalRow` (RFC-132).** What `row_dir` and `row_dir_three` return now: a row
  whose children are in **reading order** under both directions and are placed from the start edge
  (left under LTR, right under RTL). It offers `push`, `spacing`, `align_y`, `width`, `height` and
  `padding`, and `Into<Element>`. `snora_interaction::MirroredRow` is the layout widget under it (that
  crate's own item; not for applications).
- **`snora_style::tab::{active, inactive}`, also at `snora::design::style::tab` (RFC-131).** The
  design path's tab style functions, `fn(&Tokens, button::Status) -> button::Style`, beside
  `style::chip`. They were the design path's use of `snora-widgets`' private `tab_button_style`, which
  takes an `iced::Theme` and so could not know a palette's text level; they moved to the crate that
  holds the style functions, as the chips' did (RFC-129). Use them to style your own tab button as a
  snora tab. The unstyled path keeps its theme-based function.

### Changed

- **`row_dir` and `row_dir_three` return a `LogicalRow`, not an `iced::widget::Row`, and under RTL
  they no longer reverse their children (RFC-132).** The children stay in the order you gave them
  in the widget tree and only their positions mirror, so **a change of direction keeps every
  widget's state in your row (focus, a scroll offset, a text cursor)** and **Tab visits your row
  start to end under both directions**, which is right to left on screen under RTL. Before, an RTL
  row's tree was the reverse of the LTR one: Tab ran left to right on screen, and a flip lost the
  state. **Compile-time break:** code that names `Row` for the result, or calls a `Row` method other
  than `push`, `spacing`, `align_y`, `width`, `height` and `padding` on it (`wrap`, `clip`,
  `extend`, ...), no longer compiles; those have no mirrored meaning, and one that half-worked under
  RTL would fail silently. Pass the result on as an element, or build the row you need with
  `LogicalRow::new(direction).push(..)`.
- **Tab goes in reading order under RTL, in snora's own widgets (RFC-132).** It went left to right
  on screen: the header's end control came before its menus, the tab bar ran from the last declared
  tab to the first, the breadcrumb from the current page up to the root, and the body came before
  the sidebar. Now each goes first-declared to last, the sidebar before the body, the header's
  menus before its end controls, as under LTR (F6 already did). **`Ctrl+Tab` follows it:** under RTL
  it moves to the next declared tab, which is to the **left** on screen (it moved right), and
  `Ctrl+Shift+Tab` the other way. `Ctrl+1` to `Ctrl+9` and `Alt+↑` are unchanged. No API changes;
  `Shortcuts::routes` still takes a direction, which no route uses now.

### Fixed

- **Four things snora draws fell under 3:1 against what they sit on (RFC-135).** WCAG 1.4.11 asks 3:1 of
  the parts of a control a reader needs to see it, and a new sweep (`nontext_sweep.rs`) measures every
  non-text element on the drawn pixels, in every preset, on every neutral surface, in each state, in both
  directions: 3,324 cells. Glyphs (every icon, the `×` of a chip, a notice and a toast, the breadcrumb's
  separator) were all at 3.12:1 or more. Four boundaries were not:
  - **The progress bar's track** read 1.00 to 1.11:1 against what it sits on, and exactly 1.00 on both
    high-contrast presets, where `surface` *is* the page: the unfilled part of a bar was invisible.
    **It has a 1 px outline now, in the `border` role.** (A darker track was the other way; it takes every
    tone's bar under 3:1 against it on `light` and `dark`, where today's is 3.12 and up. The outline leaves
    the bar's contrast as it was.) **Retake the screenshot baselines of a progress bar or card.**
  - **A `Debug` toast** read 1.00 to 1.20:1 against the page (its fill is a neutral surface). **It has a 1 px
    outline now**: the `border` role on the design path, the page's text colour on the theme path. Its fill
    is unchanged. The other four intents (5.02:1 and up) need none: every intent has a 1 px border and
    theirs is their own fill's colour, so a toast still varies by intent through colour alone (RFC-093's
    channel register). **Retake the baselines of a `Debug` toast.**
  - **The menu's scrollbar** (a menu taller than the window) read 1.8:1 on `light`, down to 1.02 on
    `high_contrast_dark`: iced's default thumb. **The thumb holds 3:1 against its track and the page now,**
    on both paths, by moving iced's own colour toward the text by the smallest step that does (at rest,
    hovered and dragged). Only snora's own scrollable; an application's takes its iced theme's style.
    **Retake the baselines of a long menu.**
  - **`card::raised`'s border** read 2.75:1 against the page under its own drop shadow on `light` and
    `light_aaa` (the shadow darkens the page by 6% at the edge). **It is firmed 7% toward the text there,**
    and is exactly the `border` role on the other four presets. (A weaker shadow, alpha 0.12 to 0.037, was
    the other way; it takes the shadow nearly away.) The sidebar's and a chip's tooltip bodies are raised
    cards too and take the same border. The dialog, which casts no shadow, keeps the plain role.
    **Retake the baselines of a raised card on `light` and `light_aaa`.**
  Nothing that passed moves: a table of 2,268 colours every passing subject drew before, asserted again.
  What is **not** a gap is listed in the test with its reason, so nobody "fixes" it: the dialog's and
  the sheet's border (their fill against the dimmed page is 3.23:1 or more, and is the boundary a reader
  sees), a hover or press tint (WCAG does not ask it; the label and a ΔE76 of 3 carry the state), the drop
  shadow (decorative), and a tooltip's border over coloured content.
- **An inactive tab's label read under `light_aaa`'s text level (RFC-131).** It was drawn as a 30%
  mix of the text colour and the page, a colour no palette declares, and the 0.62 sweep did not draw
  tabs. Measured on the pixels it reads **6.60:1 on the page and on `surface_raised`, and 6.10:1 on
  `surface`, against `light_aaa`'s 7** (24 cells: rest and pressed, the tabs and their icons). It is
  now the first mix, from 30% toward the page down to the text itself, that holds the palette's level
  on all three neutral surfaces: **26% on `light_aaa`** (7.01:1 on `surface`). **Nothing that held
  its level moves:** `light` (which holds 4.5 with the same colours), `dark`, `dark_aaa` and both
  high-contrast presets draw exactly what they drew, to the float. The active tab is told apart by
  its underline, held at 3:1; the muted label is a secondary cue, kept only as far as the level
  allows. **If you keep screenshot baselines, retake those with an inactive tab on `light_aaa`.**
  A new sweep (`text_sweep.rs`) draws every text snora draws on the design path, 4,758 cells (33
  scenes, six presets, three neutral surfaces, rest, hovered and pressed, both directions), and fails
  under a word's level or a glyph's 3:1. It found that the tab was the only word under; the
  breadcrumb's separator, which also reads under the level, is a glyph and holds 3:1 (3.12 and up).
- **Under RTL the header was not a mirror image (RFC-132).** `app_header` swapped its two blocks
  and nothing inside them: the end controls sat **beside the title**, and the menus stayed to the
  title's right. It is the left-to-right header reflected now, in every variant: the title at the right
  edge, the menus after it to the left, the end controls at the left edge. This is a change of
  appearance: **retake RTL screenshot baselines of a header.**
- **Under RTL the breadcrumb started at the left edge, and the toast's close mark, the icon in a tab
  and the icon in a menu trigger or item did not mirror (RFC-132).** The trail was reversed and
  still started at the left; a toast kept its text at the left and its `×` at the right; an icon sat
  left of its label. Each is mirrored now: the trail starts at the right edge, the `×` is at the end
  edge of its toast, the icon is at the start edge of its label. **Retake RTL baselines of a
  breadcrumb, a toast, a tab with an icon and an open menu.**
- **A change of direction lost keyboard focus and every scroll offset in the skeleton (RFC-132).**
  The skeleton reordered its children per direction, and iced keeps a widget's state by its place in
  the tree, so after a flip nothing was focused and a scrolled body went back to the top. Nothing
  moves in the tree now. **Measured:** focus on each of four controls, either way, was `[n]` and
  became `[]`; a body scrolled to 200 became 0. Both are kept.
- **A test now pins the breadcrumb separator's flip (RFC-132 R-4):** `›` under LTR and `‹` under
  RTL. It flipped already, and nothing guarded it.
- **Still not mirrored: five widgets that take no direction (RFC-133, for 0.64.0).** The notice,
  the removable chip, the progress bar (its fill and its label), the footer's content and a bare
  `render_menu` draw left to right under RTL. The progress bar's fill runs left to right in both
  directions.

## [0.62.0] — 2026-11-14

**Upgrading from 0.61:** read the [0.61 → 0.62 migration guide](docs/src/guides/migration-0.61-to-0.62.md).

> **In short:** 0.62 is the release of an audit of every keyboard and overlay claim in the book
> (508 claims, 15 false). **A sheet on the right now has the width you asked for** (since 0.4 it
> had the width of the space beside it). F6 after a click counts from where you clicked. Every
> button, chip and link label, and a notice's action, holds its preset's contrast level, hovered
> and pressed included, and `Ctrl+Enter` reaches your application while a snora control has focus.
>
> **Code:** **nothing breaks at compile time.** New: `Palette::text_contrast` (`TextContrast`) and
> `snora::design::style::chip`. A chord with Ctrl, Alt or the logo key no longer presses a focused
> control; if you relied on that, bind plain Enter. If you picked the opposite size for a
> right-hand sheet to get the look you wanted, change it back.
>
> **Appearance:** **changed.** A right-hand sheet's width; a notice's action label (the accent, in
> every tone); 17 hovered or pressed button, chip and link colours, most on `light_aaa` and
> `dark_aaa`. Retake those screenshot baselines.
>
> **Security:** one advisory, not reachable through snora: RUSTSEC-2026-0486 (`rustix` 1.1.4), the
> lockfile moves to 1.1.6. Run `cargo update -p rustix@1.1.4` in yours. The accepted advisories are
> unchanged.

*Corrected 2026-11-15, from the 0.63 audit: the lead said "every text snora draws holds its
preset's contrast level". It held for the labels 0.62's sweep draws: buttons, chips, links and a
notice's action. An inactive tab label reads 6.58:1 on `light_aaa`, under its 7:1, and tab labels,
crumbs, sidebar names, menu items, tooltips and toasts were not measured (RFC-131).*

### Added

- **`Palette::text_contrast` and `TextContrast` (RFC-129).** The level of contrast a palette holds
  its text to: `TextContrast::Aa` (4.5:1) or `TextContrast::Aaa` (7:1), with `TextContrast::ratio()`.
  `light` and `dark` are `Aa`; `light_aaa`, `dark_aaa` and both high-contrast presets are `Aaa`. It is
  the level snora aims every hovered and pressed label at, **not a certificate of the resting
  colours**: changing `accent` on `light_aaa` leaves `Aaa`, and lowering it is an explicit act
  (`palette.text_contrast = TextContrast::Aa`). It lives on the palette so that
  `tokens.palette = Tokens::light_aaa().palette` brings the level with the colours. There is no
  `Default`: a palette starts from a preset. `Palette` is `#[non_exhaustive]`, so reading and
  assigning the field is all that changes for you.
- **`snora_style::chip::{selected, unselected}`, also at `snora::design::style::chip` (RFC-129).**
  The chips' two style functions, `fn(&Tokens, button::Status) -> button::Style`, beside
  `snora_style::button::*`. They were private to `snora-widgets` and moved to the crate that holds
  the style functions (RFC-055); `design::chip::filter` and `removable` draw with them, so nothing
  about a chip changes but what the Fixed entry below lists. Use them to style your own button as a
  chip.

### Changed

- **A focused control presses on Enter or Space only when Ctrl, Alt and the logo key are not held
  (RFC-130).** It used to press on those keys whatever else was held, and to capture the key: with a
  snora button focused, an application's `Ctrl+Enter` ("send") published the button's message
  instead, and never reached its `keyboard::listen()` or snora's shortcuts. A chord with Ctrl, Alt
  or the logo key is now not a press and is not captured, so it arrives as it does when nothing is
  focused. **Shift does not count:** `Shift+Enter` and `Shift+Space` still press. A held key still
  presses once. **If you relied on Ctrl+Enter pressing a focused control, bind the action to plain
  Enter.**
- **A notice's action is drawn as a ghost action, in the accent colour, for every tone
  (RFC-128).** Its label used to take the notice's tone colour, which is not a text colour: on
  `Neutral` it read 3.12:1 on `light` and `light_aaa` and 3.50:1 on `dark` and `dark_aaa`, under the
  4.5:1 that text needs, and on `light_aaa` the `Success`, `Warning` and `Danger` labels read 6.51:1
  and `dark_aaa`'s `Danger` 6.54:1, under the 7:1 those presets promise for text. The tone still
  shows in the notice's bar and border. **If you keep screenshot baselines, retake those of notices
  with an action:** the label is now the accent in every tone. No API changes. A new test draws
  every notice action, button and chip label at rest on every neutral surface, in every preset, and
  fails under the preset's floor (the hovered and pressed states are RFC-129's).

### Fixed

- **A hovered or pressed label could fall under its preset's contrast level, and one chip state
  drew nothing (RFC-129).** Every variant shifted its fill or label the same way on every preset
  (lighten when hovered, darken when pressed), so on a preset where that moves toward the other
  colour the label lost contrast, and only the resting pair was ever checked. Measured on each
  neutral surface (`background`, `surface`, `surface_raised`), **17 groups of a preset, a variant and
  a state** are fixed. A state now keeps the shift it has always made where that holds the
  preset's level (nothing that held it moves), and takes the first of a fixed list of other shifts
  where it does not, and always differs from rest by a visible step (ΔE76 of at least 3). The
  cells that change:
  - `light`: `secondary` hovered (4.47:1 against 4.5, on `surface`): the label is now darker, 6.71.
  - `dark`: `secondary` and `ghost` pressed (3.73): the label is now lighter, 5.24.
  - `light_aaa`: hovered `primary`, `secondary`, `ghost` and `danger` (6.23, 5.07, 6.21, 5.90 against
    7); pressed `secondary` and `ghost` (6.84); pressed unselected chip (6.75).
  - `dark_aaa`: pressed `secondary`, `ghost` and `danger` (4.53, 4.53, 5.93); hovered `ghost`
    (6.09); pressed selected chip (5.96).
  - `high_contrast_dark`: the unselected chip, hovered and pressed. It drew **exactly** like rest
    (its `surface` is black and the chip darkened it), so nothing showed it was hovered or pressed.
    Its contrast stays above 7:1 (14.71 to 15.33).
  `button::link` is drawn with `ghost`'s colours, so its label and underline move with `ghost`
  (hovered on `light_aaa`: 6.21 → 7.08).
  A `secondary` button draws its border in the label's colour, so its border moves with the label
  and stays above 3:1 in every state. **If you keep screenshot baselines, retake those with a
  hovered or pressed button or chip on the presets above.** A new test draws every button, chip and
  notice action in every state on every neutral surface and fails under the preset's level or under
  the visible step. The `high_contrast_*` presets' other states were already at 7:1.
- **A sheet on the right had the spacer's width, not the width you asked for.** A sheet whose edge
  is on the right (`SheetEdge::End` under left-to-right, `SheetEdge::Start` under right-to-left)
  has been laid out with the width of the empty space beside it since 0.4.0. So `OneThird` drew
  two thirds of the window and `TwoThirds` drew one third; `Half` hid it, and `Pixels(…)`, the
  top and the bottom were right. It is fixed: **a right-side sheet now has the width you asked
  for.** If you chose `TwoThirds` to get a third of the window on the right, or `OneThird` to get
  two thirds, you compensated for the bug; change the size back to the one you meant. A sheet on
  the left, at the top or at the bottom is unchanged. (Found by the 0.62 audit.)
- **F6 after a click counted from no zone.** With nothing focused, F6 and Shift+F6 went to the
  first (or last) zone with a control, even right after a click on a control in another zone,
  though Tab carries on from that click (RFC-121). F6 now counts from the zone of the control
  last clicked, as Tab does: click in the sidebar, press F6, and focus goes to the body. A press
  anywhere that is not a control, or a move of focus by F6, ends the starting point as it does
  for Tab. (Found by the 0.62 audit.)

### Security

- **RUSTSEC-2026-0486 (`rustix` 1.1.4, unsound): the lockfile moves to `rustix` 1.1.6.** The
  advisory is in `rustix::fs`'s extended-attribute functions (`getxattr`, `listxattr` and their
  `l`/`f` forms). **It is not reachable through snora:** none of the 14 crates in snora's graph
  that depend on `rustix` 1.x calls them (checked in their sources at the cut). It reaches the
  graph through iced's platform layer (`async-io`, `polling`, `wayland-*`, `x11rb`, `zbus`…). A
  library's lockfile is not published, so **your own lockfile keeps 1.1.4 until you run
  `cargo update -p rustix@1.1.4`**, which clears the advisory from your audit.

## [0.61.0] — 2026-11-12

**Upgrading from 0.60:** read the [0.60 → 0.61 migration guide](docs/src/guides/migration-0.60-to-0.61.md).

> **In short:** F6 and Shift+F6 now move focus between the frame's zones (header, sidebar,
> body, footer), from wherever focus is. Before 0.61 the documented pattern moved no focus at
> all. A snora control can be given an id, so an application can choose where focus starts,
> for example on a dialog's "Cancel".
>
> **Code:** **nothing breaks.** `next_zone`, `FocusZone` and `ZonePresence` are deprecated (they
> warn, still work, and are removed in 0.64.0). Replace them with `snora::keyboard::focus_zone`.
>
> **Appearance:** unchanged.
>
> **Security:** none. No dependency changed since 0.60.0; the advisory gate is clean, with the
> same accepted advisories.

### Added

- **`.id()` on `snora::control` and `snora::design::control` (RFC-127).** An application can
  now choose where focus starts: give a control a `widget::Id` and return iced's own
  `iced::widget::operation::focus(id)` (`is_focused(id)` reports it). The book had said to do
  this, and a snora control could not take an id. A control focused this way behaves as one
  reached by Tab: its ring is drawn, Enter and Space press it, and Tab carries on from it. The
  task can come from the same `update` that opens a dialog. An id that no reachable control has,
  and so a control under a dialog, a sheet or a menu's backdrop, focuses nothing and leaves
  nothing focused. No snora-specific focus API is added.
- **`snora::keyboard::focus_zone(cycle)` (RFC-126).** F6 and Shift+F6 now move focus. Route the
  key as you route Tab, in two lines and with no state of your own:
  `if let Some(cycle) = snora::keyboard::cycle_zones(key, modifiers) { return
  snora::keyboard::focus_zone(cycle); }`. Focus goes to the first control of the next (or
  previous) zone of the frame (header, sidebar, body, footer, wrapping, in logical order under
  RTL too), counted from the zone that holds focus when the key is pressed. A zone with no
  control that can take focus is skipped; with focus in no zone (nothing focused, a toast, an
  inline context menu) F6 goes to the first zone and Shift+F6 to the last. **F6 lands only on a
  zone's own controls, never inside an open menu**; an open header dropdown belongs to its
  trigger's zone, so F6 from one of its items moves on. Under a dialog or sheet, a menu with its
  backdrop, or an open header dropdown with a close message, F6 does nothing. It never presses
  anything; held, it keeps moving, one zone per repeat, as Tab does.

### Deprecated

- **`snora::focus::next_zone`, `FocusZone` and `ZonePresence` (RFC-126), removed in 0.64.0.**
  Use `snora::keyboard::focus_zone`. `next_zone` only returned a zone: it could not move focus,
  it counted from a zone your application held (so it was wrong after a Tab or a click), it
  ignored an open menu, and it stopped on a zone with nothing to focus. `Cycle` and
  `cycle_zones` stay: they are the binding.

### Fixed

- **F6 zone navigation moved no focus (RFC-126).** Following the book, F6 changed a variable and
  focus stayed where it was; an application could not write the move, because a snora control
  had no id to name. It also counted from a stale zone, ignored a covering menu, and stopped on
  zones with nothing to focus. All four are fixed by `focus_zone`.

## [0.60.0] — 2026-11-11

**Upgrading from 0.59:** read the [0.59 → 0.60 migration guide](docs/src/guides/migration-0.59-to-0.60.md).

> **In short:** ↓ ↑ Home and End work inside snora's menus, and a covered page gets no
> pointer. Under a dialog, a sheet, or a menu with its backdrop, the page shows no hover
> and does not scroll, and **a wheel over a dialog's dim no longer closes the dialog**,
> which it did once per wheel event.
>
> **Code:** **one breaking change:** `snora::keyboard::dismiss_on_escape` (deprecated since
> 0.57) is removed. Use `AppLayout::escape`. No `#[deprecated]` item remains.
>
> **Appearance:** changes on the default path: a page under a dialog, a sheet, or a menu
> with its backdrop shows no hover and no hand cursor. Colours and presets are unchanged.
>
> **Security:** none. No dependency changed since 0.59.0; the advisory gate is clean, with
> the same accepted advisories.

### Added

- **Arrow keys, Home and End in snora's menus (RFC-123).** In an open header menu or context
  menu, ↓ and ↑ move focus between the items and wrap at both ends, and Home and End go to the
  first and the last. With nothing focused, ↓ starts at the first item and ↑ at the last (opening
  a menu still moves no focus). They are answered only while focus is on an item, on the menu's
  trigger or nowhere, so a text field, a page control or a toast's close control keeps its keys;
  an answered key is captured; Shift, Ctrl and Alt with an arrow are left alone; a menu under a
  dialog stays silent. No wiring: an application that renders through `snora::render` has them,
  as it has Escape. `render_menu` placed outside `snora::render` still gets Tab, Enter and Space
  only.

### Changed

- **A page under a dialog, a sheet, or a menu with its backdrop shows no hover, no pointer
  shape and no tooltip (RFC-125).** One rule for every cover: *a covered layer gets no
  pointer.* Whatever the keyboard cannot reach (RFC-119), the pointer cannot reach either.
  It was already so under an open header dropdown (0.59); it is now so under a dialog, a
  sheet, a context menu and an application's `header_menu` with its backdrop, where the page
  showed hover and the hand cursor, promising a click the cover would not let through. A
  slider dragged when a dialog opens no longer moves while covered, and the release still
  ends the drag. Toasts are never covered, and window events and redraws still reach a
  covered layer, so an animation beneath keeps running.

### Removed

The one item deprecated in 0.57.0 (RFC-116 R-2), whose note said "removed in 0.60.0".
**The rule:** a deprecated item is removed in the third minor after the one that
deprecated it.

- **`snora::keyboard::dismiss_on_escape`** (deprecated since 0.57.0). Use
  `AppLayout::escape(Escape { modal, menu })`, which answers Escape on the overlay's own
  layer with named fields. An overlay of your own, outside `AppLayout`, needs a three-line
  `match` on `Key::Named(Named::Escape)`. No `#[deprecated]` item remains in snora.

### Fixed

- **A wheel scroll over a dialog's or a sheet's dim closed it, once per wheel event
  (RFC-125).** The dim published `on_close_modals` on a wheel, so a two-finger swipe that
  strayed off a long dialog closed it, with whatever the reader had typed, and a swipe's many
  events published many close messages. A wheel over the dim, or a menu's backdrop, now
  publishes nothing, scrolls nothing beneath and is captured. A wheel over the dialog's own
  card still scrolls the card.
- **A wheel over a context menu's or an application `header_menu`'s backdrop scrolled the
  page beneath it.** It no longer does.

[Unreleased]: https://github.com/nabbisen/snora/compare/0.69.0...HEAD
[0.69.0]: https://github.com/nabbisen/snora/compare/0.68.0...0.69.0
[0.68.0]: https://github.com/nabbisen/snora/compare/0.67.0...0.68.0
[0.67.0]: https://github.com/nabbisen/snora/compare/0.66.0...0.67.0
[0.66.0]: https://github.com/nabbisen/snora/compare/0.65.0...0.66.0
[0.65.0]: https://github.com/nabbisen/snora/compare/0.64.0...0.65.0
[0.64.0]: https://github.com/nabbisen/snora/compare/0.63.0...0.64.0
[0.63.0]: https://github.com/nabbisen/snora/compare/0.62.0...0.63.0
[0.62.0]: https://github.com/nabbisen/snora/compare/0.61.0...0.62.0
[0.61.0]: https://github.com/nabbisen/snora/compare/0.60.0...0.61.0
[0.60.0]: https://github.com/nabbisen/snora/compare/0.59.0...0.60.0
