# Migration 0.67 → 0.68

> **No code change is required. Six defects are fixed, and the fixes move pixels you may have tests on.**
> - **The focus ring sits 2 px off every control,** so it can be seen on a filled control. Two token values changed.
> - **A dropdown with no room below opens above** instead of opening an empty list.
> - **A select's chevron and a removable chip's × keep their width** when the label is long.
> - **The labelled side bar's names, the radio group's options and the icon-only rail** reach the sizes the book promised.
> - **A saturated page color's control border** clears 1.5:1.
> - **The coverage work:** every keyboard, focus and overlay claim in the book now has a test, and the tests corrected
>   more than twenty sentences. §8 says what to re-check.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| Focus rings, or `FocusTokens::ring_offset` | The ring is 2 px further out; `ring_offset` is 4 or 5 in the presets (was 2) | Re-check focused screenshots; keep your own `ring_offset >= ring_width + 2` (§1) |
| A header menu or a select near the window's bottom | It opens above when it does not fit below and there is more room above | Nothing (§2) |
| A select or removable chip in a narrow space | The label wraps and the control grows; the chevron or × stays | Re-check layouts that assumed one line (§3) |
| A labelled side bar (the default) | A name keeps an inset from its highlight; a rail with a long name is wider | Re-check side bar screenshots (§4) |
| `radio_group` with `targets.min` above 24 | Each option reaches the floor | Re-check form layouts (§5) |
| The icon-only side bar with `targets.min` above 48 | Its items and rail grow with the token | Nothing (§5) |
| A theme from a custom, saturated page color | `Background.strong` may change | Nothing (§6) |
| Anything else | Nothing | Read §8 if you acted on the book |

## 1. The focus ring sits 2 px off every control

The ring was drawn flush with its control. On a filled control it then touched two colors, the page and the fill,
and no one color clears 3:1 against both: in the light preset a focused primary button's ring was the button's own
blue. **From 0.68 a 2 px band of the surface separates the ring from its control,** so the ring is chosen against
one color and is seen in every preset and stock theme.

- **Token values:** every preset's `FocusTokens::ring_offset` is its `ring_width` plus 2: **4** in `light`, `dark`,
  `light_aaa` and `dark_aaa`, **5** in the two high-contrast presets (all were 2). The engine path's rings are 4 out.
  Its meaning is unchanged: the distance of the ring's outer edge from the control.
- **If you build your own `FocusTokens`,** keep `ring_offset >= ring_width + 2`.
- **Visible beyond the ring:** a header menu's open dropdown, and the pick-list's, is 2 px roomier on each side and
  2 px lower. **Re-check screenshot tests of focused controls and open menus.** Unfocused frames are unchanged.
- **The side bar's active item** now shows its ring. It was chosen against the item's own highlight, and could not be
  seen on the rail (reported by arama).

## 2. A dropdown with no room below opens above

A select or header menu whose trigger sat on the window's bottom edge opened a list 0 px tall. The keyboard could walk
it, and nobody could see it. **The list opens below its trigger. If it does not fit below and there is more room
above, it opens above.** Either way it is no taller than the room on its side, and the rest scrolls. Every list that
opened normally opens where it did. See [Menus](menus.md).

## 3. A select's chevron and a removable chip's × keep their width

A label wider than its room took the chevron's or the ×'s width too, and the mark was not drawn (reported by aaai).
**Now the mark keeps its width, the label wraps, and the control grows taller.** A wrapped chip is a rounded rectangle
with the one-line pill's corner radius. At its natural width nothing changes. A control squeezed below the width of
its own mark is very tall rather than missing its mark.

## 4. A labelled side bar's name keeps an inset from its highlight

The active highlight ended at the longest name's own box, 1.5 to 2.5 px from its ink (reported by arama). **A name is
now never closer than half the rail's gap to its highlight's edge:** 8 px unstyled, 6 px at the design path's
default spacing.
- **A rail whose names fit its 48 px icon box does not change.**
- With a longer name, the rail is one inset wider beside the icons, and two beneath.
- A name that was within one inset of the rail's 240 px cap now wraps.

**Re-check side bar screenshots.**

## 5. Two controls now reach the minimum target size

- **Each `radio_group` option** is at least `max(24, 1.5 × its text, targets.min)` in both directions (reported by
  orbok). At the default token and text nothing moves. At 44, an option that was 30 px tall is 44.
- **The icon-only side bar** (`SideBarLabels::Tooltip`) follows a `targets.min` above 48: its items grow in both
  directions, and the rail with them. At 48 or below nothing moves.

<!-- The heading said "colour" until 0.72; the old anchor still works. -->
<a id="6-backgroundstrong-clears-151-for-every-page-colour"></a>

## 6. `Background.strong` clears 1.5:1 for every page color

The border iced draws between a control and its page fell under 1.5:1 when a custom palette's page was a saturated
red, magenta, violet or blue (198 of 28,800 sampled colors). No built-in preset or grey is affected. If your page is
one of those colors, the border changes to one that reads.

## 7. Three new items in `snora-interaction`, for snora's own crates

`MinTarget`, `YieldingRow` and `target_floor` are public so that `snora-widgets` can use them. **They are not for
applications:** use `snora`, as `snora-interaction`'s own documentation says.

## 8. Re-check if you acted on what the book said

Every keyboard, focus and overlay claim now has a test, and the tests corrected these sentences, among more than twenty. Each page
carries a *Corrected* line where it changed.

| The book said | It is | Re-check |
|---|---|---|
| A modal or menu leaves a text input's cursor where it was | Focus, text and scroll survive; the cursor comes back at the end of the text, because iced cannot report where it was | Flows where a reader edits mid-text and opens a menu |
| With `on_close_menus` unset, a menu's backdrop still renders | The backdrop is omitted, so the page beside the menu stays live | Menus you open without `on_close_menus` |
| `snora::control` follows "every rule above" | Tab, Enter and Space, the ring, the floor and covering all apply; the shortcuts still work while it has focus. Rule 1 is about snora's own shortcut targets | Nothing, unless you relied on rule 1 |
| The two render paths differ only in the dim and the dialog's card | The toast's sizes and colors differ too | Screenshot tests comparing the two paths |
| `paste` is absent from the Linux graph | It is absent from **snora's** graph; another crate can bring it into yours | Your own `cargo-deny` or `cargo audit` reasoning |
| `targets.min` raises every design-path control | Now true of the form controls and every radio option too (§5) | Nothing |
| Escape closes an overlay | With or without modifiers, as it always did | Nothing |

## What did not change

No public API was removed or changed. `cargo-semver-checks` against 0.67.0 found nothing, on all six crates. One
third-party crate moved: `pin-project-lite` 0.2.17 was yanked upstream, and snora's lockfile takes 0.2.19. Our
lockfile does not bind yours, so if your `cargo deny` or `cargo audit` reports the yank, run
`cargo update -p pin-project-lite`. Everything not named above draws as it did.

## If you are jumping more than one minor

Read [0.66 → 0.67](migration-0.66-to-0.67.md) too: it has the last compile-time break (`Icon` is
`#[non_exhaustive]`).
