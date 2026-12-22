# Migration 0.73 → 0.74

> **A break if you call one of seven functions:** a control that can be disabled now takes the writing direction as its
> last argument (§1). **Disabled buttons, chips and controls can be read,** and buttons, chips and controls with words
> are wider in every state, enabled too (§2): screenshots and tight layouts change. New: **a text input of snora's own**
> (§3). Two corrections to what the book said (§4).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| `design::button::{primary, secondary, ghost, danger}_maybe`, `design::chip::filter`, `snora::control` or `snora::design::control` | A required last argument, the direction (§1) | Add it |
| Any design button or chip with words, or a `snora::control` | Wider by 44 px at 100 % text (§2) | Re-check tight layouts; update screenshots |
| A `snora::control` whose content is only an icon or a mark | Wider too, unless you say it is a mark (§2) | Add `.mark_alone()` |
| A disabled button, chip or control | Drawn legibly with a slash, not faded (§2) | Update screenshot tests of disabled controls |
| iced's `text_input`, used directly | Nothing changes; snora has its own now (§3) | Consider moving to it |
| A record that quotes our book on text wrapping, or on "no IPC" | The sentence was wider than the truth (§4) | Re-check, as §4 says |
| `snora-interaction` directly | `Control::on_key` is removed (§5) | See §5 |
| Anything else | Nothing | Nothing |

## 1. The direction is a required last argument

A disabled control draws a slash at the start of its content, and which edge that is depends on the writing direction.
So each constructor that can make a disabled control takes a `LayoutDirection`, as the form controls do, with no
default. Pass the one your `AppLayout` has:

| Before | After |
|---|---|
| `button::primary_maybe(&tokens, label, on_press)`, and `secondary_maybe`, `ghost_maybe`, `danger_maybe` | `button::primary_maybe(&tokens, label, on_press, direction)` |
| `chip::filter(&tokens, label, selected, on_toggle)` | `chip::filter(&tokens, label, selected, on_toggle, direction)` |
| `snora::control(content)` | `snora::control(content, direction)` |
| `snora::design::control(&tokens, content)` | `snora::design::control(&tokens, content, direction)` |

`primary`, `secondary`, `ghost`, `danger`, `link` and `chip::tag` are not changed: they are never disabled.
`chip::removable` and `chip::removable_with_tooltip` already took the direction.

## 2. A disabled button or chip can be read, and those with words are wider

In 0.73 and earlier, a disabled button or chip was faded to about 45 %. Now (RFC-151):

- **No fill** (a selected chip keeps a muted one: filled means on), a border edge (a ghost keeps none), **a label of at
  least 4.5:1, and a slash beside it** that says "unavailable" by shape. The pointer over one is `NotAllowed`.
- **Nothing moves when a control is enabled or disabled,** because the slash's room is kept on both sides of the words
  in every state. **So buttons, chips and controls with words are wider, enabled too: by 44 px at 100 % text, and 84 px
  at 200 %.**
- **A control that is only a mark** (an icon, a ×) needs no room beside it: say so with `.mark_alone()` on
  `snora::control` or `snora::design::control`. It keeps its size, and the slash lies across the mark.
- **A disabled `snora::control` with no `style` of yours** has this look too, derived from your iced theme. One with a
  `style` of yours draws what that style says.

**Re-check:** toolbars and rows that were nearly full, and screenshot tests that include a button, a chip or a control.

If a button is disabled because something is missing, consider keeping it enabled and naming what is missing when it is
pressed: see the recipe [Say what is missing](../design/recipes/say-whats-missing.md).

## 3. snora's own text input

`snora::text_input(value, direction)` and `snora::design::text_input(&tokens, value, direction)` show their state with no
styling: a 3:1 edge, a readable hint, the focus ring, and, disabled, a legible value and the slash.

```rust,ignore
// Before: iced's
iced::widget::text_input("Search", &self.query).on_input(Message::Query)
// After: snora's
snora::text_input(&self.query, direction)
    .hint("Search")
    .on_input(Message::Query)
```

- **The words start after the slash's room,** about 22 px at 100 % text and 42 px at 200 %. It is kept in every state, so
  nothing moves when the field is disabled.
- A field with no `on_input` is disabled, and inert: no Tab stop, nothing to select or copy.
- iced's `text_input`, `combo_box`, `text_editor` and `pick_list`, used directly, are not changed.

See [The text input](keyboard.md#the-text-input-from-074).

## 4. Re-check if you acted on it

| We said | What holds | Re-check |
|---|---|---|
| Caller text wraps and is never clipped (the accessibility guide) | Words wrap everywhere. **One word wider than its room** (a long path or address) is cut on `design::button`'s primary and ghost buttons, `chip::filter`, a tab label, a breadcrumb, a menu item, `snora::control` and the header's title | A conformance record that quotes the sentence, and labels made from paths, addresses or identifiers |
| snora has "no IPC" (the threat model's opening) | snora's **own code** has none. On Linux, iced's `linux-theme-detection`, which snora's default features turn on, reads the desktop's color scheme over D-Bus at start; the opt-in `system-appearance` reads the scheme and the contrast setting while your application runs | A security review that quotes "no IPC" |

**A known fault, fixed in 0.75:** since 0.69 the side bar, the tab bar and the header's menu titles take time that grows with
the square of their item count: about 10 ms to build 1,000 items, and 0.55 to 0.75 s for 10,000. At the sizes they are meant
for, it is not seen.
See the [performance envelope](../reference/performance-envelope.md).

## 5. If you depend on `snora-interaction`

It is for snora's own crates. If you use it all the same: **`Control::on_key`, deprecated in 0.71, is removed.** Use
`Control::answer_keys`: `Some(message)` there is `KeyAnswer::Publish(message)`, and `None` is `KeyAnswer::Ignore`.
