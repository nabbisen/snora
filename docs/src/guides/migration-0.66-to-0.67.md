# Migration 0.66 → 0.67

> **One compile-time break, one visible change, and a book corrected by an audit.**
> - **The break:** `Icon` is `#[non_exhaustive]` (RFC-142). A `match` on it needs a `_` arm.
> - **The visible change:** every toast, and every status notice, carries a mark that says its kind by shape, not
>   only by colour (RFC-143).
> - **Additions:** `chip::tag`, a read-only tag (RFC-141), and three types you can now name through `snora`.
> - **A fix:** a form control's label is no longer cut at the window's edge.
> - **The audit:** the third audit of the book read 37 pages and corrected 125 false claims. §6 says what to re-check.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| A `match` on `snora::Icon` | It no longer compiles without a `_` arm | Add `_ => …` (§1) |
| Toasts, or notices with `Info`, `Success`, `Warning` or `Danger` | Each carries a mark at its start edge, and a toast is 360 px wide | Nothing, or turn the mark off if you already show your own cue (§2) |
| The result-card recipe's read-only tags (`chip::filter(.., None)`) | They were disabled chips, at under 2:1 | Use `chip::tag` (§3) |
| `Shortcuts::routes()`, or `Palette::text_contrast` | The types are now nameable through `snora` | Nothing, or drop your `snora-core` dependency (§4) |
| A form control with a long label | A word too wide for the room now breaks instead of being cut | Nothing (§5) |
| Anything else | Nothing | Read §6 if you acted on the book |

## 1. `Icon` is `#[non_exhaustive]` (breaking)

`Icon::Lucide` and `Icon::Svg` exist only under their features, and Cargo unifies features across your dependency
graph. So **another crate turning on `snora/svg-icons` added a variant to your enum, and broke a match you had not
touched.** The fix is one line, and it stays correct whichever features your graph turns on:

```rust,ignore
match icon {
    Icon::Text(s) => draw_text(s),
    _ => draw_nothing(),   // a variant from a feature, now or later
}
```

## 2. A mark on every toast and status notice

A toast's intent and a notice's tone were shown by colour alone, so a reader who cannot tell the colours apart could
not tell an error from a success (WCAG 1.4.1). From 0.67 each carries a mark, drawn by snora from shapes, never from a
font:

| Intent (toast) | Tone (notice) | Mark |
|---|---|---|
| `Error` | `Danger` | a filled disc with a bar cut out |
| `Warning` | `Warning` | a filled rounded square with a "!" |
| `Info` | `Info` | a ring with an "i" |
| `Success` | `Success` | a ring with a filled centre |
| `Debug` | — | a small dot |

**Filled means "needs attention", hollow means "calm".** The mark sits at the start edge, level with the first line.

- **A toast is 360 px wide** with its mark (it was 340), so its message keeps the room it had. **A notice's text has
  less room** by the mark and its gap. **Re-check screenshot or layout tests** that cover a toast or a status notice.
- **If you already show your own non-colour cue,** turn the mark off so you do not show two:
  `AppLayout::new(body).toast_marks(false)` and `Notice::new(..).mark(false)`. A toast without its mark stays 340 px.

See [Accessibility § Intent and status](accessibility.md#intent-and-status-by-shape-as-well-as-colour-067).

## 3. `chip::tag`: a read-only tag

The result-card recipe used to make read-only tags from `chip::filter(tokens, label, true, None)`. **`None` disables a
chip**, and a disabled chip is drawn faded: those tags read at 1.5 to 2.0:1. Use the new tag:

```rust,ignore
row![chip::tag(&tokens, "PDF"), chip::tag(&tokens, "Shared")]
```

It is not a control: Tab does not stop on it, and a click does nothing. Its label is held at the preset's text level.
See [Chips](../design/chips.md).

## 4. Three types you can now name through `snora`

- `snora::keyboard::{ShortcutRoute, TargetRole}`, the types `Shortcuts::routes()` returns;
- `snora::design::TextContrast`, the type of `Palette::text_contrast`.

If you depended on `snora-core` or `snora-design` only to name them, you can drop that dependency.

## 5. A form control's label breaks inside a word when it must

A word wider than the room used to run past the control and be cut at the window's edge. Now it breaks inside the word
only when it cannot fit on a line of its own, as toasts and notices already did (RFC-105).

## 6. Re-check if you acted on what the book said

The audit corrected these, among its 125 corrections. Each page now carries a *Corrected 2026-11-2x* line where it changed.

| The book said | It is | Re-check |
|---|---|---|
| A clickable card is an `iced::widget::button` styled as a card | iced's button takes no keyboard input; use `snora::design::control` | A clickable card the keyboard cannot reach |
| Read-only tags are `chip::filter` with no handler | That is a disabled chip, at under 2:1 | Use `chip::tag` (§3) |
| The engine path's modal dim is 40 % | Both paths dim at 44 % | Screenshot tests that assumed 40 % |
| `icon_element` draws at 14 px | 1 em of the host's text (16 px at iced's default) | Layouts sized for 14 px icons |
| The default features are `["widgets"]` | `["widgets", "iced-default"]` | `default-features = false` setups (see the 0.53 → 0.54 guide) |
| Every pixel snora's tests read comes from tiny-skia | CI also renders on wgpu, with a parity check | Nothing, unless you relied on it |
| A new enum variant is always additive | Only on a `#[non_exhaustive]` enum | Exhaustive matches on snora's other enums |
| The consumer requirements register's statuses | Re-derived against 0.66, current status first | If you track it (REQ-004 now reads "partly") |

## What did not change

Everything else you draw, in both directions, to the pixel. **How snora is published changed** (every GitHub Action is
pinned by commit, and the release workflow verifies the tag's signature: RFC-140), but nothing in the crates you build.

## If you are jumping more than one minor

Read [0.63 → 0.64](migration-0.63-to-0.64.md) too: it is the other breaking release since 0.62.
