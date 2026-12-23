# RFC-153 — The focus color is checked in one field and drawn from another

**Status.** Done — shipped v0.75.0. **Accepted 2026-12-18 (owner): "Yes to Q-1 to Q-3. Q-4 is accepted."** Every question as suggested.
Handoff: `rfcs/handoffs/153-the-focus-color-is-checked-in-one-field-and-drawn-from-another/unit1-handoff.md`. Proposed 2026-12-18 (architect).

**Raised.** By coverage tranche 4's measurement of bad numbers in `Tokens` (0.71), and carried from 0.73 (the 0.73
scope's Q-4: "what you set is not drawn, and what is drawn is not checked"). It is the first of the four RFCs the
ROADMAP has written during 0.74.

**Release target.** Ruled before 0.75 begins; built in 0.75. It gates nothing in 0.74.

---

## The findings

Measured on `main` at `3b6c739`, 2026-12-18.

**One color is held in two fields, and judged by two thresholds.**

| | `palette.focus` | `focus.ring_color` |
|---|---|---|
| **Checked by `Palette::check`** | yes, at 3:1 (`FOCUS_FLOOR`), on `background`, `surface` and `surface_raised` | no (said on `Tokens`' page since 0.71) |
| **Drawn** | no. It is read once, by the presets, to build `ring_color` (`presets.rs:28`) | yes: every snora control's ring (`snora-widgets` `style.rs:173`, `snora` `control.rs:283`), and the text input's focused edge (`text_input.rs:267`) |
| **Kept when drawn** | n/a | only where it holds **4.5:1** against what is behind (`readable_text`, the text rule); otherwise it is replaced by black or white |

**So there are three ways the focus color an application sets is not the one drawn:**
1. **It sets `tokens.palette.focus`,** the way the book's own example changes a role. `check` says it passes, and the
   ring stays the preset's.
2. **It sets `focus.ring_color`.** Nothing checks the ring it gets.
3. **It sets a focus color between 3:1 and 4.5:1.** `check` approves it, and it is never drawn: the draw rule replaces
   it with black or white.

**No preset is affected.** On all eight, `ring_color == palette.focus`. Each ring holds 4.5:1 on all three surfaces, so
the draw rule keeps it:

| preset | `background` | `surface` | `surface_raised` |
|---|---|---|---|
| light | 6.70 | 6.19 | 6.70 |
| dark | 8.62 | 7.93 | 7.16 |
| light_aaa | 7.64 | 7.05 | 7.64 |
| dark_aaa | 8.62 | 7.93 | 7.16 |
| high_contrast_light | 10.25 | 10.25 | 10.25 |
| high_contrast_dark | 21.00 | 21.00 | 19.80 |
| soft_light | 5.84 | **5.33** (the lowest) | 6.16 |
| soft_dark | 9.19 | 8.60 | 7.87 |

**Who it reaches:** an application with a palette of its own. That is exactly what an application for low-vision
readers builds. *Nobody can misunderstand* fails, because what you set is not what is drawn. *Safe* fails, because what is
drawn is not what was checked.

**Also found:** the ROADMAP said the three groups with a `new(x)` constructor are `#[non_exhaustive]`. `TargetTokens`
and `Elevation` are; **`FocusTokens` is not**. An application can build it as a struct literal. The ROADMAP is
corrected in the commit that proposes this RFC.

---

## Proposal

### P-1. One field: `palette.focus`

- **The ring and the text input's focused edge are drawn from `palette.focus`,** the field `check` already measures.
- **`FocusTokens::ring_color` is deprecated in 0.75 and removed in 0.78,** the third minor after, by the deprecation rule.
  - Its note: "Not drawn from 0.75: the ring is `palette.focus`. Removed in 0.78."
  - `#[deprecated]` on a field warns at every read and write. An application that sets or reads `ring_color` is told
    when it builds.
- **`FocusTokens` keeps the ring's geometry:** its width and its offset.
- **Why `palette.focus`, and not `ring_color`:**
  - `check` already measures it, on the surfaces a ring sits on, so an application learns about its focus color where it
    learns about every other color.
  - It belongs with the roles an application changes together: `light_aaa`'s focus is its accent.
  - Keeping `ring_color` instead would need a second check, such as a `Tokens::check`. That is a second place to learn
    that a token is bad, which the 0.71 ruling (P1: "say it", no new report) avoided. It would also remove a `Palette`
    role, which the covenant forbids as well.

### P-2. One threshold: the ring at 4.5:1, in the check and when drawn

- **`Palette::check` holds the focus color at 4.5:1** (`FOCUS_FLOOR` 3.0 becomes 4.5). The draw rule does not change.
- **No pixel moves:** the drawing is untouched, and every preset passes (the lowest is 5.33:1, above).
- **A custom focus color between 3:1 and 4.5:1 is now reported.** That is the truth: it was never drawn.
- **The alternative:** draw at 3:1, by `held_against`, the rule for the other marks. It would draw fainter rings on
  custom palettes. It would also move the ring on any iced stock theme whose text color reads between 3:1 and 4.5:1
  against what is behind. **Not suggested:** the ring shows where the keyboard is, and a low-vision reader has to find
  it. snora's ring has asked for more than WCAG 1.4.11's 3:1 since RFC-114.
- **The book:** `tokens.md`'s "the rest at 3:1" names the focus color at 4.5:1. The sentence "It does not cover …
  `focus.ring_color`" goes, because it becomes untrue.

### P-3. `FocusTokens::new` is deprecated with `ring_color`

- **The recorded trigger has fired** (the 0.73 scope's Q-4: a change to a group's fields deprecates its constructor in
  the same commit). `new(ring_width, ring_offset, ring_color)` takes the field that goes, so it is deprecated in 0.75
  and removed in 0.78 with it.
- **snora offers one way to build one,** the one the book gives for every group: copy a preset's and set its fields
  (`let mut focus = Tokens::light().focus;`). Rust's struct literal also builds it, because `FocusTokens` is not
  `#[non_exhaustive]`, as it builds `Spacing`, `Radius` and `Typography`. That is the language's, not a second way of
  snora's (see the ruling's verification, V-3).
