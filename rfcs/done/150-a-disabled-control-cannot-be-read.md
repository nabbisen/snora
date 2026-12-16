# RFC-150 — A disabled control cannot be read

**Status.** Done — shipped v0.73.0. **Accepted 2026-12-13 (owner): "Accepted."** Every question as suggested in revision 2. Unit 0:
`rfcs/handoffs/150-a-disabled-control-cannot-be-read/unit0-handoff.md`.
**The look was ruled by the owner on 2026-12-14** ("Yes. Accepted."), after four rounds of crops: A-apart, with K2 for
the checkbox. R-1, R-2 and R-3 below are amended to match. Unit 1 (the build, 0.73):
`rfcs/handoffs/150-a-disabled-control-cannot-be-read/unit1-build-handoff.md`.
Proposed 2026-12-12 (architect). **Revision 2, 2026-12-13,** after the owner asked for a careful check
against their philosophy ("almost accepted"). The pass changed R-1, R-6's argument, Q-1 and Q-3, and added two
alternatives. See "What the check changed" at the end.
**Raised.** By RFC-146's amendment A and the 0.71 scope's Q-6 (accepted by the owner 2026-12-11): a disabled
`radio_group` is legible since 0.71, and the checkbox, toggle, select and slider follow in 0.73.
**Release target.** Measured during 0.72, built in **0.73**.

---

## The finding

**snora dims a disabled control until many people cannot read it.** Each color is multiplied by 0.45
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
- **The commonest case is a panel, not one control:** settings that depend on a master switch ("Enable
  notifications"), all disabled together. It mixes every kind of control, and usually ends in a button.
- **Since 0.71 that panel shows two looks:** the radio group is legible with a slash, and the checkbox beside it is
  faded. The book says so, until 0.73.

## Proposal

**R-1. One rule: a disabled form control is faded only as far as it stays legible, and carries a slash.** Two cues, so
that neither carries the state alone:
- **The fade that everyone already knows:** the accent is gone. The label is drawn at the preset's muted text level, at
  least 4.5:1. The marks are drawn in a neutral color, at least 3:1, as an enabled mark's outline is.
- **A shape:** the slash, snora's own glyph (RFC-145), **at one size on every control,** the radio's (1.25 em),
  **on the control's mark, where the value is not; where it crosses a fill, it is cut out of the fill** (amended
  2026-12-14; it was "centred on the control's mark"). A slash never shrinks to fit a smaller part, and never covers
  what shows the value.
- **Filled means on, empty means off,** on every control that has an on and an off.

| Control | Off, or not chosen | On, or chosen | What shows the value |
|---|---|---|---|
| Radio option | the ring, the slash across it | **the whole disc filled, the slash cut out of it** | empty or filled |
| Checkbox | the box, the slash across it | **the box filled, the slash cut out of it; no tick** | empty or filled |
| Toggle | the knob at the start, **the slash in the empty end** | the track filled, the knob at the end, **the slash cut out of the fill in the empty start end** | which end the knob is at; the fill |
| Select | the card, **the slash in place of the chevron** (still laid out, not drawn) | | the chosen text |
| Slider | the slash on the knob | | where the knob is; the filled track |

In right-to-left layouts, the toggle's ends swap with the knob's, and the slash stays in the end the knob is not at.

**R-2. The value is readable while disabled,** by shape and not only by color: the fill of the ring, the box and the
track, and the knob's end. These hold 3:1, and the slash cut out of a fill holds 3:1 against it.

**R-3. Nothing moves.** The size, the pointer target and the layout are the same enabled and disabled. The slash is
drawn inside the space the control already has.

**R-4. The alpha is removed from the form controls,** not kept beside the new look. `Colors::dimmed` goes.

**R-5. The radio follows the same rule.** If R-1's fade is chosen, the radio's dot loses its accent in the same release.
Then five controls have one look, and the 0.71 radio is not a second one.

**R-6. The behaviour does not change.** No Tab stop, no key, no click, no hand pointer.
- This is the rule of every snora control, and of the radio since 0.71.
- A reader who sees the screen reads a disabled control there, which R-1 makes possible.
- **iced 0.14 has no screen reader support.** A reader who cannot see the screen gets nothing from any snora control
  today, enabled or not. Whether a disabled control should be focusable, so that it can be found without sight, is a
  question for every control at once. **Trigger:** iced gains an accessibility tree.

**R-7. The application says why,** in text beside the control. snora cannot know the reason. The recipe *An option that
cannot be chosen yet* is widened to cover all five.

**R-8. The sweeps hold it.** The disabled form controls leave the exemption list. They are measured as the enabled ones
are: 4.5:1 for text, 3:1 for marks.

### The risk to settle first: a slash in a box can read as a tick

**An unchecked, disabled checkbox is an empty box with a diagonal line in it.** Some people mark a paper form that way
to mean "yes". If a reader takes it for "checked", the look says something false, which is worse than a faded box.
- The slash runs from top left to bottom right, and the tick's long stroke runs the other way. That may be enough, or
  not.
