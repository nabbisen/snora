# RFC-151 — A button, chip or text input does not show its state

**Status.** Done — shipped v0.74.0 (the disabled look, the text input) and v0.75.0 (the press). **Accepted 2026-12-15 (owner): "Yes. Accepted."** Every question as suggested. Unit 0:
`rfcs/handoffs/151-a-button-chip-or-text-input-does-not-show-its-state/unit0-handoff.md`.
**Amended 2026-12-15 (owner), after Unit 0:** route (i) is withdrawn, and snora's own text input is the route; it is
built in 0.74 with R-5, R-6 and R-7. See [Amended after Unit 0](#amended-after-unit-0).
**The look ruled 2026-12-16 (owner):** see [The look](#the-look-owner-2026-12-16).
Proposed 2026-12-15 (architect).
**Raised.** By RFC-150 Q-3 (owner, 2026-12-13): the RFC for disabled buttons, chips and text inputs is written during
0.73, and built in 0.74. Widened by the 0.73 scope (owner, 2026-12-15, Q-2 amended and Q-3):
- the press that shows nothing on two AAA presets (found by tranche 4, P28);
- the text input's hint;
- one set of cues across a control's states.

**Release target.**
- **The disabled part is built in 0.74.** That date is printed in the book and the CHANGELOG.
- **snora's own text input is built in 0.74 too,** carrying the edge, the hint and the disabled value together (amended
  after Unit 0).
- **The rest ships in the first cut after it is ready:** the press and the keyboard press. Neither holds 0.74.

---

## The findings

Every number below is on all eight presets, at 100 % text. They come from two sources:
- the colors snora's theme hands iced, read from `snora_style::theme::theme(&preset).extended_palette()`, and
  WCAG-measured against the fill they sit on (the architect, 2026-12-15);
- RFC-150 Unit 0's drawn frames (`q3.csv`, 2026-12-14).

Where the two overlap, they agree.

**F-1. A disabled button or chip is faded until it cannot be read.** Each color is multiplied by 0.45 (0.45 to 0.5 for
the chips).

| Control | Part | Disabled today | Enabled, lowest |
|---|---|---|---|
| `button::primary` | label on its fill | 1.43 – 1.84 | 6.16 |
| `button::danger` | label on its fill | 1.47 – 1.76 | 6.54 |
| `button::secondary`, `ghost` | label (and `secondary`'s border) | 1.99 – 2.90 | 5.84 |
| `chip::filter`, selected | label on the chip | 1.49 – 1.97 | 6.16 |
| `chip::filter`, unselected | label | 2.09 – 3.77 | 6.79 |

`button::link` has no disabled state, on purpose (`design/buttons.md`).

**F-2. A disabled text input's value cannot be read: 1.02 to 1.35:1.** iced draws it in the hint's color.

**F-3. An enabled text input's hint cannot be read: 1.00 to 1.10:1, on every preset.**

| light | dark | light_aaa | dark_aaa | high_contrast_light | high_contrast_dark | soft_light | soft_dark |
|---|---|---|---|---|---|---|---|
| 1.08 | 1.09 | 1.08 | 1.09 | 1.00 | 1.00 | 1.10 | 1.07 |

The book says so (`design/theme.md`, "Not held, and named"), and gives applications a style that fixes it.

**F-4. An enabled text input's edge is 1.54 to 1.65:1 on every preset, under the 3:1 a control's boundary needs (WCAG
1.4.11).**
- iced draws the edge in the theme's `strong` tier. The book says that tier is built to clear 1.5:1 (`design/theme.md`,
  "`strong`").
- The palette's own `border` is checked at 3:1 and holds 3.38 to 21:1, but **iced does not draw it.**
- On `high_contrast_light` the declared border is 21:1, and the box's edge is 1.58:1.
- **The fill of the input is the page.** So on the high-contrast presets, an empty input that does not have focus is a
  near-invisible edge around a hint you cannot see.
- **The book does not name this number today.**

**F-5. A press looks the same as a hover on `light_aaa` (primary, danger) and `dark_aaa` (danger).**
- The shift that holds 7:1 has nowhere further to go.
- A mouse user is already hovering when they press, so on those presets a press shows nothing.
- The book promises only that every state differs from rest (`design/buttons.md`, "Hovered and pressed", RFC-129). So
  this breaks no promise, and it is still feedback that an older or low-vision reader relies on.

**F-6. A press made with a key shows nothing, on every preset.**
- `Control` publishes on `KeyPressed` for Enter or Space. Its pressed state is set only by the pointer and by touch
  (`snora-interaction/src/control.rs`, `is_pressed`).
- So a keyboard user never sees the press. The only feedback is whatever the press does.
- Keyboard use is required (owner, 2026-11-04).

**F-7. One iced color is behind F-2 and F-3, and it is shared.**
- The hint and the disabled value are both iced's `secondary.base`, which snora's theme derives from `surface`.
- iced 0.14.2 also reads it in `button` (the `secondary` fill), `container`, `pick_list`, `progress_bar` (the track),
  `text_editor`, and `text::secondary`. The book names `text::secondary` at 1.00 to 1.10:1.
- **Changing it by default changes all of these.**

**F-8. Color alone cannot keep a readable hint apart from typed text on four presets.**
- A hint must hold the preset's text level against its fill. To stay at least 3:1 from the typed value (the level WCAG's
  technique G183 asks of a color-only distinction), it must also be at most a third of the value's contrast.