- **`TargetTokens::new` and `Elevation::new` do not change.** Their trigger stays recorded: the first field added to
  either.

### The 1.0 register: D-3 and D-4 reopen

- **These are forbidden changes under the additive-only covenant:**
  - `ring_color` stops being drawn (a change of meaning);
  - `ThresholdClass::Focus` moves from 3:1 to 4.5:1 (a change of meaning);
  - `ring_color` and `FocusTokens::new` are removed at 0.78.
- **D-3 and D-4 are reset to open in the 0.75 commit that makes the first change**, as the covenant's reopening
  obligation requires, and the RFC says so here, before it.
- **They are re-earned two minors after the last change: 0.80 at the earliest,** as at 0.45 to 0.47. Until then the
  design gates read two of eight.
- **Removing `ring_color` in 0.75, without the deprecation, would close them at 0.77.** The deprecation rule allows an
  early removal only for an item that is harmful to keep. A deprecated field the compiler warns about is not. **Not
  suggested.**

### Tests (each fails today, or on a plant)

- **T-1, the ring is the color set:** set `palette.focus` to a color unlike the preset's, and focus a design button.
  The ring's pixels are that color. *Fails today:* the ring is the preset's.
- **T-2, the check and the drawing agree:** take a focus color at about 4.0:1 against `surface`. `check` reports
  `focus`, and the drawn ring is not that color. Take one at 4.6:1: `check` passes it, and the ring is that color.
  *Fails today on the first half:* `check` passes 4.0:1.
- **T-3, the text input's focused edge is `palette.focus`,** read the way T-1 reads the ring.
- **T-4:** `bad_numbers_tokens.rs`'s `NEVER_READ` list (line 162) names `palette.focus`. It fails on purpose once the
  ring reads it, and the entry is removed.
- **Unchanged and still passing:** the tests that pin every ring's color, `every_ring_color_is_what_it_was_before_the_rule_moved`
  in `style.rs` (the 22 stock themes and the eight presets) and `every_toast_ring_color_is_what_it_was_before_the_rule_moved`
  in `toast.rs` (the 22 stock themes); and P11's frozen list, because a deprecated item is not removed until 0.78.

### For the 0.75 migration guide

- If you set `focus.ring_color`, set `palette.focus` instead, and run `check`.
- If you read `focus.ring_color` to draw a focus ring of your own, read `palette.focus`.
- Replace `FocusTokens::new(w, o, c)` by copying a preset's `focus` and setting its `ring_width` and `ring_offset`.
  The color goes in `palette.focus`.
- **If `check` now reports `focus` on your palette:** that color was never drawn. snora drew black or white in its place.
  Choose a focus color of 4.5:1 or more.

**Correspondence:** none ahead of 0.75. An application that sets `ring_color` gets a compile warning; nothing is broken
now. The 0.75 guide carries the change, and a letter goes only by the correspondence bar.

---

## Questions for the owner