- **So Unit 0 draws an alternative for the checkbox,** whose mark cannot be taken for a tick, and you see both.

## The honest alternatives

| | What it is | Where it fails |
|---|---|---|
| **A. R-1: a legible fade with a slash** (recommended) | Faded as far as legibility allows, and a slash | It is new: snora's own. Its risk is the checkbox, above |
| **B. Full strength with a slash** (revision 1) | Enabled colors, accent included, with the slash as the only cue | **In a disabled panel, every control looks enabled** but for a slash. A reader with low vision who misses the slash clicks, and nothing happens. One cue carries the state alone |
| **C. A legible fade only, no slash** | The same fade as A, with no shape | **The state is told by lightness alone,** which RFC-146 R-3 ruled out for the radio ("more than color"). It would also change the 0.71 radio back |
| **D. Do nothing** (WCAG allows it) | The 0.45 alpha | The text stays unreadable for the people snora puts first, and the mixed panel stays |

**A is the only one that every principle passes,** with the checkbox risk left open for Unit 0's crops.

## What else is dimmed: buttons, chips and text inputs

These are dimmed too:
- `design::button` in its variants, by the same 0.45;
- the chips, by 0.45 to 0.5, at 1.5 to 2.0:1 as drawn (the result-card recipe);
- iced's own `text_input`, which snora themes. Its disabled value is "exempt, not measured" today
  (`design/theme.md`).

**The commonest panel ends in a disabled "Save".** After 0.73 it would still be faded beside legible controls.

R-1 does not carry over as it stands, for two reasons:
- **A button has no mark:** the label is the whole control.
- **A disabled button may be the wrong design.** It does not say what is missing. Snora already has no disabled link,
  for that reason (`design/buttons.md`).

So these need an RFC of their own, which weighs the look and the guidance together (Q-3).

## Unit 0 (dev team, during 0.72: a measurement, no change promised)

1. **Crops,** at 100 and 200 % text, of each of the four controls and the radio, disabled:
   - **in A and in B,** and for the checkbox, an alternative whose mark cannot be taken for a tick;
   - in each value: off and on; a select with and without a choice; a slider at its start, middle and end;
   - each beside the same control enabled;
   - on all eight presets, and two stock themes on the engine path.
2. **The mixed panel:** all five controls and a button, disabled together as a settings page shows them, and the same
   panel enabled. **This is the picture that decides.**
3. **The same crops in grey, and blurred,** as reduced acuity sees them. The question is whether the state and the value
   survive without color and without sharp sight.
4. **Contrast of every part,** on both renderers.
5. **Right to left,** for the toggle, the select and the slider.
6. **Today's numbers for a disabled button (each variant), chip and `text_input`,** for Q-3's RFC.

The review puts the crops in front of you. **You rule on the look, then Unit 1 gets its handoff.**

## Questions for the owner

- **Q-1. The rule: a fade that stays legible, and a slash of one size (A), with the radio following it (R-5).**
  **Suggest: yes, as the candidate to measure, with B drawn beside it.** Two cues carry the state, and the fade is the
  one every reader already knows. A slash of one size keeps its ink, which older eyes need.
- **Q-2. Who rules on the final look?** **Suggest: you, from Unit 0's crops.** The checkbox risk is about what a person
  understands, and a measurement cannot answer it.
- **Q-3. Disabled buttons, chips and text inputs.** **Suggest:**
  - Unit 0 measures them now.
  - **An RFC for them is written during 0.73,** weighing both a look and the guidance not to disable a button that
    should say what is missing.
  - **It is built in 0.74,** a fixed release, so the end of the mismatch is known now.
  - The book states the difference until then.

## Rulings, 2026-12-13 (owner)

"Accepted." Every question as suggested:
- **Q-1:** the candidate to measure is A, a legible fade with a slash of one size, and the radio follows it (R-5).
  B is drawn beside it.
- **Q-2:** the owner rules on the final look, from Unit 0's crops.
- **Q-3:** Unit 0 measures disabled buttons, chips and text inputs. Their RFC is written during 0.73 and built in 0.74.

## Unit 0's findings (2026-12-14; `.git-exclude/reviewed/rfc150-unit0/review-result.md`)

- **The slash drawn over the mark hides the value,** which R-2 protects:
  - the radio's selected dot, in today's 0.71 look too (lost under heavy blur in 9 to 10 of 20 cells);
  - the checkbox's tick;
  - the toggle's thumb.
- **The select's slash on its chevron reads as a mouse pointer.**
- **So a second round draws two more looks before the owner rules:**
  - **A-top:** the value drawn over the slash;
  - **A-beside:** the mark clean, and a no-entry sign after the label.

  In both, the select's slash replaces its chevron. "A-faint" failed 3:1 and is out. B stays as the reference.
- **The enabled placeholder of a text input reads about 1:1** on the presets. It goes into the RFC for buttons, chips
  and text inputs (Q-3).

### Round 2 and the owner's check (2026-12-14)

