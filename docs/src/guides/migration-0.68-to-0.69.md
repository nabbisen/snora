# Migration 0.68 → 0.69

> **No code change is required.** Four things behave differently: **focus that moves without the pointer
> now scrolls into view,** **the toast stack changed where the toasts do not all fit the window,**
> **the two high-contrast presets draw no shadow under a raised card or tooltip,** and **`Tokens::presets()`
> lists eight presets, not six** (the soft pair is new). snora's tick, chevron and × come from its own font, and
> a tab keeps focus after it switches the view (§6).
>
> **If your application began as a copy of an example, read §7:** three examples held no toast, seven routed no
> Tab, and eleven used a button no key could press.

## Who is affected

| You use… | What changes | Do |
|---|---|---|
| More toasts than the window holds (seven one-line toasts at 600 px) | The newest that fit whole are shown; the older ones wait (§1) | Re-check screenshots of a full stack |
| `on_toast_attention` with `Holds::attend` | A stack just built releases holds that never were; `Holds::attend` changes nothing for them | Nothing |
| `on_toast_attention` with your own bookkeeping | The same releases reach your handler | Ignore a release you hold nothing for (§2) |
| `snora_interaction::Keyed` directly | Deprecated | It is not meant for applications |
| Controls inside a `scrollable` | Focus moved without the pointer scrolls them into view (§3) | Delete any scrolling of your own that did this; re-check screenshot tests |
| A `text_input` or `text_editor` whose id is made anew in `view` | Focused, it is pulled back into view after each message (§3) | Make the id once, in your state |
| An `on_scroll` handler that takes every call as the reader's | It also hears snora's scroll (§3) | Check what it does then |
| A test that runs `traverse`'s or `focus_zone`'s task by hand | The task has a second action, a redraw (§3) | Skip it |
| `Tokens::presets()` and a test that expects six, or loops over it | It lists eight: `soft_light` and `soft_dark` are appended (§4) | Update the count, or filter by name |
| A raised card or tooltip in `high_contrast_light` or `high_contrast_dark` | No shadow is drawn; the border separates it (§5) | Re-check screenshots; `tokens.elevation.shadow_alpha = 0.12` keeps it |
| A checkbox, a `select` or a removable chip | The tick, the chevron and the × are drawn from snora's own font (§6); the × and the chevron are about 3 px wider | Re-check screenshots; nothing to change |
| A tab, a side bar item or a header menu title that switches the view | It keeps focus after the switch, whatever the page gained or lost (§6) | Nothing |
| An application that began as a copy of an example | The examples changed: toast holds, Tab, `snora::control` (§7) | Add the same lines |
| `Tokens { .. }` built field by field | `Tokens` gains `elevation` (it is `#[non_exhaustive]`, so this already needed `..`) | Nothing |
| Anything else | Nothing | Nothing |

## 1. A stack that does not fit

