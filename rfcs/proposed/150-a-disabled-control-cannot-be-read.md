# RFC-150 — A disabled control cannot be read

**Status.** Proposed 2026-12-12 (architect), for the owner's ruling before 0.72 begins.
**Raised.** By RFC-146's amendment A and the 0.71 scope's Q-6 (accepted by the owner 2026-12-11): a disabled
`radio_group` is legible since 0.71, and the checkbox, toggle, select and slider follow in 0.73.
**Release target.** Measured during 0.72, built in **0.73**.

---

## The finding

**snora dims a disabled control until many people cannot read it.** Each colour is multiplied by 0.45
(`snora-widgets/src/form.rs`, `Colors::dimmed`; `snora-style/src/button.rs`, `disabled_alpha`).

| Measured (RFC-146 Unit 0, ten themes) | Contrast |
|---|---|
| Labels of the checkbox, toggle and select | 2.44 to 4.43 |
| Fills of the box and the switch, on the presets | 1.99 to 2.90 |
| The select's card and chevron | 2.12 to 3.77 |
| The slider's parts | about 2 to 3.7 |

- **WCAG exempts disabled controls, and the exemption does not help the reader.** A person with low vision meets a faded
  "Remember me ✓" and cannot tell what it says, or whether it is on. They need to know both, to know what to change
  first.
- **Since 0.71 one panel can show two looks.** In a disabled settings panel, the radio group is legible with a slash and
  the checkbox beside it is faded. The book says so, until 0.73.

## Proposal

**R-1. One rule, in one sentence: a disabled form control is drawn at full strength, with a slash across the part that
you would operate.**

| Control | The part with the slash | What still shows its value |
|---|---|---|
| Radio option (0.71, unchanged) | the ring | the dot, in pieces beside the slash |
| Checkbox | the box | the tick |
| Toggle | the thumb | which end the thumb is at |
| Select | the chevron | the chosen text |
| Slider | the thumb | where the thumb is, and the filled track |

- The slash is snora's own glyph (RFC-145), already drawn for the radio.
- **The colour is the enabled control's,** as it is for the radio. The slash says "not available", not the colour.

**R-2. The label is held at the preset's muted text level,** at least 4.5:1, as an unavailable radio option's is. The
lines and fills that show the value hold 3:1, as enabled ones do.

**R-3. The value is readable while disabled.** On and off, checked and unchecked, differ in shape and not only in
colour.

**R-4. Nothing moves.** The size, the pointer target and the layout are the same enabled and disabled.

**R-5. The alpha is removed from the form controls,** not kept beside the new look. `Colors::dimmed` goes.

**R-6. The behaviour does not change.** No Tab stop, no key, no click, no hand pointer (the keyboard ruling of
2026-11-04: there is nothing to reach).

**R-7. The application says why,** in text beside the control. snora cannot know the reason. The recipe *An option that
cannot be chosen yet* is widened to cover all five.

**R-8. The sweeps hold it.** The disabled form controls leave the exemption list and are measured as the enabled ones
are.

### The risk to settle first: a slash in a box can read as a tick

**An unchecked, disabled checkbox would be an empty box with a diagonal line in it.** Some people mark a paper form that
way to mean "yes". If a reader takes it for "checked", the new look says something false, which is worse than a faded
box.
- The slash runs from top left to bottom right, and the tick's long stroke runs the other way. That may be enough, or
  not.
- **So Unit 0 draws an alternative for the checkbox,** and you see both before anything is built.

## What this RFC does not cover: the other dimmed controls

Until now I wrote "the other four disabled controls". **That was too narrow.** These are dimmed too:
- `design::button` in its variants, by the same 0.45;
- the chips, by 0.45 to 0.5, at 1.5 to 2.0:1 as drawn (the result-card recipe);
- iced's own `text_input`, which snora themes but does not draw.

**After 0.73, a panel with a legible disabled checkbox can still end in a faded "Save".** The slash rule does not reach a
button, because a button has no mark: the label is the whole control. A legible label with the fill removed looks like
the `ghost` variant at rest, which is enabled. So a button needs a design of its own (Q-3).

## Unit 0 (dev team, during 0.72: a measurement, no change promised)

1. **Crops,** at 100 and 200 % text, of each of the four controls disabled:
   - the look in R-1, and one alternative (for the checkbox, one whose mark cannot be taken for a tick);
   - in each value (off and on; a select with and without a choice; a slider at its start, middle and end);
   - each beside the same control enabled, on all eight presets and two stock themes on the engine path.
2. **A mixed panel:** all five controls disabled together, as a settings page would show them, and the same panel
   enabled.
3. **The same crops in grey,** to see whether the state and the value survive without colour.
4. **Contrast of every part,** on both renderers.
5. **Right to left,** for the toggle, the select and the slider.
6. **Today's numbers for a disabled button (each variant), chip and `text_input`,** and crops of two ideas for a button.
   This is for Q-3 only.

The review puts the crops in front of you. **You rule on the look, then Unit 1 gets its handoff.**

## Questions for the owner

- **Q-1. The rule in R-1: full strength, with a slash across the part that you would operate.**
  **Suggest: yes,** as the candidate to measure. One sentence covers five controls, and it is the look you accepted for
  the radio.
- **Q-2. Who rules on the final look?** **Suggest: you, from Unit 0's crops.** The checkbox risk is about what a person
  understands, and a measurement cannot answer it.
- **Q-3. Disabled buttons, chips and text inputs.** Three ways:
  - **(a) In 0.73 too.** One look everywhere at once. But nobody has a design for a button yet, so 0.73 would wait for
    one.
  - **(b) Measure now, rule later.** The four land in 0.73 as promised. Unit 0 also measures the buttons, and you rule
    on them at its review, with a release number. The book states the difference meanwhile.
  - **(c) Leave them dimmed for good,** and say so.
  - **Suggest: (b).** (c) is the unkind one: a person who cannot read a faded "Save" does not know what they could do.
    (a) holds back four finished controls for one unfinished design.

## Review against snora's principles

| Principle | This RFC |
|---|---|
| **Kind to the elder and the visually impaired** | Their labels go from 2.4 to at least 4.5:1, and the value can be read |
| **Nobody can misunderstand (end user)** | One mark for "not available" in all five. **The open risk is the checkbox,** above. The other open gap is the button (Q-3) |
| **Nobody can misunderstand (developer)** | Ends the exception that the book states now. No new API: `disabled` draws differently, and nothing else |
| **No two ways, no debt** | The alpha is removed from the form controls |
| **Nothing silently breaks** | Nothing stops compiling. **Screenshots of disabled controls change,** which the CHANGELOG and the 0.72 letter say in advance |
| **Keyboard** | Unchanged |
| **Correspondence cost** | None of its own. The 0.72 letter carries it |

**The honest alternative is to do nothing,** which WCAG allows. It would leave the mixed panel in place, and the text
unreadable for the people snora puts first.