- **A-top fails RFC-146's ruled "drawn as both":** a disabled group reads as "the chosen option is available".
- **A-beside fails "nothing moves".**
- **Round 3 draws A-apart,** the owner approving: *the slash is always whole and 1.25 em; it takes the place the value is
  not; where it crosses a fill, it is cut out of the fill.* The owner then rules among A-top, A-beside and A-apart.

**R-9 (accepted by the owner, 2026-12-14): the pointer over a disabled control is the "not allowed" pointer**
(`mouse::Interaction::NotAllowed`), for the five controls here. The buttons follow in Q-3's RFC. Built with the look,
in 0.73.

### Round 3 (2026-12-14)

- **A-apart holds every ruled requirement for the radio, the toggle, the select and the slider.** Nothing moves; the
  chosen option is drawn as both; the value reads.
- **The checkbox is open:** a ticked box with no tick, and a stroke in a box, may each be read as another state
  ("mixed", "marked").
- **Round 4 draws three checkbox looks.** The owner then rules on the whole look once.
- **If ruled, R-1 changes** from "centred on the mark" to "on the mark, where the value is not; cut out of a fill it
  crosses".

## Rulings, 2026-12-14 (owner): the look

"Yes. Accepted." **A-apart, with K2 for the checkbox,** as R-1's table now states, and R-9. The comparison is in
`.git-exclude/reviewed/rfc150-unit0/review-result.md`, "Round 4".

**The owner judged the two readings no number measures:**
- an empty, disabled box with a stroke might be read as "marked";
- a filled box with a bar might be read as "mixed".

The paler label, the not-allowed pointer (R-9) and the application's why line (R-7) remain alongside.

**R-9, clarified 2026-12-14 (Unit 1's review):** the pointer is "not allowed" **wherever the slash is drawn**. That
includes an unavailable option in an enabled radio group (RFC-146). **The cut-out is in the page's color,** as every
hole snora draws is (the slider's thumb, the select's card). An iced style is not told what lies behind the control.

## Review against snora's principles

| Principle | Q-1 (A, the legible fade with a slash) | Q-2 (you rule from crops) | Q-3 (buttons: RFC in 0.73, built 0.74) |
|---|---|---|---|
| **Kind to the elder and the visually impaired** | Labels go from 2.4 to at least 4.5:1, marks to 3:1. Two cues, not one. The slash keeps its size | The blurred crops put the low-vision case in front of you | The faded "Save" stays for two releases more, with an end date |
| **Nobody can misunderstand (end user)** | A disabled control no longer looks enabled (B's failure). **Open:** the checkbox slash, settled by the crops | A person's reading is judged by a person | Two looks until 0.74, stated in the book |
| **Nobody can misunderstand (developer)** | One sentence covers five controls. No new API: `disabled` draws differently, nothing else | — | The book says which controls are legible and from when |
| **No two ways, no debt** | The alpha goes from the form controls. The radio follows, so 0.71's look is not a second one | — | Named debt with a release number |
| **No opt-in trap** | None: every application gets it | — | — |
| **Nothing silently breaks** | Nothing stops compiling. **Screenshots of disabled controls change, the radio's included,** and the 0.72 letter says so in advance | — | Said in advance in the same letter |
| **Predictable rules** | One rule, and one slash size, for every control | — | A fixed release, as Q-6 of 0.71 had |
| **Keyboard** | Unchanged (R-6), and the reason no longer rests on "nothing to reach" | — | — |
| **Correspondence cost** | None of its own. The 0.72 letter carries it | — | The same letter |

**Consistency with 0.71's Q-6:** there, kindness came first and the remaining mismatch got a fixed release (0.73).
Q-3 now does the same, with 0.74. Revision 1 left the button's date open, which was inconsistent.

## What the check changed (revision 2)

| Item | Revision 1 | Revision 2, and the principle that changed it |
|---|---|---|
| R-1, the look | Full strength, enabled colors, slash only | **A legible fade with a slash.** Against the commonest case, a disabled panel, full strength made every control look enabled, with one small cue (*nobody can misunderstand*; *kind to low vision*: one cue missed is a failed click) |
| The slash's size | "Across the part you would operate", which a toggle's thumb or a chevron makes small | **One size, the radio's, on every control** (*a mark's ink never shrinks*; *predictable*: "the part you would operate" read two ways for a toggle and a select) |
| The radio | Unchanged | **Follows the same rule** (R-5), so 0.71's look is not a second one (*no two ways*) |
| R-6's argument | "There is nothing to reach" | **The rule of every control; iced has no screen reader; a trigger for revisiting.** The old argument did not hold for a reader who cannot see the screen |
| Q-3 | "Rule later, with a release number" | **RFC during 0.73, built in 0.74,** and it weighs not disabling a button at all (*predictable*; consistent with 0.71's Q-6) |
| Alternatives | Only "do nothing" | **A, B, C and D compared,** each with the principle it fails |
| Unit 0 | Crops, grey | **Also blurred crops, and the mixed panel with a button** as the picture that decides |