Until 0.68 the toasts past the window's height were squeezed to nothing, and their × could still take
focus. At the bottom positions the newest were the ones squeezed. From 0.69 the stack shows the newest
that fit whole; the rest are not drawn, take no click and no focus, and come back as shown ones are
closed. **A waiting toast's time runs, as a squeezed toast's did:** use `persistent()` for anything the
reader must not miss (every error is persistent by default). See [When the stack does not fit](../getting-started/04-toasts.md#when-the-stack-does-not-fit).

Toasts also keep their state when a menu or a modal opens or closes: focus on a toast stays there.

## 2. Releases from a stack just built

**A stack just built reports, once, `FocusLost` and `PointerLeft` for every toast the reader is not
on.** That is your application's first frame, or a `view` that wraps `snora::render` differently from
the last one. It fixes a toast held for ever after such a rebuild.

So **a release can arrive for a hold that never was.** `Holds::attend` now changes nothing for one;
until 0.68 a `PointerLeft` or `FocusLost` with no hold before it restarted the toast's countdown. Your
own bookkeeping should ignore it too.

0.70 is planned to move the countdown into the stack (RFC-148), and to deprecate this wiring.

## 3. Focus is scrolled into view

**Focus that moves without the pointer is scrolled into view,** with nothing to call, your own
`focus(id)` included. A pointer press never scrolls. Closing a dialog or a menu shows the control
focus returns to, even if the reader had scrolled away. See
[Focus is scrolled into view](focus.md#focus-is-scrolled-into-view), with its limits.

**Make an input's id once, in your state, not in `view`.** snora tells one `text_input` or `text_editor`
from another by its id, so an id made anew on every `view` makes the focused input another one each
time, and it is pulled back into view after each message.

`traverse` and `focus_zone` now return a task of two actions: the focus operation, then a redraw.

## 4. The soft presets, and choosing an appearance

`Tokens::soft_light()` and `Tokens::soft_dark()` are new, and **`Tokens::presets()` lists eight** (the two are
appended, so the first six keep their positions). Body text is held between 4.5:1 and 13:1 on all three surfaces. No
standard sets a ceiling; 13:1 is snora's, chosen so that Soft is clearly softer than Standard (16.4 to 17.8:1).

To let the reader choose, store an `Appearance { scheme, contrast }` (`Scheme::Light`/`Dark`, `ContrastLevel`
`Soft`/`Standard`/`Enhanced`/`High`) and call `Appearance::tokens()`. The starter's Settings tab is the recipe: two
`snora::design::radio_group`s, `Appearance` in state, and `.theme(|app| snora::design::theme(&app.tokens))`. Its labels
are yours to write. **Name a preset with its constructor; choose one with `Appearance`.**

`design::theme` now holds a derived tier to the body text's contrast: the six earlier presets are unchanged; in `soft_dark`
three `strong` tiers are held (iced's radio dot read 13.17:1 against the text's 11.73). What iced's own styles draw, and
the three that stay low (`text::secondary`, a placeholder, a disabled input's value), is in
[the theme page](../design/theme.md#what-iceds-own-styles-draw).

The breadcrumb separator is now held at 3:1 on every surface, from a share of 0.5 upward: the six earlier presets keep
0.5 and draw what they drew; `soft_light` takes 0.57.

`Palette::check()` is new, for an application that builds its own palette: it returns a `PaletteReport` naming each pair
under its floor and each color that is not opaque or is out of range.

## 5. High contrast draws no shadow

A blurred shadow is neither a border nor a flat fill, so `high_contrast_light` and `high_contrast_dark` now separate a
raised card or a tooltip from the page by its border alone (the new `Tokens::elevation.shadow_alpha` is 0.0 there, 0.12 in
the other six). **Re-check screenshots of those two presets.** To keep the shadow, set `tokens.elevation.shadow_alpha =
0.12`.

## 6. Marks and focus snora keeps

**The checkbox tick, the select chevron and the × are drawn from snora's own font** (RFC-145), loaded by snora, not
from the machine's. They are there on a machine with no font for "✓", "▾" or "×", where before nothing was drawn. At
default sizes the ×'s and the chevron's boxes are about 3 px wider than before. Tests and selectors still find the old
characters. Windows, macOS and the web are untested.

**A tab or side bar item keeps focus after it switches the view, and a header menu's title gets it back when its menu
closes,** whatever the page gained or lost. Before, if the new view had another number of controls, nothing was focused
and the next Tab started again at the header. If the press changes the bar itself, focus stays on the item with the same
name in its place, or nowhere.

## 7. If your application began as a copy of an example

The examples were wrong in three ways, and an application copied from one carries the same gaps:

- **Toast holds.** `starter`, `workbench` and `rtl` did not wire `on_toast_attention`, so no toast was held while it was
  read. Add the same lines they have now if you want toasts held in 0.69. 0.70 is planned to keep each hold in the
  stack itself and to deprecate these lines (RFC-148, as §2 says): an application that waits for 0.70 needs no lines.
- **Tab.** `rtl`, `breadcrumb`, `design_workbench`, `header_menu`, `multi_view`, `responsive` and `skeleton` did not
  route Tab and Shift+Tab, and iced binds no Tab of its own, so Tab reached none of their controls. Add the same arm and
  subscription (`snora::keyboard::traverse`). *(Only if you stop at 0.69 to 0.76. From 0.77 `render` answers Tab, and this
  wiring would move focus twice: see [0.76 → 0.77](migration-0.76-to-0.77.md).)*
- **Buttons.** `starter`, `tab`, `toast`, `workbench`, `breadcrumb`, `multi_view`, `rtl`, `dialog`, `sheet`,
  `context_menu` and `responsive_body` used iced's `button`, which takes no keyboard input: in `starter`, no key opened
  the dialog or added a toast. **Replace `button(…)` with `snora::control(…)`;** the builder is the same. The book's and
  the style modules' examples said the same, and are corrected.

The `context_menu` example now opens from the keyboard (Shift+F10 and the Menu key). snora binds neither key: copy the
example's lines if you want them.