| Preset | Text level | Typed value | The most a hint can be | Possible by color alone |
|---|---|---|---|---|
| light, dark | 4.5 | 17.81, 16.89 | 5.94, 5.63 | yes |
| high_contrast_light, _dark | 7.0 | 21.00 | 7.00 | only exactly at 7:1, with no margin |
| light_aaa, dark_aaa | 7.0 | 17.81, 16.89 | 5.94, 5.63 | **no** |
| soft_light, soft_dark | 4.5 | 11.25, 11.73 | 3.75, 3.91 | **no** |

- So the `text_muted` style the book gives applications today is readable, and on six presets it is 1.82 to 2.33:1 from
  a typed value. A reader could take the hint for something already typed.

## What is decided, and what is not

This RFC fixes the **rules** (R-1 to R-10). It does not fix the **look.** As with RFC-150:
- Unit 0 measures candidate looks, and draws them in crops;
- the owner rules on the look from those crops;
- then Unit 1 builds it.

## Proposal

**R-1. One set of cues across snora's controls.**
- RFC-150's cues, ruled by the owner on 2026-12-14, carry over wherever they fit: no accent while disabled; the slash
  means unavailable; the `NotAllowed` pointer (R-9) wherever the slash is drawn.
- A new cue is added only where a control has nothing for an old one to sit on. A button has no mark, so this applies to
  buttons.
- A new cue means the same thing on every control that carries it.

**R-2. A disabled button, chip or text input can be read.**
- **The levels:**
  - the label, or the value, at least 4.5:1 against what it sits on;
  - the boundary at least 3:1 (the fill against the page, or the edge);
  - no accent.
- **It is told apart from the enabled control by shape, not only by color,** using the cue R-1 picks. These are the
  candidates Unit 0 draws:
  - **(a)** the slash, as a small mark at the label's start, **in space the button always reserves**, so that nothing
    moves (R-4);
  - **(b)** the slash across the whole face, under the label;
  - **(c)** a dashed edge;
  - **(d)** another candidate Unit 0 finds that holds R-1 to R-4.
- **A strikethrough label is ruled out:** it reads as "deleted".

**R-3. A press shows on its own, and the same whether by pointer, touch or key.**
- A pressed control differs from the hovered one, not only from rest, on every preset.
- **Where color cannot do it** (F-5), a shape does. The candidates:
  - an inset (the face moves down by a pixel inside its own box);
  - a thicker edge;
  - an inner ring.
- **A key press shows the pressed look** from key-down to key-up.
- **When the message is published does not change.** Enter and Space still publish on key-down. Changing that would
  change what an application sees, which this RFC does not need.

**R-4. Nothing moves.** Size, label position and wrap are the same in every state. A cue that needs room has that room
reserved in every state.

**R-5. A text input's edge holds 3:1 in every state,** drawn from the palette's checked `border` (or something
stronger). Hover and focus may draw stronger, never weaker.

**R-6. A text input's hint can be read, and cannot be taken for typed text.**
- **The hint holds the preset's text level** against the input's fill (4.5:1 or 7:1).
- **It differs from a typed value by more than lightness** wherever lightness cannot reach 3:1 (F-8: four presets). The
  candidates Unit 0 draws:
  - a hint in italic, if iced can draw the hint in its own font (to check);
  - a leading mark;
  - a hint drawn at a smaller size;
  - a different look of the field while it is empty.
- **The book's rule stays:** a hint is not a label, and what the reader must know goes in a label.

**R-7. A disabled text input's value can be read** (4.5:1), with the same cue as R-2.

**R-8. The default carries it.**
- An application gets R-2 to R-7 **without styling anything.** That is accessible by default, and it is the lesson of
  RFC-148: what works only if the application remembers is not the default.
