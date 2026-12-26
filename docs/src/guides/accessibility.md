# Accessibility

Short version: snora provides strong **layout-direction and visual**
accessibility. It provides **no assistive-technology support** — no
accessibility tree, no AccessKit integration, no semantic identifiers a
screen reader could read. If you are auditing snora for a downstream
project, this page is the place to start; the detail lives in two
contributor-facing documents linked below, not duplicated here.

## What snora provides

- **Logical layout direction (ABDD).** Layout is described in
  `Edge::Start` / `Edge::End`, not "left" / "right", so an application
  written for LTR readers also works for RTL readers without a
  per-screen rewrite. See [Direction and ABDD](direction.md).
- **Contrast-tested design tokens.** When the `design` feature is
  active, every built-in preset is WCAG AA–verified. Since 0.69 there are
  four families (`Tokens::presets()` lists them all):
  - `light` and `dark` hold text at AA, 4.5:1;
  - `light_aaa` and `dark_aaa` hold **every declared text pair at AAA,
    7:1**, with their parent's character (RFC-118);
  - `high_contrast_light` and `high_contrast_dark` are for maximum
    contrast, with text at 8.38:1 or more and borders at 21:1 against the
    page (19.80:1 on `high_contrast_dark`'s raised surface);
  - `soft_light` and `soft_dark` hold every declared text pair at AA, 4.5:1,
    with body text under 13:1 against each surface: low glare, not low
    contrast ([Soft presets](../design/soft-presets.md)).
  - **What is measured, and how (0.63):** every **word** snora draws on the
    design path holds its palette's level, 4.5:1 or 7:1, at rest, hovered
    and pressed, on every neutral surface, in both directions. Every
    **non-text element** a reader needs to see a control or its state holds
    **3:1**: a glyph that is not a word (an icon, the ×, the breadcrumb's
    separator), a border, a track, the focus ring, a scrollbar. Both are read
    from the drawn pixels, by tests that find every text run and boundary in a
    frame (RFC-131, RFC-135). A glyph is read at twice the pixel density, so a
    thin stroke is measured at its color. **Not held to 3:1, by design:** a
    hover or press tint (its label carries the state), a drop shadow, a
    tooltip's border over colored content, and a dialog's or sheet's border
    alone (their fill is the boundary). A disabled `text_input` of iced's, used directly, is exempt, as WCAG
    1.4.3 allows; **a disabled form control is not** (0.73), **and from 0.74 neither is a disabled button or chip, nor a disabled
    text input of snora's own** (RFC-151): its label or value holds
    4.5:1 and its edge 3:1, like an enabled one's. **From 0.74 snora's own text input** holds a 3:1 edge in every state and a hint
    at the preset's text level. *(Before 0.62 only the declared color pairs at rest were
    tested; 0.62 added the buttons, chips and notice actions as drawn.)*
  - **Every threshold is a floor, never a ceiling** — if a
  decision in your own code depends on a snora color staying *below*
  some contrast value, that is not a guarantee snora makes; see
  [API governance § Permitted without reopening the gate](../contributing/api-governance.md#permitted-without-reopening-the-gate)
  for the full statement.
- **Focus that moves without the pointer is scrolled into view** (0.69, RFC-147), your own
  `focus(id)` included, with nothing to call. Rows added around the focused control never move the
  page. The one exception: a `keeps_focus` control you press from the keyboard is in view
  afterwards. This answers the common case of WCAG 2.4.11, which is **not claimed in full**: a menu can
  still cover a focused control. **Toasts stand aside from it** (0.77, RFC-160), with
  [three exceptions](../getting-started/04-toasts.md#a-toast-does-not-cover-what-the-keyboard-is-on). [The rule and its limits](keyboard.md#focus-is-scrolled-into-view).
- **Focus stays on the control the reader chose when rows arrive, if it has an id that stays the same,
  or if the rows are a `snora::list`** (0.70, RFC-149; the list, RFC-149 part 2; WCAG 2.4.3, focus order). A
  feed or a background load can put rows in above the focused control with no action of the reader's, and
  iced would leave focus on another row, so the next Enter pressed what nobody chose. **A `snora::list`
  keeps each row's own state (focus, caret, scroll, open or shut) at every change, with no id on any
  control.** **Where a control has neither, that can still happen**, above all for one of several with the
  same words; a debug build warns. [The rule and its limit](keyboard.md#rows-that-arrive).
- **Every control snora draws is reachable from the keyboard (0.55,
  RFC-116).** Tabs, breadcrumb ancestors, menu triggers and items, the
  notice's buttons, chips and their remove buttons, every
  `design::button` variant (including `link`), the toast's close mark and
  the sidebar's items are focus targets. Enter and Space press the focused
  one and publish the same message a click does, and a focus ring of at
  least 3:1 shows where focus is. A control with no handler is disabled and
  skipped. **From 0.65, snora's checkbox, toggle, radio group, select and slider are
  among them** (RFC-134). iced 0.14's own form controls cannot be reached by
  the keyboard: use snora's ([Keyboard § Form controls](keyboard.md#form-controls)). **Tab and Shift+Tab move focus with nothing to wire (0.77, RFC-161).** Only a window that holds
  more than `render`, such as a layer of your own over it, wraps its whole view, once
  ([Keyboard § Tab](keyboard.md#tab)):

  ```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_accessibility.rs:accessibility_tab}}
  ```

  Tab
  past the last control leaves the group; it does not wrap. **A click presses
  a control and does not focus it** (0.56, RFC-121): no ring appears from a
  click, and no key answers for a control the reader only clicked. The next
  Tab carries on from the clicked control, as in a browser. **A held key
  presses once.** **From 0.75 the control shows the press while the key is down, as a click shows it:** the pressed look and a ring inside the control's edge ([Buttons: the pressed ring](../design/buttons.md)), wherever the pointer is, until the key is let go; a repeat of the key publishes nothing and shows nothing more. Before 0.55,
  snora's controls were iced `button`s, which take no keyboard input at all.
  *(Corrected 2026-11-07: this once said "keyboard reachability inherited
  from iced", which iced 0.14 does not provide.)*
- **Toasts stay as long as it takes to read (RFC-113).** An error stays
  until it is dismissed. Every other toast stays 2 s plus 1 s per 6
  characters, rounded up, and at least 6 s. **From 0.70 a toast's time runs
  only while it is shown and nobody is on it,** with nothing to wire: a toast
  under a resting pointer, one whose × has keyboard focus, and one waiting for
  room do not expire, and each then has its whole time again (RFC-148). Use
  `.persistent()` for anything that must not be missed. From 0.69 a stack that
  does not fit the window shows the newest toasts that fit whole and never
  pushes out one the reader is on. From 0.77 a toast grows with the text, and a message too long for
  the window scrolls ([Toasts](../getting-started/04-toasts.md#while-a-toast-is-being-read)).
- **The sidebar names its items on the rail (RFC-114).** It no longer
  relies on a hover tooltip that touch users and anyone with an unsteady
  hand cannot use. The icon-only form remains as
  `SideBarLabels::Tooltip`, and says what it costs.
- **A typography scale with usable line-height**, for text you write on top
  of snora. See [Readability](readability.md) for how to pick a role.
- **F6 moves between the frame's zones (0.61, RFC-126):** the header, the sidebar, the body
  and the footer. Route the key, from `iced::keyboard::listen()`:

  ```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_accessibility.rs:accessibility_f6}}
  ```

  - **F6 / Shift+F6** move focus to the first control of the next / previous zone, **counted
    from the zone that holds focus when you press the key.** After a Tab or a click into the
    sidebar, F6 goes to the body. *(After a click, from 0.62. In 0.61, a click focuses nothing,
    so F6 counted from no zone and went to the header. Found by the 0.62 audit.)*
  - **A zone with nothing to focus is skipped.** The order wraps, and it does not mirror under
    RTL: the sidebar follows the header in either direction.
  - **With focus in no zone** (nothing focused, a toast, a context menu), F6 goes to the first
    zone and Shift+F6 to the last.
  - **F6 lands only on a zone's own controls, never inside an open menu.** An `app_header`
    dropdown counts in its trigger's zone, so F6 from one of its items moves on.
  - **Under a dialog, a sheet, or a menu with its backdrop, F6 does nothing:** the zones are
    beneath it.
  - **F6 never presses anything.** Held, it keeps moving, one zone per repeat, as Tab does.

  **Why you route it, when snora answers Escape by itself:** your application may already use
  F6, a debugger's "step over" for instance, and an upgrade must not take a key away. The rule:
  snora answers Tab, Escape, and the keys inside its own controls and menus. F6 and shortcuts are your
  application's to ask for.

  *Until 0.61, snora offered only `next_zone`, a decision your application had to act on. With
  snora's controls it could not: it moved no focus, counted from a variable, and ignored a
  covering menu. `next_zone`, `FocusZone` and `ZonePresence` were deprecated in 0.61, and are
  removed in 0.64.0.*

## If your application serves older readers (RFC-115)

Each setting below says what snora then guarantees. Nothing here is on by default,
because each one costs space. orbok, whose readers are mainly older, uses all of
them.

| Do this | snora then guarantees |
|---|---|
| **Set a larger text size:** `Tokens::with_text_scale` on the design path (0.71: five steps, 100 to 200 %), or `default_text_size` on the unstyled path, which is fixed at start-up | Every control's target is at least **1.5 × its text** (and never under 24 px). Icons are **1 em** of the text beside them, and the toast's × is 1.125 em. Sidebar names, tab labels and toast text follow it. Caller text wraps between words everywhere (RFC-105). **A single word wider than its room, such as a long path or address, breaks inside itself, in every name and label snora draws** (0.76, RFC-158); the content of a `snora::control` is yours, and wraps as you set it. **What does not fit is kept in reach** (0.76, RFC-158, RFC-159): a header, a breadcrumb and a notice that do not fit continue on a further line, and a dialog, a side bar and a menu scroll. **Known fault: a long toast loses its end.** A toast is as wide at 200 % text as at 100 %, and one taller than the window is cut. In an 800 × 600 px window a toast with a short title shows a message of about 160 words whole at 100 % text, about 50 at 150 %, and **about 20 at 200 %** (found 2026-12-24). Keep a toast's message to a sentence, and put anything longer in a dialog, which scrolls. *(Corrected 2026-12-24: this said that nothing snora draws is lost for want of room.)* **A row of your own can still squeeze a control to nothing;** from 0.76 it is then no Tab stop and cannot be pressed, and a debug build names it. Let the row wrap (`Row::wrap`), or put it in a `scrollable`. **A tab bar that does not fit wraps, and a sheet grows with the text and scrolls what still does not fit** (0.71). **Known limit: a tab bar does not scroll,** so one with very many tabs can be taller than the window. In a 480 × 640 px window, 20 tabs with short names all fit at 200 % text; of 24, the last few are below the edge (measured 2026-12-24). **Known limit: the header and the footer never give up their room,** so in a very small window at large text little is left for the page. At 320 × 480 px and 200 % text, a header of four menus and two buttons leaves it 6 px of height; in the windows measured from 480 px wide, 97 px or more (2026-12-24). For smaller windows, put less in the header: [`responsive_render`](responsive.md) tells you the width. Your own text follows only if you size it from the tokens: [Text size and target size](../design/text-and-target-size.md) |
| **Raise `tokens.targets.min`** (44, say) | Every design-path control is at least that, in both directions: `design::button`, `design::chip` and its ×, the `design::widget` tab bar and sidebar, and the form controls (checkbox, toggle, select, slider, and the radio group with **each of its options**, 0.68). Below 24 it does nothing. It is not scaled by the text. **The AAA presets do not set it:** they are AAA for contrast. **The engine path has no such setting:** there the floor follows the text size alone (the row above) |
| **Choose `Tokens::light_aaa()` / `dark_aaa()`**, or the high-contrast presets | **Every declared text pair at 7:1 or more**, the accent included (the AAA presets keep Light's and Dark's character; high contrast goes further, with text at 8.38:1 or more and borders at 21:1 against the page). Asserted by `cargo test -p snora-design`, and **as drawn, hovered and pressed included**, by `text_sweep.rs` (0.63) |
| **Keep the labelled sidebar**, the default since 0.54 | Each item's name is on the rail, beneath its icon. Nothing depends on hovering, which an unsteady hand cannot do (RFC-114) |
| **Use `.persistent()`** for a toast that must be read | It stays until dismissed. Every other toast already stays 2 s plus 1 s per 6 characters, at least 6 s, and errors are persistent by default (RFC-113) |
| **Use `design::button::link`** for anything that takes the reader somewhere | It is underlined under every line, so it does not depend on color (RFC-117) |
| **Nothing, for Tab.** A window that holds more than `render` wraps its view in `snora::keyboard::answer_tab` | Every control snora draws is reachable and pressable from the keyboard, with a focus ring of at least 3:1 (RFC-116) |

<!-- The heading said "colour" until 0.72; the old anchor still works. -->
<a id="intent-and-status-by-shape-as-well-as-colour-067"></a>

## Intent and status, by shape as well as color (0.67)

**A toast's intent and a notice's status tone carry a mark that differs by shape, not
only by color** (0.67, RFC-143). WCAG 1.4.1 (Use of Color) is the reason: about one man
in twelve cannot tell red from green, an ageing lens dims blue, and in greyscale Success
and Error can look alike. The mark sits at the start edge, level with the first line, and
mirrors under right-to-left. It is drawn by snora from shapes, never from a font, so it
cannot go missing on a system without a glyph.

| Intent (toast) | Tone (notice) | Mark | Outline and fill |
|---|---|---|---|
| `Error` | `Danger` | a disc with a bar cut out ("no entry") | circle, filled |
| `Warning` | `Warning` | a rounded square with a "!" cut out | square, filled |
| `Info` | `Info` | a ring with an "i" inside | circle, hollow |
| `Success` | `Success` | a ring with a filled centre | circle, hollow |
| `Debug` | — | a small dot | dot |

**The rule a reader can learn: filled means "needs attention", hollow means "calm".** Each
mark has its own silhouette, so the five stay apart when blur takes the inner details. A
notice's `Neutral` and `Accent` tones say no status, and take no mark.

- **On by default.** One switch each, `AppLayout::toast_marks(false)` and
  `Notice::mark(false)`, **for an application that already supplies its own non-color
  channel**, so that it does not show two. At 100 % text a toast is 360 px wide with its
  mark and 340 px without; it grows with the text (0.77).
- **Asserted, not only stated.** The channel registers
  (`crates/snora/src/toast/channel_register.rs`,
  `crates/snora-widgets/src/design/channel_register.rs`) fail if the mark stops depending on
  the intent or tone. `status_marks.rs` compares each drawn mark with the expected shape,
  and the drawn sweeps hold every mark at 3:1.
- **Still say what happened in words.** The mark carries the intent; the title and message
  carry what it was about ("Could not save").
- **A progress bar's tone is still color only.** Its value is also printed as a
  percentage, which carries the meaning.

The prefabs carry the non-color cue themselves, so a consumer need not supply it: the owner's ruling of
2026-11-27 is that the default serves older and visually impaired people (RFC-143).

## Ticks, chevrons and the × (0.69, RFC-145)

**snora's checkbox tick, select chevron and × come from a font that travels with the
program, not from the machine's fonts.** The × is the one that closes a toast, dismisses a
notice and removes a chip. A machine with no font for "✓", "▾" or "×" draws them all the
same. Before 0.69 they were those characters in the machine's fonts: their size differed
from machine to machine, and where no font had one, nothing was drawn.

- **Larger.** The × is at least the size of Lucide's "X" at the same text size, and no mark
  is smaller, in either direction, than the character it replaced was in DejaVu.
- **Nothing to do.** snora loads its font where it first draws a mark. A test or a selector
  still finds "✓", "▾" and "×".
- **Asserted** from drawn frames: each mark's shape and size (`snora_marks.rs`), the ×'s
  place in its control, and, with every other font taken away, that every control draws its
  mark (`marks_need_no_system_font.rs`).
- **Seen on Linux only,** on tiny-skia and wgpu. **Windows, macOS and the web are not
  tested:** the same text engine draws there, but loading the font has not been seen to work
  on any of them. If it did fail, a missing-glyph box or nothing would be drawn, never
  another font's character.

## What follows the system, per platform

With the opt-in `system-appearance` feature (see [Install](../getting-started/01-install.md#optional-features)), snora
tells your application what the person chose **in their system**: the color scheme (light, dark, or no preference), and
whether they asked for more contrast. It tells you once at the start and again whenever they change it, so the person sets
their preference once, in the system, and your application agrees with every other application that follows it. **It is
recommended** for any application that has a window of its own.

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_system_appearance.rs:system_appearance_app}}
```

What you can rely on, and what you cannot:

- **Until the system answers, your default stands.** The application above is drawn with `DEFAULT` from its first frame.
  If the system says nothing (no session, no desktop portal on Linux), the item says "no preference" and the default
  stands. If the system never replies, there is no item, and nothing waits for one: there is no timeout.
- **`resolve` fills in what the system left open from your default:** a scheme the system chose is used, and none is the
  default's; "more contrast" is `ContrastLevel::High` (never lower than your default's), and none is your default's level
  (the two lines below show both).
- **Read the system once.** Do not also read `iced::system::theme` (or `iced::theme::Mode`) for the same purpose: two readers
  of one setting can disagree for a moment, and the window would be drawn by whichever spoke last. This feature reads it for
  you.
- **Only these two preferences are followed.** No accent color and no text size (those are the person's to set in your
  application: [text and target size](../design/text-and-target-size.md)), and there is no "less contrast": a person who
  wants it chooses a [soft preset](../design/soft-presets.md) in your settings, as before.
- **Your own settings win if you say so.** The feature only tells you; whether a person's choice inside your application
  overrides the system is your application's decision (keep the choice, and call `resolve` only when there is none).

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_system_appearance.rs:system_appearance_resolve}}
```

### What each platform reports

The table has two kinds of cell, kept apart: **where the value comes from** (read from the source of the crate that reads
it, mundy 0.2), and **what has been run on a real system**. The second comes from the `System appearance probe` workflow
(`.github/workflows/system-appearance-probe.yaml`), run by hand on GitHub's hosted runners (`ubuntu-26.04`,
`macos-26-arm64` and `windows-2025-vs2026`, December 2026): for each setting it sets the system's value, starts a small iced
application that reads it the way the feature does, reads the first value, then changes the system's value while the
application runs and waits up to 30 s for a second item. **A cell that says "not promised" has not been seen to work on a
runner, and snora does not promise it.** That is about what a runner can do, not a claim that a person's own machine
fails.

| Platform | Where the value comes from | Scheme: Dark set before the start, read at the start | Scheme: changed to Light while running | "More contrast": changed on while running | "More contrast": already on before the start |
|---|---|---|---|---|---|
| Linux | the desktop portal's `org.freedesktop.appearance` `color-scheme` and `contrast` (D-Bus: needs a portal that serves them, such as GNOME's or KDE's) | Dark, in each of 5 runs | heard, in each of 5 runs | heard, in each of 5 runs | `More`, in each of 3 runs |
| Windows | `UISettings` (the system's foreground color) and `AccessibilitySettings.HighContrast` | Dark, in each of 6 runs | heard, in each of 6 runs | heard, in each of 6 runs | `More`, in each of 3 runs |
| macOS | the effective appearance of the application, and `NSWorkspace.accessibilityDisplayShouldIncreaseContrast` ("Increase contrast") | Dark, in each of 5 runs | heard, in each of 5 runs | **not promised: not heard** in any of 5 runs. The runner can only set it with `defaults write com.apple.universalaccess increaseContrast`, which may not be what System Settings does, so this does not say that a person's switch is missed, only that it was not shown | `More`, in each of 3 runs |

Three things the runs showed, so that you do not have to find them out:

- **The first item can be late.** Timed in a small iced application on a runner, from the start of `main` until the first item
  reached its `update`: in the first program on a freshly started runner, 0.1 to 0.7 s on Linux, 1.7 to 2.7 s on Windows and 0.7
  to 3.4 s on macOS; in a program started later in the same run, 0.02 to 0.03 s, 0.07 to 0.13 s and 0.5 to 0.8 s (three runs of
  each). The cause was not found. A person's machine was not measured (an application opened at login, just after the machine
  starts, may see the first kind of delay). Until an item arrives your default stands, which is why the application above has one
  from the start.
- **When the system answers at once, the window's first frame already shows its answer** (RFC-156, measured on runners from the
  window's own pixels): in 12 of 12 runs on macOS, 12 of 12 on Windows and 11 of 12 on Linux, where the other run showed the default
  for at most about 63 ms. **When the system is slow or silent (measured on Linux), nothing waits for it:** the first frame shows
  your default if the answer has not come, and it stands until it does. In a program started later in the run, that frame came
  about 200 ms later than with a system that answers at once, which matches iced's own read of the scheme; snora adds no wait. *Limits:* no desktop session (Linux had no window manager or
  compositor), three runs of each case, and on macOS a default frame shorter than the 0.5 to 2.2 s between two samples would not have been seen.
- **On Windows, High Contrast and the scheme move together.** Turning High Contrast on, with the High Contrast theme the runner
  turned on, made the same program report the scheme as Dark within about 0.2 s, in each of the 6 runs; a light High Contrast
  theme was not tried. Do not expect the scheme and the contrast preference to be independent there.
- **The Linux row is a portal at work.** The runner has none until the workflow installs `xdg-desktop-portal` and its GTK
  backend, and the runs set both values through that backend. A desktop without a portal gives "no preference" on both
  (above), which the runs did not test.

On a platform or a desktop that reports neither, both preferences are "no preference" and your default stands: nothing
breaks, and nothing follows.

**Cost, stated.** On Linux the feature adds the same D-Bus crates (`zbus`, through `mundy`) that iced's own
`linux-theme-detection` brings, with the three unmaintained-crate advisories `RUSTSEC-2026-0370` to `-0372` that the
[threat model](../reference/threat-model.md) accepts for them: **leave both features off and they are not in your
graph.** On Windows it adds mundy's `windows` crates, on macOS its `objc2` crates.

## What snora does not provide

- **States snora draws itself each carry an asserted non-color cue
  (RFC-103, RFC-106).** Variants are the caller's to put into words (above).
  States are different: the caller's words do not change when a tab becomes
  active or a chip is selected, so snora supplies the cue, and a state
  register (`crates/snora-widgets/src/state_register.rs`) makes a new state
  without one fail to compile:

  | State | Cue | Asserted |
  |---|---|---|
  | Active tab | shape — a 2 px underline | rendered bounds |
  | Sidebar active item | fill | ≥ 3.0:1 against the rail |
  | Chip selected | fill luminance | ≥ 3.0:1 against unselected (measured 6.19–11.75:1) |
  | Chip disabled, selected | shape — the slash beside the label, and a muted fill (from 0.74) | rendered |
  | Chip disabled, unselected | shape — the slash beside the label, and no fill (from 0.74) | rendered |
  | Design button disabled | shape — the slash beside the label (from 0.74) | rendered |
  | Menu open | shape — the dropdown | rendered |
  | Breadcrumb ancestor | shape — a 1 px underline (RFC-109) | rendered bounds |
  | Breadcrumb leaf | position — last, plain text | documented |

  **One qualification, stated so a record does not overclaim.** A selected
  chip's cue is a luminance difference, not a word or a shape. If your
  conformance record needs a word or shape for it, **put a mark in the
  chip's label** (a ✓, for instance), as orbok does. snora does not add one,
  because a default-on mark would double theirs (RFC-103 Q-1). **Disabled
  button and chip labels are read from 0.74** (RFC-151): no fill, the palette's `border` edge (a ghost keeps none), a muted label at
  least 4.5:1, and a slash beside the label that says "unavailable" by shape, so color is not the only cue (WCAG 1.4.1); a disabled
  value of iced's `text_input` used directly is dimmed below 4.5:1 (WCAG 1.4.3 exempts inactive controls); snora's own text input
  holds 4.5:1 from 0.74. **The five form controls
  are drawn legibly too (0.73, RFC-150; the radio group since 0.71, RFC-146):** a disabled checkbox,
  toggle, radio group, select and slider, and an option listed in `disabled_options`, are drawn legibly: no accent, a label of
  at least 4.5:1, marks of at least 3:1, and a slash that says "unavailable" by shape, so color is not the only cue (WCAG
  1.4.1). *Filled means on, empty means off, the slash means unavailable.* **Buttons and chips are the same from 0.74;** **text inputs: from 0.74,
  snora's own text input** (`snora::text_input`, new then, RFC-151) is drawn this way too, with the slash in its room; iced's
  `text_input`, used directly, is not changed. See [The text input](keyboard.md#the-text-input-from-074).
- **Keyboard (WCAG 2.1.1): met by snora's own controls, and from 0.77 with nothing
  to wire** (above). A window that holds more than `render` needs one line, `answer_tab`. *(In 0.55.0 alone, a click
  also focused a control, so a ring appeared after a click and Space or Enter
  pressed it again. 0.56.0 removed that; see RFC-121 and the 0.54 → 0.55
  guide's correction.)*
- **Shortcuts, opt-in (0.57, RFC-116 R-2).** `AppLayout::shortcuts` routes
  next and previous tab, tab or sidebar item *n*, and the breadcrumb's parent. A
  shortcut does exactly what a click does, and works unless the focused control uses
  the key. Every binding needs a modifier, and the macOS table has not yet been
  checked on a Mac. The [Keyboard map](keyboard.md) lists every key.
- **Overlays: the keyboard does what the pointer can (0.55, RFC-119).** With a
  dialog, a sheet, or a menu with its backdrop open, Tab and Enter reach only
  what the pointer can press: the overlay and the toasts, never the page
  beneath. An overlay that closes on a click outside also closes on **Escape**,
  with nothing to wire. **When a modal closes, focus returns to the control
  that had it**, unless the page now has a different number of controls, or
  your application has focused something itself; then focus is wherever you
  put it, or nowhere, and the next Tab starts from the top. snora's own header
  menu titles and tab and side bar items are given focus back even when the page
  changed (0.69), including one renamed meanwhile: see [Where focus goes](keyboard.md#where-focus-goes). Opening a modal
  never resets the page: scroll offsets survive, and a text input keeps its
  focus and its text. (When the modal closes, the page scrolls as far as it
  takes to show the control focus returns to.) **Its cursor comes back at the end**, because iced cannot
  report where it was (measured in 0.68; corrected from "the cursor survives").
  The rules are [Laws 7 and 8](../reference/overlay-interaction-semantics.md#law-7--an-overlay-that-closes-on-a-click-outside-also-closes-on-escape).
- **When the focused control goes away (0.56, RFC-120):**

  > **Focus moves to its nearest neighbour in the same group: the next one, or
  > else the previous one. Otherwise, nothing is focused.**

  Removing a chip moves focus to the next chip's label, not its ×, so pressing
  Enter again cannot chain into removing more. Dismissing a notice moves focus
  to the control after it. Closing a toast moves focus to the next toast's ×.
  Pressing an ancestor breadcrumb other than the root keeps focus in the breadcrumb bar.
  Pressing the root, which becomes the only crumb, leaves nothing focused.

  **For application authors, what the two sentences mean exactly:**
  - **"The same group"** is the innermost container that held the control and
    is still there: a chip row, the toast stack, the breadcrumb bar, your list.
    It never reaches beyond its layer (the page, a dialog, a sheet, the
    toasts), so focus does not jump to the footer, or from the toasts to the
    page. **If your container is left with no control in it, snora cannot tell
    that it is still there, and treats it as gone: focus moves to the nearest
    control in the container around it.**
  - **"Otherwise"** is when the group has no control left, or snora cannot
    tell which controls went. That happens if you removed more than the
    pressed control, such as a row with both Edit and Delete, or if the
    focused target is not a snora control. Leaving nothing focused is the safe
    answer: an inherited focus is what would let one more Enter press a
    control nobody chose.
  - **Your own focus wins.** If your `update` moves focus itself, snora
    leaves it there.
  - **A press that disables only other controls, and leaves the pressed one
    enabled, loses focus too (a known limit).** snora counts the controls
    that can take focus, and two fewer reads as two that went away. Declare
    `keeps_focus(id)` on the pressed control and it keeps focus, found by its
    id; without it, nothing is focused, which is the safe answer.
  - **A control that is disabled is not "gone" (0.75, RFC-157).** See *When
    the focused control is disabled*, below.
  - **A control that stays keeps focus (0.66, RFC-137).** A disclosure, a tree
    node or a "show details" row shows or hides controls after it and does
    not go away. Declare it with `keeps_focus(id)`, and after a press from the
    keyboard focus stays on it, found by its id wherever it now is. Without
    the declaration, nothing is focused. With a false one (the control did go,
    or two controls share the id), nothing is focused either. See
    [Keyboard: your own content](keyboard.md#your-own-content).
  - **A press that leaves the count unchanged** returns focus to the pressed
    control's place **only if that place still holds the pressed control's
    own state**. A control replaced by one of the same kind in the same place
    (Play becoming Pause) therefore takes the focus, as a reader expects. If a
    press removed as many controls earlier in the page as it added, the place
    holds a different control, and nothing is focused (0.66).
  - **A second known limit (0.66):** if the same press also adds or removes
    controls *earlier in the page* than the group, snora can no longer match
    the group, and nothing is focused instead of the neighbour. It never lands
    on a control nobody pressed. If you need the neighbour there, set focus
    yourself.
  - **A known limit (RFC-116 L-7):** in your own list, removing a *different*
    item from the one focused can still move focus to another control, because
    iced 0.14 keeps widget state by position, and snora has no identity for
    your widgets. snora's toasts are followed by id and are not affected. In a
    list that changes under the reader, set focus yourself.
    **A removal that arrives after a frame was drawn passes the pressed look along with the focus, until the key is let go (from 0.75, RFC-151):** the control that takes the place of a removed one shows the press the removed one was given, so declare `removes` or `keeps_focus`, or use a keyed list, as above.
- **When the focused control is disabled (0.75, RFC-157):**

  > **A control that is disabled lets go of focus. Nothing is focused, and the
  > next Tab carries on from that control. Enabling it again does not give
  > focus back.**

  It is the same whether your `update` disabled it or the reader's own press
  did (*Save* that disables itself while it saves), whether or not an event
  came between two rebuilds, and for a `snora::text_input` as for a control.
  Tab goes to the control after it, Shift+Tab to the one before; at either
  end of the page there is nothing to go to, as after a click on the first or
  the last control. **One control has focus at a time.** F6 counts from the
  disabled control's zone, as it does after a click. **There is one starting
  point at a time: the latest** (a click on another control, or another
  control being disabled, takes it).
  - **After a press that disables its own control, one more Enter presses
    nothing.** Before 0.75 focus went to the next control, and one more Enter
    pressed that.
  - **A dialog that closes over it:** if the control had focus when the dialog
    opened and is disabled while it is open or as it closes, Tab carries on
    from it when the dialog is gone. Under the dialog it gives none. If it is
    enabled again under the dialog, the dialog gives focus back as before.
  - **A control with an `id` does not get focus back either**, and nor does
    one that you focus by a task and then disable and enable again.
  - **A button that stays enabled and says what is missing is usually
    better** than one that is disabled: a reader who cannot see why a button
    does nothing has nowhere to look.
  - A disabled control that takes the place of one a press removed is read
    differently by a column and by `snora::list` (nothing is focused, or the
    next control): both are safe, and neither gives focus to a control nobody
    chose.
- **No accessibility tree, no AccessKit integration.** iced 0.14 does
  not expose one, and a layout framework cannot supply this on its own.
  snora's stated position — and why it will not build an interim
  abstraction of its own — is in
  [Position on assistive technology](../contributing/semantic-accessibility.md#position-on-assistive-technology-rfc-045).
- **Your own pressable content: use `snora::control` (0.58, RFC-122).** An
  iced `button` you build yourself takes no keyboard input and registers no
  focus target, in iced 0.14. **Change its name to `snora::control`**, or to
  `snora::design::control(&tokens, …, direction)` on the design path, and keep the rest
  (`on_press`, `padding`, `style`). It then gets everything above: Tab, Enter
  and Space once, no focus from a click, a focus ring, the target floor
  (`targets.min` on the design path), silence under an overlay, and focus to a
  neighbour if it goes away. *The ring is at least 3:1 against the page and every neutral surface snora's tokens define; on the engine path, against the theme's background tiers except SolarizedDark's `strongest` (2.91:1). On a colored fill of your own, check it. It sits 2 px off the control (0.68), so it is never read against the control's own fill.* For plain labels,
  `design::button::*` is still the shorter way. Details:
  [iced 0.14 focus-state limitation](../contributing/semantic-accessibility.md#iced-014-focus-state-limitation).
  *(Corrected 2026-11-04: this once said "keyboard activation still works;
  only the visual ring on iced-owned widgets is missing".)*
- **No semantic identifiers or roles.** `iced::widget::Id`s attached to
  snora-rendered surfaces (RFC-047, where implemented) are labels for
  external observation, not accessibility roles or names — an `Id` is
  not a role.
- **No strict modal focus trap.** Tab inside an open modal moves through the
  modal and the toasts only (Law 8), but past the last control there is one
  press where nothing is focused before Tab starts again from the modal's
  first control. That is iced's `focus_next`. Where focus *starts* when a
  modal opens is your application's to set.

## What "ABDD" means, precisely

**Accessible By Default and by Design** means layout-direction
correctness and visual accessibility. It does not mean assistive
technology is supported. Read that as a boundary, not an apology: the
visual and layout work is real, tested, and unusual for a framework
this size. The correction is that the name does not, on its own, cover
more than that.

## If you are writing acceptance evidence

If your audit needs a citable statement rather than an inference from
silence: **snora will integrate an accessibility tree when iced exposes
one, and will not build a parallel accessibility abstraction of its own
in the interim.** That is snora's own stated position, recorded with a
reconsideration trigger in
[design decisions](../contributing/design-decisions.md#why-snora-has-no-interim-accessibility-tree-v027).
