# Migration 0.72 → 0.73

> **A break only if your code still names the toast relay**, deprecated in 0.70 and removed now, as announced (§1).
> **Disabled form controls look different:** the checkbox, toggle, radio group, select and slider are no longer faded,
> and say "unavailable" with a slash (§2). Screenshots of them change. New: **a build that draws in software only** is
> supported (§3). One correction to what we told you about 0.74 (§5).

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| `on_toast_attention`, `ToastAttention`, `snora::toast::subscription`, `Holds`, `Toast::with_created_at` or `Toast::is_expired` | Removed: code that names them does not compile (§1) | Delete them, as §1 says |
| A disabled checkbox, toggle, radio group, select or slider | Drawn legibly with a slash, not faded; the pointer over it is `NotAllowed` (§2) | Update screenshot tests of disabled controls |
| `snora_style::form::row` with a disabled control | Its label is no longer faded (§2) | Nothing |
| A build without a GPU renderer | Supported, and checked by CI (§3) | See §3 if you want one |
| A size or padding you set by hand on the design path, with a text scale | Its rustdoc now says it does not follow the scale (§4) | Multiply it by the factor, as §4 says |
| iced's `text_input`, `combo_box`, `text_editor` or `pick_list`, used directly | Nothing now; **not changed in 0.74 either** (§5) | Re-check, as §5 says |
| `snora-interaction` directly | Three items deprecated (§6) | See §6 |
| Anything else | Nothing | Nothing |

## 1. The toast relay is removed

Deprecated in 0.70, when the toast stack began to keep each toast's time itself (RFC-148), and removed now, in the
third minor after, as its deprecation note said. Since 0.70 they did nothing that was needed, so most calls are deleted:

| Removed | Do |
|---|---|
| `AppLayout::on_toast_attention`, the method and the public field | Delete the call |
| `ToastAttention` | Delete the message arm that took it |
| `snora::toast::subscription` | Delete it from your `subscription`, with its tick message |
| `snora::toast::Holds`, `Holds::attend`, `Holds::sweep` | Delete the value and the calls; remove a toast on its `on_dismiss` |
| `Toast::with_created_at` | Delete the call: the stack keeps each toast's time from when it is first shown. Your own code that reads `Toast::created_at` can assign that public field |
| `Toast::is_expired` | Test your `update` on the toast's `on_dismiss` message instead. `Toast::created_at` stays; snora does not read it |

[Migration 0.69 → 0.70](migration-0.69-to-0.70.md) has the lines before and after.

## 2. A disabled form control can be read

In 0.72 and earlier, a disabled checkbox, toggle, select or slider was faded to about 45 %, and could fall under the
contrast a reader needs. Now (RFC-150):

- **No fade.** No accent; a label of at least 4.5:1; marks and fills of at least 3:1, read from the drawn pixels.
- **Filled means on, empty means off, the slash means unavailable.** An empty box or ring has the slash across it; a
  filled one has the slash cut out of its fill (no tick, no dot). A toggle's knob stays whole, with the slash in the end
  it is not at. The slash replaces a select's chevron, and sits on a slider's thumb.
- **Nothing moves:** the size, the label and its wrapping are the same as when enabled.
- **The 0.71 radio look is replaced:** a chosen option that cannot be chosen is a filled disc with the slash cut out.
- **The pointer over a disabled control of the five,** and over a radio option that cannot be chosen, is `NotAllowed`
  (it was none). Nothing else about them changes.

**Re-check:** screenshot tests that include a disabled control of these five. See
[Form controls](keyboard.md#form-controls).

Disabled buttons, chips and text inputs are still faded in 0.73. They change in 0.74 (RFC-151).

## 3. Drawing in software only

With `default-features = false` on `snora`, and iced's `tiny-skia` without `wgpu`, no graphics driver can stop your
application from starting. CI checks that this build resolves with no `wgpu` and links; its drawing is tested on
`tiny-skia` by every drawn test. See
[Drawing in software only](../reference/feature-flags.md#drawing-in-software-only-a-build-with-no-gpu-renderer-073).

## 4. A size you set by hand does not follow the text scale

Nothing changed in the code; the rustdoc of `Tokens::with_text_scale` and `TextScale` now says it plainly. snora's own
controls, and text sized from the tokens (`snora::design::style::text::*_size(&tokens)`), follow the scale. **A size or
padding you set by hand does not:** multiply it by `tokens.text_scale().factor()` (a 12 px caption of your own is 18 px
at 150 %). For a control you draw yourself, scale its padding too, or its text grows while its target stays the same
size (WCAG 2.5.8).

## 5. Correction: what 0.74 changes for text inputs

**What we said:** the 0.72 letter, the ROADMAP and this book said that disabled buttons, chips and text inputs would be
legible from 0.74.

**What holds:** buttons and chips, yes. **Text inputs, through snora's own text input, new in 0.74,** which draws a
3:1 edge, a readable hint and a legible disabled value with no styling. **iced's `text_input`, `combo_box`,
`text_editor` and `pick_list`, used directly, are not changed:** snora's theme hands iced colors, not styles, and the
colors that would fix them break other widgets (RFC-151, Unit 0).

**Re-check if you acted on it:** if you were waiting for 0.74 to make one of iced's inputs legible, it will not. Give
it the style in [What iced's own styles draw](../design/theme.md#what-iceds-own-styles-draw) now, or move to snora's
text input in 0.74.

## 6. If you depend on `snora-interaction`

It is for snora's own crates. If you use it all the same: **`ToastReport`, `ToastStack::report` and
`Control::on_focus_change` are deprecated in 0.73.0 and removed in 0.76.0.** Only the toast relay used them. They
work as before until then. `snora::Control` is not affected. If you need a control's focus messages, tell us.