- **Two ways to get there,** measured before either is chosen:
  - **(i)** change what snora's theme hands iced (`secondary`, `strong`), so that iced's stock widgets draw it. This
    reaches every widget in F-7. **Each one is measured before and after, on the same renderer.**
  - **(ii)** give the design path its own text input, with the same contract as snora's other controls.
- **(ii) alone leaves (i)'s defect in place** for an application that uses iced's `text_input` directly, which is what
  the book shows today. So **(i) is required, and (ii) is a choice.**

**R-9. The guidance.**
- The book recommends a button that stays enabled and says what is missing, over a disabled one. An example is a "Save"
  that shows which field is empty when pressed.
- A recipe shows it, beside *An option that cannot be chosen* (RFC-150 R-7).
- **snora still offers the disabled state,** because some applications need it. It is drawn legibly, by R-2.

**R-10. The sweeps hold it.**
- Disabled buttons, chips and text inputs leave the exemption list.
- The text input's edge and hint join the non-text and text sweeps.
- The pressed state is read against the hovered one, not only against rest. The sweep's premise changes, and P28's note
  in tranche 4 asked for exactly this.

## Unit 0 (dev team, during 0.73: a measurement, no change promised)

1. **The reach of (i):** every iced 0.14.2 widget that reads the tiers it changes (F-7, and `strong`'s users in the
   book), drawn before and after on all eight presets, at 100 % and 200 % text.
2. **Crops:**
   - each R-2 candidate, on every button variant and the chips, disabled beside enabled;
   - each R-3 candidate, at rest, hovered and pressed;
   - each R-6 candidate, empty and typed;
   - all of them on all eight presets and two stock themes, at 100 % and 200 %;
   - **in grey, and blurred,** as in RFC-150.
3. **The mixed panel:** a settings page with RFC-150's five controls disabled, a disabled "Save", a text input empty and
   typed, and the same page enabled. **As in RFC-150, this is the picture that decides.**
4. **The keyboard press:** what iced lets `Control` draw between key-down and key-up. Also whether a key repeat or a
   focus change mid-press leaves it stuck.
5. **Contrast of every part, on both renderers;** right to left for (a) and the leading-mark hint.

## Questions for the owner

- **Q-1. The rules R-1 to R-10,** as the frame for Unit 0 to measure against. **Suggest: yes.**
- **Q-2. Who rules on the look?** **Suggest: you, from Unit 0's crops and the mixed panel,** as for RFC-150. A
  measurement cannot say what a person understands.
- **Q-3. R-8: the theme's defaults change (i), whatever else is chosen.** **Suggest: yes.** Without it, the defect stays
  for every application that uses iced's text input as the book shows. The cost is that other stock widgets change too.
  Unit 0 measures that before you rule.
- **Q-4. The release.** **Suggest:**
  - the disabled part (R-2, R-7) is built in **0.74**, as printed;
  - the press (R-3), the edge (R-5) and the hint (R-6) ship in the first cut after each is ready, and never hold 0.74.

## Until it is built

- **The book names F-4 now,** beside the hint in "Not held, and named", with the style that fixes it. It was not named
  before.
- **The rest stays as the book already says it:** the hint, `text::secondary` and the disabled exemption until 0.74.

## Amended after Unit 0

**Unit 0 §1 measured route (i), and it does not hold** (`.git-exclude/reviewed/rfc151-unit0/`; the owner's file
`rfc151-route-for-the-owner.md`):
- it does not reach iced's own themes, or an application's own iced theme;
- `strong` at 3:1 cannot carry the text drawn on it on four presets: the two ratios multiply, so no color escapes it;
- the palette's `border` there makes marks and labels invisible on the high-contrast and soft presets;
- a readable `secondary.base` turns secondary buttons and panels into solid blocks; progress bars and sliders lose
  contrast between filled and unfilled;
- and it could not meet R-6 or R-7 anyway. iced 0.14.2 draws the hint in the value's font and size, and no theme
  draws a shape.

**The owner's rulings (2026-12-15):**
- **Q-R1. (i) is withdrawn; snora's own text input is the required route.** It is a control like snora's others, on
  both paths. It carries R-5, R-6 and R-7 with no styling by the application, and states its keyboard route. The book
  shows it wherever it shows a text input today. snora re-exports no iced `text_input`, so it is the only one in
  snora's API.
- **Q-R2. iced's own inputs, used directly, stay iced's, named in the book with their fixes:** `text_input`,
  `combo_box`, `text_editor` (which iced 0.14.2 never draws disabled) and `pick_list`'s hint.