- **Q-1. One field, `palette.focus`.** `ring_color` is deprecated in 0.75 and removed in 0.78. **Suggest: yes.**
- **Q-2. One threshold, 4.5:1:** the check's focus floor rises to the floor already used when drawing, so no pixel moves.
  **Suggest: yes.**
- **Q-3. `FocusTokens::new` is deprecated with `ring_color`.** `TargetTokens::new` and `Elevation::new` stay as
  recorded. **Suggest: yes.**
- **Q-4. D-3 and D-4 reopen at 0.75** and are re-earned at 0.80 at the earliest. **Suggest: accept.** It is recorded
  for your 1.0 judgment, and is not a gate on it.

---

## The owner's ruling (2026-12-18), verified against the principles

**"Yes to Q-1 to Q-3. Q-4 is accepted."** Each was checked again, against the source on `main` at `ab8405c`.

- **V-1, Q-1 (one field), holds.**
  - *Nobody can misunderstand:* the color set is the color checked and the color drawn.
  - *Robust:* the presets keep filling `ring_color` with `palette.focus` until it is removed. A read of the deprecated
    field on a preset returns the color drawn, so nothing moves under an application before it acts on the warning.
  - *Earlier rulings:* no public item is added (0.71's P1).
- **V-2, Q-2 (one floor, 4.5:1), holds, and now holds everywhere.**
  - Every design-path ring is drawn over a surface the check measures:
    - buttons and chips over `background` (`button.rs:87, 331`, `chip.rs:304, 448, 482`);
    - the notice's buttons over `surface` (`notice.rs:240, 260`);
    - `snora::design::control` over `background` (`control.rs:284`);
    - the text input's focused edge over `background` (`form.rs:178`).
  - So "a focus color the check approves is the one drawn" is true of every ring, not only of most.
  - *Safe:* the ring stays above WCAG's floor, and a low-vision reader keeps the ring snora has drawn since RFC-114.
  - **It also brings the ring in line with the owner's 0.71 ruling, "reported rather than silently repaired".** Today a
    focus color under 4.5:1 is replaced when drawn, and nothing reports it. From 0.75 the check reports it. The
    replacement stays as the safety net for a background no check has seen.
- **V-3, Q-3 (`FocusTokens::new` deprecated), holds. One sentence was corrected.**
  - P-3 said "one way to build one remains". A struct literal also builds `FocusTokens`, because it is not
    `#[non_exhaustive]` (found by this proposal), as `Spacing`, `Radius` and `Typography` are built.
  - That is Rust's, for every exhaustive group, and not a way snora adds. P-3 and the review now say so.
  - **`#[non_exhaustive]` is not added** at 0.78. It would be a hardening with no trigger (2026-11-28), and it would
    make `FocusTokens` unlike the three groups it resembles. *Less is more.*
- **V-4, Q-4 (D-3 and D-4 reopen), holds.**
  - *Predictable:* the reset is made in the 0.75 commit that changes what `ring_color` means, as the covenant requires.
    The gates are re-earned at 0.80 at the earliest, two minors after the 0.78 removal.
  - The design gates read two of eight (D-7, D-8) until then. D-7 is due again at the 0.74 cut.
  - *Not by initial cost:* the gates are evidence for the owner's 1.0 judgment, not the judgment.
  - It agrees with S-24, still open, under which the frozen surface is all public items of `snora-design`.

## Review against snora's principles

- **Nobody can misunderstand:** one field and one floor. What you set is checked, and what is checked is drawn.
- **Safe:** no check approves a color it does not draw. No preset or stock theme changes in pixels.
- **Robust:** an application that sets or reads `ring_color` gets a warning at every use for three minors.
  - **The one change it can miss:** an application that ignores warnings stops having its `ring_color` drawn at 0.75.
    That is the defect being closed, and the guide names it.
- **No two ways:** one field for the color, and no constructor of snora's beside the copy and set the book gives.
- **Less is more:** this removes one field and one constructor, and adds nothing.
- **Predictable:** each version is named: deprecated in 0.75, removed in 0.78, gates re-earned at 0.80 at the earliest.
- **Not by initial cost:** it takes a reset of two 1.0 gates rather than keep a check that approves what it never draws.
- **Earlier rulings, checked:**
  - 0.71's P1 ("say it", no new report): kept. No public item is added.
  - 2026-11-28 (hardening needs a trigger): only the constructor whose trigger fired changes.
  - The covenant's reopening obligation: stated here, and applied in the same commit as the change.
  - RFC-114's ring rule: kept as it draws.
- **ABDD:** the default (every preset) draws exactly what it drew. A palette of one's own now gets a ring that is checked.
