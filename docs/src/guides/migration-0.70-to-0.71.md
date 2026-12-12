# Migration 0.70 → 0.71

> **No code change for an application that uses `snora`.** Four things look or behave differently without being asked:
> **a disabled radio group is legible** instead of dimmed (§1); **a focused slider or radio group keeps its keys** where
> they have nothing to do (§2); **a sheet grows** in an application whose text is larger than 16 px, and **a tab bar that
> does not fit wraps** (§3); and **a key press with Ctrl carries no text** (§4). New, when you ask for them: larger text
> and larger targets on the design path, and a radio option that cannot be chosen yet (§5). **One thing the rustdoc told
> you about `header_menu` was wrong: re-check it** (§6).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| `radio_group(..).disabled(true)` | Every option carries a slash, and its label is readable (§1) | Nothing. Update a screenshot test |
| A shortcut of your own on an arrow, Page Up, Page Down, Home or End, without a modifier | It no longer runs while a slider at its end, or a radio group with nowhere to go, has focus (§2) | Nothing. With a modifier it still runs |
| `default_text_size` above 16, with a sheet | The sheet is larger, in proportion (§3) | Look at your sheets once |
| A tab bar that was wider than its window | It wraps onto more rows. The last tabs were cut before (§3) | Nothing |
| A widget or `text_editor` `key_binding` that reads `text` from a Ctrl (Cmd) chord | `text` is now `None` (§4) | Read `key` and `modifiers` |
| `AppLayout::header_menu` set to an empty element to "opt in" | It covers the page while no menu is open, as before. **The rustdoc told you to** (§6) | Set it only while your own menu is open |
| Tokens whose numbers come from a file or a user | A bad number no longer crashes the draw (§7) | Nothing. Check the values yourself if they should look right |
| `snora-interaction` directly | `Control::on_key` is deprecated, and `MarkGlyph` is `#[non_exhaustive]` (§8) | Use `answer_keys`; add a `_` arm |
| Anything else | Nothing | Nothing |

## 1. A disabled radio group can be read

Its labels were dimmed to between 2.4 and 4.4:1. They are now at least 4.5:1, and every ring carries a slash, so
the state is told by shape. The selected option still shows that it is selected. **The other four disabled form
controls** (checkbox, toggle, select, slider) **are still dimmed, until 0.73.**

A group with no options is now a disabled one: it is no Tab stop.

**Re-check any screenshot test** that shows a disabled radio group. A group that is not disabled draws as before, to the
pixel.

## 2. A focused slider or radio group keeps its keys

| Key | Before | Now |
|---|---|---|
| → on a slider in the middle | moves it | the same |
| → on a slider at its end | **reached your shortcuts** | changes nothing, and goes nowhere |
| ↓ in a radio group whose only option is selected | published that option again | publishes nothing |
| Any of these with Shift, Ctrl, Alt or the logo key | yours | the same |

The same key no longer means two things depending on the slider's value. It also covers ← ↑ ↓, Page Up, Page Down, Home
and End on a slider.

**The pointer, too:** over a radio group the hand shows only on an option that a click would choose, and a slider shows
the grab hand instead of the pointing one.

## 3. Sheets grow with the text, and tab bars wrap

- **A `SheetSize` is the sheet's size at 16 px body text.** With larger body text the sheet grows in proportion, up to
  the window less one target: at `default_text_size` 18, by 12.5 %. At 16 or below nothing changes. A top or bottom
  sheet also grows to its content.
- **What still does not fit scrolls.** Page Up, Page Down, Home and End scroll it when nothing in the sheet uses them.
  Before, a button at the foot of a form sheet could be cut off by the window.
- **A tab bar that does not fit wraps,** from the right under right-to-left. One that fits is unchanged.

## 4. A chord types nothing

Under `render` and `design::render`, a key press with Ctrl (Cmd on macOS) and without Alt carries no `text`. On X11,
`Ctrl+1` in a focused text field typed "1" and did not change tab. Copy, cut, paste and select-all still work, and so
does AltGr. **If you read `KeyPress::text` in a `key_binding` closure,** or `text` in a widget of your own, read `key`
and `modifiers` for a chord.

## 5. New, when you ask

- **Larger text and larger targets, on the design path:** `Tokens::with_text_scale(TextScale::Percent150)`, in five
  steps to 200 %, and `tokens.targets.min = 44.0`. **Text you draw with no size, and iced's own widgets, do not
  follow:** size your text from the tokens. See [Text size and target size](../design/text-and-target-size.md), and the
  starter's Settings tab.
- **A radio option that cannot be chosen yet:** `radio_group(..).disabled_options([..])`. See the recipe
  [An option that cannot be chosen yet](../design/recipes/unavailable-option.md).
- **`snora::design::surfaces`** and **`snora::design::style::form`**. If you depended on `snora-design` or
  `snora-style` only for these, you need not any more.

## 6. Re-check if you acted on…

| What the docs said | What is true | Re-check |
|---|---|---|
| `AppLayout::header_menu()`'s rustdoc: setting any value, "typically an empty `Space`", opts into the click-outside backdrop | **Set while no menu is open, with `on_close_menus` set, it covers the page:** a click on the page closes a menu that is not there, and the page takes no focus | Set it only while your own menu is open. For `app_header`'s menus, `on_close_menus` alone is enough |
| The tokens page: compare a changed colour with one background by hand | `Palette::check()` (0.69) measures every pair the palette declares | If you changed a palette colour, run `check()` once |
| `ToastLifetime::Transient`'s rustdoc: counted from `created_at` | From 0.70 the stack counts from first showing, and pauses while the reader is on the toast | Anything that computed a toast's end from `created_at` |
| `snora::design::theme`'s rustdoc: it carries every colour role | It reads 11 of the 18. `text_muted`, `border`, `focus` and four others do not reach iced's own widgets | An iced widget you expected to follow one of those roles |

The other corrected sentences are in the [changelog](https://github.com/nabbisen/snora/blob/main/CHANGELOG.md). None asks
for a change.

## 7. A bad number in `Tokens` no longer crashes

In 0.70 and earlier a NaN or out-of-range colour channel, length or text size could panic the software renderer, and a
text size of 0 or below panicked or hung both. snora now draws every value. **That keeps the frame drawing; it does not make
a bad value look right.** `Palette::check` and `Color::is_valid` still tell you which value is bad.

## 8. If you depend on `snora-interaction`

It is for snora's own crates. If you use it all the same:

- `Control::on_key` is deprecated, and **removed in 0.74.0**. `Control::answer_keys` replaces it: return
  `KeyAnswer::Publish(m)` for `Some(m)`, and `KeyAnswer::Ignore` for `None`. `KeyAnswer::Capture` is the new answer:
  the key is the control's, and there is nothing to send.
- `MarkGlyph` is `#[non_exhaustive]` and has two more variants: match it with a `_` arm.

## 9. If your advisory gate names `owned_ttf_parser`

Version 0.25.1, which iced uses on Linux for window title bars, was yanked on 2026-12-11. It still builds from a lockfile
you have. **To move off it, update its parent:**

```sh
cargo update -p ab_glyph
```

`cargo update -p owned_ttf_parser`, which the gate suggests, takes 0.25.3 with the old `ab_glyph`, and that pair does not
compile. A new project resolves both and is not affected.

**Coming in 0.72:** `snora_interaction::Keyed`, deprecated in 0.69, is removed.