- **Q-R3'. The input is built in 0.74, with R-5, R-6 and R-7,** so "text inputs follow in 0.74" stays true, and an
  application's fields change once. The printed lines are narrowed now to "through snora's own text input". The 0.74
  letter tells the teams; there is no letter now.

**R-8 is amended accordingly:** read "(ii) is required, and (i) is withdrawn" for "(i) is required, and (ii) is a
choice". **F-7's correction:** `progress_bar::secondary` reads `secondary.base` for its bar, and `strong` for its track.

## The look (owner, 2026-12-16)

Ruled from Unit 0's four rounds (`.git-exclude/tasks/architect/rfc151-look-for-the-owner.md`): "All your suggestions are
accepted."

- **L-1. A disabled button has one look:** no fill, the palette's `border` edge, a `text_muted` label, and the slash.
  - **A disabled control keeps the boundary it had.** Primary and danger turn their fill into the edge. Secondary
    keeps its edge. **A ghost keeps none:** a muted word and the slash, so a disabled ghost is never louder than an
    enabled one.
  - **A disabled chip keeps a muted fill when selected.** For a chip, as for a checkbox, the fill means "on"
    (RFC-150).
- **L-2. The slash goes beside words, or across a mark, and never across a word.**
  - **A button or chip with words keeps the slash's room on both sides of its label (a-sym):** the slash at 1.25 × the
    label size, so the label stays centered in every state. Measured: about 40 px wider at 100 % text and 80 px at
    200 %, with 0 of 112 cells moving between states.
  - **A control that is only a mark** has the slash across the mark, with the gap the slider's thumb has, and keeps no
    room. The book says: an icon alone cannot say why it is unavailable, so leave it enabled and say why (R-9), or
    remove it.
  - **A text input keeps the slash's room at its start,** beside the words, as a button does (owner, 2026-12-16,
    L-Q6'). L-2 is unchanged. An enabled field's text therefore starts about 22 px in (42 px at 200 %), so that the
    slash, when drawn, is beside the words at every width and size and nothing moves. The end was weighed and not
    taken: there the slash can sit up to 490 px from the words at 200 %, out of view for a reader at large text, and
    the select's slash at its end is not a precedent, because it replaces the select's chevron, its mark.
- **L-3. A press shows an inner ring:** 2 px wide, 3 px inside the edge, in the label's color, the same for pointer,
  touch and key.
  - A key press shows it from key-down to key-up, in Unit 0 §4's "cleared" form: set on a key-down that is not a
    repeat, and cleared on key-up, on losing focus, on the window's `Unfocused`, on being disabled, on a pointer press
    elsewhere, and when a layer covers the control.
  - Publishing stays on key-down.
  - **Where 3 px does not fit, the ring is 1 px inside** (owner, 2026-12-23): see
    [The ring's place](#the-rings-place-owner-2026-12-23).
- **L-4. The hint is italic,** at full size, in `text_muted`, drawn by snora's own input.
  - **A font with no italic face draws it upright, with no error.** iced 0.14 asks for no synthetic slant. The book
    names this.
  - **Italic is harder for some readers with dyslexia** in running text. A hint is a few words, and keeps its reading
    level. The book names the trade-off.
- **L-5. A control keeps the slash's room by default,** and gains one way to say it is a mark alone (the slash across,
  no room). The default never crosses a word. Saying "mark alone" changes only where the slash goes, never whether it
  is drawn. The form of that one way is designed in Unit 1.

**The release is unchanged:** 0.74 builds L-1 and L-2 for buttons and chips, and snora's text input with R-5 to R-7.
L-3, the press, ships at the first cut after it is ready.

## Unit 1's decisions (architect, 2026-12-17)

From Unit 1a's build and Unit 1b's Step 0. Each follows an earlier ruling; none is new policy.

- **The room is one rule on every control:** a square of 1.25 × the text size, plus 2 px. That is about 22 px at 100 %
  text and 42 px at 200 %, and it grows with the text. Round 4 drew the text input's room at 21.5 and 37 px; the
  owner's ruling was the side, and its figures were approximate.
- **The direction is a required argument** wherever a control can be drawn disabled, by RFC-133 Q-1 (owner,
  2026-11-15: "a required `direction` parameter everywhere … No default"). That means the four `design::button::*_maybe`,
  `design::chip::filter`, `snora::control`, `snora::design::control` and the text input. A control that can never be
  disabled looks the same in either direction, so it takes no direction. **0.74 is therefore a breaking release** for
  those call sites.
- **The engine path's default carries the disabled look (R-8):** `snora::control` with no style draws snora's disabled
  look, from the theme, by the same derivation as the five form controls (RFC-150).
