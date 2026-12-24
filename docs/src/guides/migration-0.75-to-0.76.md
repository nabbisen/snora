# Migration 0.75 → 0.76

> **No code change.** **What does not fit is no longer lost:** a dialog, a side bar and an inline menu scroll, and a header, a
> breadcrumb and a notice continue on a further line (§1). **A control with no visible size cannot be pressed** (§2): if one
> of your screens loses a Tab stop, that control was not drawn there before either.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| A dialog, a side bar or an inline menu that can be taller than its window | It scrolls (§1) | Nothing |
| A header, a breadcrumb or a notice that can be too wide | It is taller, and nothing in it is lost (§1) | Look at it in your narrowest window |
| Long names with no spaces: paths, addresses, file names | They are shown whole, on more lines (§1) | Look at places that count on one line |
| A row of your own with more controls than fit | The ones with no room are no longer Tab stops (§2) | Let the row wrap, or scroll it |
| A limited-height `scrollable` in a dialog, or a short header title, to avoid the faults the 0.75 guide named | It is no longer needed (§3) | Keep it or take it out |
| `snora-interaction` directly | Three deprecated items are removed (§4) | See §4 |
| Anything else | What fits looks the same | Nothing |

## 1. What does not fit is shown

**Before, it was a fault, and a dangerous one:** the last controls of a dialog, a side bar or a row that did not fit were
squeezed to nothing. They were not drawn, **yet Tab stopped on them and Enter pressed them** (RFC-159). A long name was cut with no
sign of it, and hid what came after it (RFC-158). Now:

- **A dialog, a side bar and a menu drawn by `render_menu` in a layer of its own scroll.** Tab brings the focused control into view.
  Page Up, Page Down, Home and End scroll a dialog; they scroll a side bar or an inline menu while focus is inside it.
- **A side bar shows its active item** when it first appears and when the active item changes, and at no other time.
- **A header and a breadcrumb continue on a further line.** A notice's buttons go below its message when a word would be broken beside
  them, or when the notice is then shorter.
- **A name breaks between words, and inside a word only when the word is wider than its line.** The content of a `snora::control` is
  yours, and is not changed.

**Re-check:** screenshot tests of narrow windows, large text or long names, and any layout that counts on a header being one line
tall. What fits is where it was.

**A toast is not among them:** one taller than the window is still cut
([Toasts](../getting-started/04-toasts.md#when-the-stack-does-not-fit)). *(Added 2026-12-24.)*

**A tab bar still does not scroll.** It wraps, so one with very many tabs can be taller than the window
([Accessibility](accessibility.md)).

## 2. A control with no visible size cannot be pressed

**A control or a `snora::text_input` that is laid out less than 1 px wide or high is not a Tab stop and cannot be pressed.** If it had
focus, it lets go of it, and Tab carries on from it. When there is room again, it is back.

**A debug build says so once for each such control,** by its id or its words. Give the row room, let it wrap, or put it in a
`scrollable`:

<!-- not compiled: a fragment -->
```rust,ignore
iced::widget::row(buttons).spacing(8).wrap().vertical_spacing(8)
```

A control that is only scrolled out of view is still a Tab stop.

## 3. If you worked around the faults named in the 0.75 guide

The accessibility guide told you to keep a header's title short, and to put a dialog's text in a `scrollable` of limited height with
its buttons outside it. **Neither is needed now.** The second is still good for a long text: it keeps the buttons in view while the
text scrolls.

## 4. If you depend on `snora-interaction`

It is for snora's own crates. **`ToastReport`, `ToastStack::report` and `Control::on_focus_change` are removed,** as announced in
0.73. Only the removed toast relay used them. If you need one of them, tell us what for.
