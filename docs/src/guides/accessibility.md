# Accessibility

**snora provides layout-direction, visual and keyboard accessibility, by default. It provides no assistive-technology
support:** no accessibility tree, no AccessKit integration, and nothing a screen reader could read. iced 0.14 exposes no such
tree, and a layout framework cannot supply one on its own.

If you are auditing snora for a project, start here. Each entry says what is guaranteed; the details and the limits are on the
page it links to.

## What snora guarantees

| Area | What you get, with nothing to turn on | Details |
|---|---|---|
| **Direction** | Layout is described by `Edge::Start` and `Edge::End`, not "left" and "right", so one application serves both reading directions | [Direction and ABDD](direction.md) |
| **Keyboard** (WCAG 2.1.1) | Every control snora draws is reached by Tab and pressed by Enter and Space. Tab goes round, Escape closes what a click outside closes, and a menu answers its arrows | [Keyboard map](keyboard.md) |
| **Focus is visible** | A ring shows where focus is: at least 4.5:1 against the page and the neutral surfaces of a preset, at least 3:1 on the engine path (one exception, named in [Form controls](form-controls.md#your-own-content)) | [Form controls](form-controls.md) |
| **Focus is predictable** (WCAG 2.4.3) | It never lands on a control nobody chose. It comes back when a dialog closes, and is scrolled into view when it moves without the pointer | [Where focus goes](focus.md) |
| **Overlays** | With a dialog, a sheet or a menu open, the keyboard reaches only what the pointer can press | [Overlays](overlays.md) |
| **Contrast** (with `design`) | Every word at 4.5:1 or 7:1, and every non-text element at 3:1 | [below](#what-is-measured) |
| **State and status** | Never by color alone: a shape, a mark or an edge as well | [below](#state-by-more-than-color) |
| **Reading time** | A toast stays as long as it takes to read. Its time stops while the reader is on it, and an error stays until it is closed | [Toasts](../getting-started/04-toasts.md) |
| **Target size** (WCAG 2.5.8) | Every control is at least 24 px, and at least 1.5 × its text | [Text size and target size](../design/text-and-target-size.md) |
| **Names on the rail** | The side bar shows each item's name, not only on hover | [Built-in widgets](../reference/widgets.md) |

## What snora does not provide

- **No accessibility tree, roles or names.** Nothing is announced to a screen reader. The `iced::widget::Id`s on snora's
  surfaces are labels for tests and tools, not roles or names. snora's position, and why it will not build a substitute of its
  own, is in
  [Position on assistive technology](../contributing/semantic-accessibility.md#position-on-assistive-technology).
- **No keyboard access for iced's own controls.** iced 0.14's `button`, `checkbox`, `slider` and the rest are not focus
  targets. Use snora's ([Form controls](form-controls.md)).
- **No scrolling of your own `scrollable` from the keyboard.** iced 0.14's `scrollable` answers the wheel and the pointer, and no
  key. snora scrolls its own surfaces (a dialog, a sheet, the side bar, a menu, a toast) with Page Up, Page Down, Home and End, and
  Tab brings each **control** in any scroll area into view. **Text in a scroll area of yours, with no control near it, is out of
  the keyboard's reach,** and WCAG 2.1.1 is not met there. Until snora answers these keys for it, give the `scrollable` an `id`,
  route the keys from `iced::keyboard::listen()`, and scroll it with `iced::widget::operation::scroll_by`.
- **No first focus in a dialog.** Tab inside an open modal goes round through the modal and the toasts only, but where focus
  *starts* is your application's to set ([Overlays](overlays.md#where-focus-starts-in-a-dialog)).
- **WCAG 2.4.11 (focus not obscured) is not claimed in full.** A menu can still cover a focused control, and toasts stand aside
  from it with
  [three exceptions](../getting-started/04-toasts.md#a-toast-does-not-cover-what-the-keyboard-is-on).
- **A progress bar's tone is color only.** Its value is also printed as a percentage,
  which carries the meaning.

## If your application serves older readers

Nothing here is on by default, because each one costs space.

| Do this | snora then guarantees |
|---|---|
| **Set a larger text size:** `Tokens::with_text_scale` on the design path (five steps, 100 to 200 %), or `default_text_size` on the engine path, which is fixed at start-up | Targets, icons, names, tab labels and toasts grow with it. Text wraps, and what does not fit is kept in reach. [What larger text does](../design/text-and-target-size.md#what-larger-text-does-to-snoras-layout), with its limits |
| **Raise `tokens.targets.min`** (44, say) | Every design-path control is at least that, in both directions. [Target size](../design/text-and-target-size.md#target-size-targetsmin) |
| **Choose `Tokens::light_aaa()` / `dark_aaa()`**, or the high-contrast presets | Every declared text pair at 7:1 or more, hovered and pressed included |
| **Use `.persistent()`** for a toast that must be read | It stays until it is dismissed |
| **Use `design::button::link`** for anything that takes the reader somewhere | It is underlined under every line, so it does not depend on color |
| **Keep the labelled side bar,** which is the default | Nothing depends on hovering, which an unsteady hand cannot do |
| **[Follow the system's appearance](system-appearance.md)** | The scheme and the contrast the person chose once, in their system |

## What is measured

With the `design` feature, every built-in preset is held to WCAG AA. There are four families, and `Tokens::presets()` lists
them all:

- `light` and `dark` hold text at 4.5:1;
- `light_aaa` and `dark_aaa` hold every declared text pair at 7:1, with their parent's character
  ([AAA presets](../design/aaa-presets.md));
- `high_contrast_light` and `high_contrast_dark` are for maximum contrast: text at 8.38:1 or more, and borders at 21:1 against
  the page (19.80:1 on `high_contrast_dark`'s raised surface);
- `soft_light` and `soft_dark` hold text at 4.5:1, with body text under 13:1 against each surface: low glare, not low contrast
  ([Soft presets](../design/soft-presets.md)).

**The figures are read from drawn pixels,** not only from the declared colors. Every **word** snora draws on the design path
holds its palette's level at rest, hovered and pressed, on every neutral surface, in both directions. Every **non-text
element** a reader needs to see a control or its state holds **3:1**: an icon, the ×, the breadcrumb's separator, a border, a
track, a scrollbar.

- **A disabled control is held to the same levels,** though WCAG 1.4.3 exempts it: its label or value is at least 4.5:1 and its
  marks 3:1. A disabled `text_input` of iced's, used directly, is not.
- **Not held to 3:1, by design:** a hover or press tint (its label carries the state), a drop shadow, a tooltip's border over
  colored content, and a dialog's or sheet's border alone (their fill is the boundary).
- **Every threshold is a floor, never a ceiling.** If a decision in your own code depends on a snora color staying *below* some
  contrast value, that is not a guarantee snora makes
  ([API governance](../contributing/api-governance.md#permitted-without-reopening-the-gate)).

## State by more than color

WCAG 1.4.1 (Use of Color) is the reason. About one man in twelve cannot tell red from green, an ageing lens dims blue, and in
greyscale Success and Error can look alike.

Every state snora draws has a cue that is asserted by a test, and a new state without one does not compile
(`crates/snora-widgets/src/state_register.rs`):

| State | Cue |
|---|---|
| Active tab | a 2 px underline |
| Side bar's active item | a fill, at least 3:1 against the rail |
| Chip selected | a fill, at least 3:1 against unselected |
| A control that cannot be used | a slash beside the label, or in the mark ([Form controls](form-controls.md#when-a-control-cannot-be-used)) |
| Menu open | the dropdown |
| Breadcrumb ancestor | a 1 px underline; the current page is last, in plain text |

**One qualification, so that a record does not overclaim.** A selected chip's cue is a luminance difference, not a word or a
shape. If your conformance record needs one, put a mark in the chip's label (a ✓, for instance): snora does not add one.

### Intent and status marks

A toast's intent and a notice's status tone carry a mark that differs by shape. It sits at the start edge, level with the
first line, and mirrors under right-to-left.

| Intent (toast) | Tone (notice) | Mark | Outline and fill |
|---|---|---|---|
| `Error` | `Danger` | a disc with a bar cut out ("no entry") | circle, filled |
| `Warning` | `Warning` | a rounded square with a "!" cut out | square, filled |
| `Info` | `Info` | a ring with an "i" inside | circle, hollow |
| `Success` | `Success` | a ring with a filled centre | circle, hollow |
| `Debug` | — | a small dot | dot |

**The rule a reader can learn: filled means "needs attention", hollow means "calm".** Each mark has its own silhouette, so the
five stay apart when blur takes the inner details. A notice's `Neutral` and `Accent` tones say no status, and take no mark.

- **One switch each,** `AppLayout::toast_marks(false)` and `Notice::mark(false)`, for an application that already supplies its
  own non-color channel, so that it does not show two.
- **Still say what happened in words.** The mark carries the intent; the title and message carry what it was about ("Could not
  save").

### Marks that need no system font

**snora's checkbox tick, select chevron and × come from a font that travels with the program, not from the machine's fonts.**
The intent and status marks are drawn from shapes. So none of them can go missing on a system without a glyph. snora loads its
font where it first draws a mark; there is nothing to do, and a test or a selector still finds "✓", "▾" and "×".

**Seen on Linux only,** on tiny-skia and wgpu. Windows, macOS and the web are not tested: the same text engine draws there, but
loading the font has not been seen to work on any of them. If it did fail, a missing-glyph box or nothing would be drawn, never
another font's character.

## What "ABDD" means, precisely

**Accessible By Default and by Design** means layout-direction correctness, keyboard access and visual accessibility. It does
not mean that assistive technology is supported.

## If you are writing acceptance evidence

A citable statement, rather than an inference from silence: **snora will integrate an accessibility tree when iced exposes one,
and will not build a parallel accessibility abstraction of its own in the interim.** It is recorded, with what would reopen it,
in [design decisions](../contributing/design-decisions.md#why-snora-has-no-interim-accessibility-tree-v027).
