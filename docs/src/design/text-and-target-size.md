# Text size and target size

An application can offer its reader **larger text** and **larger targets**, applied to any
`Tokens`, a preset's or its own. Nothing changes until it asks: the default is 100 % text and 24 px targets.

## Text size: `with_text_scale`

<!-- not compiled: a fragment; `examples/starter` (its Settings tab) compiles the whole recipe -->
```rust,ignore
let tokens = appearance.tokens().with_text_scale(TextScale::Percent150);
```

- **Five steps:** `Percent100`, `Percent125`, `Percent150`, `Percent175` and `Percent200`. Only these are measured
  for clipping, so only these are offered.
- **It sets the scale and never multiplies it:** `.with_text_scale(Percent125).with_text_scale(Percent200)` is the same
  as `.with_text_scale(Percent200)`. `Tokens::text_scale()` reads the current step.
- **What follows the scale:**
  - the six text roles' sizes (line heights are ratios, so they follow);
  - every target floor, since a target is at least 1.5 × its text;
  - icons (1 em) and the toast's × (1.125 em);
  - **the focus ring's width.** The 2 px band between a control and its ring stays 2 px, so a ring never touches its
    control.
- **What does not follow:** spacing, corner radii, elevation and `targets.min`. Spacing that grew would only make narrow windows
  clip sooner.

**What the scale does not reach, and what to do about it:**
- **Text you draw with no size.** It keeps the host's default size, which iced fixes at start-up. Size your own text
  from the tokens instead, with `snora::design::style::text::body_size(&tokens)` and its siblings. **Otherwise your
  text stays at 100 % beside snora's at 200 %.**
- **iced's own widgets,** such as `text_input`, for the same reason. snora's own text input follows the scale.
- **The engine path.** Its text size is iced's `default_text_size`, which is set at start-up. An engine-path
  application can offer the setting, but it takes effect at the next start.

## What larger text does to snora's layout

**What does not fit is kept in reach.** Text wraps between words everywhere, and a single word wider than its room, such as a
long path or address, breaks inside itself. (The content of a `snora::control` is yours, and wraps as you set it.)

- **A tab bar that does not fit wraps onto further rows.** No tab is squeezed, scrolled out of sight or cut. Under
  right-to-left each row starts at the right. A bar that fits is drawn as before, to the pixel.
- **A header and a breadcrumb that do not fit continue on a further line,** and a notice's buttons go below its message.
  **A dialog, a side bar and a menu scroll what does not fit.**
- **A sheet grows with the text.** Its `SheetSize` is its size at 16 px body text. With larger body text it grows in
  proportion, up to the window less one target, so the page stays visible beside it and a click there still closes
  it. A top or bottom sheet also grows to its content.
  - This includes an application that set `default_text_size` above 16 itself: at 18 px its sheets are 12.5 % larger.
  - **Content that still does not fit scrolls**, with Page Up, Page Down, Home and End when nothing in the sheet uses
    those keys, and focus scrolls into view.
  - **What snora does not promise:** a single row wider than the sheet, such as many buttons side by side, is yours to
    wrap. That is the dialog's rule too.

- **A toast grows with the text, and a message too long for the window scrolls**
  ([Toasts](../getting-started/04-toasts.md#a-long-message)).

The limits:

- **A tab bar does not scroll,** so one with very many tabs can be taller than the window. In a 480 × 640 px window, 20 tabs with
  short names all fit at 200 % text; of 24, the last few are below the edge.
- **The header and the footer never give up their room,** so in a very small window at large text little is left for the page.
  At 320 × 480 px and 200 % text, a header of four menus and two buttons leaves it 6 px of height; in the windows measured from
  480 px wide, 97 px or more. For smaller windows, put less in the header: [`responsive_render`](../guides/responsive.md) tells
  you the width.
- **A row of your own can squeeze a control to nothing.** It is then no Tab stop and cannot be pressed, and a debug build names
  it. Let the row wrap (`Row::wrap`), or put it in a `scrollable`.

## Target size: `targets.min`

<!-- not compiled: a fragment -->
```rust,ignore
tokens.targets.min = 44.0; // WCAG 2.5.5 (AAA)
```

- **24 px is the default** (WCAG 2.5.8, AA). **44 px is WCAG 2.5.5 (AAA).** Any value is enforced by every design-path
  control's own layout. Below 24 it does nothing.
- **It is not scaled by the text.** Each control's floor is already the largest of 24, 1.5 × its text and `targets.min`.
- **The AAA presets are AAA for contrast only.** `light_aaa` and `dark_aaa` keep 24 px targets. For 2.5.5, set
  `targets.min` as well.
- **The engine path has no such setting.** There, the floor follows the text alone, and 200 % text already gives
  48 px.

## The recipe

The starter's Settings tab (`examples/starter`) is the whole recipe:
- a `design::radio_group` of text sizes, labelled **"100 % (standard)", "125 %", "150 %", "175 %" and "200 %"**;
- one of target sizes, **"Standard (24 px)"** and **"Large (44 px)"**;
- **Ctrl+Plus, Ctrl+Minus and Ctrl+0** to step the text size up, step it down and reset it.

Each group is one Tab stop, and the arrow keys choose. The tokens are rebuilt in one place, and the starter's own text
is sized from them.

**The labels are percentages,** not words. Words such as "Larger, 125 %" and "Large, 150 %" order themselves the wrong
way for a reader who reads the words and not the numbers.

**Ctrl and a key never types into a field** in anything `render` draws, so these three keys work beside a
focused text field. See [Keyboard](../guides/keyboard.md).