- **"Mark alone" is `Control::mark_alone()`** (L-5).
- **The text input:**
  - `snora::text_input(value, direction)` and `snora::design::text_input(tokens, value, direction)`, with `on_input`,
    `on_input_maybe`, `hint`, `on_submit`, `id`, `width` and `secure`;
  - no `on_input` means disabled;
  - a disabled field is inert: no Tab stop, no selection, no copy, and the `NotAllowed` pointer;
  - the hint is iced's own placeholder, drawn in the italic cut of the field's font.

## The ring's place (owner, 2026-12-23)

L-3 was ruled on six buttons and chips. Unit 2's inventory (97 pressed controls) found that 3 px inside the edge crosses the words or the mark
of others. The owner accepted two places:

> **The pressed ring is 2 px wide, in the label's color, 3 px inside the control's edge. Where the control's padding is under 4.5 px on any side,
> it is 1 px inside instead.** The place follows from the control, never from its words.

- **"Padding", where the question to the owner said "how close the content is".** On all 25 kinds measured the two give the same ring, at 100 % and
  200 % text. They differ where snora makes a small control larger to reach the least target size and centers its content: the distance to the
  content then changes with the label, and an application's own control could move its ring when its words wrap. Its padding does not change.
- **3 px:** buttons, `control`, tabs, the header's titles and menu items, a notice's buttons. **1 px:** chips, checkbox and toggler, crumbs,
  `link`, `select` and its items, side bar items, a toast's ×. (On the engine path a `select`'s items have a menu item's padding, and 3 px.)
- **A corner of 1 px or less is drawn square or 1 px, whichever is nearer.** `iced_tiny_skia` draws a border with a smaller corner several times too
  thick (measured in the build).
- **Weighed and not taken:** *at the edge everywhere* (on a filled button the ring has the page's color against the page, 1.00 to 1.05:1);
  *1 px everywhere* (one number, but a filled control keeps only a hairline of its color outside the ring, and buttons would lose the clear ring
  L-3 was ruled on); *as much as the words allow* (the ring would move with the word: "Filter" has room, "Tag" does not).
- **What it costs, and the book says so:** on an outlined chip, `select` or checkbox the ring and the border read as one thick edge. While pressed, the
  ring lies on a link's underline, and, in a side bar with names beneath at 100 % text, over the foot of a letter
  like "g". The word stays readable, and moving it would change every adopter's bar. **Triggers to look again:** a report that the name cannot be
  read while pressed, or a change to that bar's layout for another reason.
- **A `focus_only` control** (radio group, slider) and a text input draw no ring: a press on them publishes nothing.

| Principle | How the rule holds it |
|---|---|
| Accessible by default | Nothing to turn on. 3.6:1 or more against hovered on every kind, where several had 1.00:1; the same by pointer, touch and key |
| Nobody can misunderstand | One look for "pressed" everywhere, and it never hides behind the page |
| Predictable | Decided by the control's own padding; not by the word, the language, the text size or the window |
| Robust | Nothing at rest moves; an application's own `Control` follows the same rule with nothing to set |
| Less is more | Two places and one number, no new API and no option |

## Review against snora's principles

*(Written at proposal. The rows on (i) are superseded by [Amended after Unit 0](#amended-after-unit-0).)*

| Principle | How the RFC holds it |
|---|---|
| **Accessible by default** (first) | R-8: the default carries every rule. No application has to style its way out of F-2 to F-4 |
| **Kind to the elder and the visually impaired** | Every number in F-1 to F-4 is under the floor at normal sight. The candidates are judged in grey and blurred, as reduced acuity sees them |
| **Nobody can misunderstand** | One set of cues (R-1). A hint that cannot be taken for typed text (R-6). A disabled button that says why is preferred (R-9) |
| **Keyboard** (owner, 2026-11-04) | R-3: a key's press shows, as a pointer's does. Nothing about how controls are reached changes |
| **Clean: no two ways, no opt-in trap** | (i) is required, so a snora text input (ii), if chosen, is not the only way to get a readable one |
| **Safe; nothing silently breaks** | When a message is published does not change (R-3). Every visual change is in the CHANGELOG; screenshots change |
| **Robust** | Unit 0 measures F-7's reach on the same renderer, before and after, before you rule |
| **Predictable** | The 0.74 date is kept. Everything else ships by the rule "the first cut after it is ready" |
| **Not by initial cost** | (i) costs more than a snora-only widget. It is chosen because the cheaper way leaves the defect in place |
| **Your earlier rulings** | RFC-150's cues and R-9; RFC-150 Q-3's dates; RFC-129's promise, which is extended, not withdrawn; the 0.73 scope's Q-2 and Q-3 |
