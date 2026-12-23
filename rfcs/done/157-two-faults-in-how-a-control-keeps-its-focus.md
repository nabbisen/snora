# RFC-157 — Two faults in how a control keeps its focus

**Status.** Done — shipped v0.75.0. **Accepted 2026-12-22 (owner): "Yes to both. Verify carefully each of them matches my fundamental philosophy."** Q-1
and Q-2 as suggested, verified, with amendments A-1 to A-3 ([below](#the-owners-ruling-verified)). **The check found one more
question, Q-3: accepted the same day, as suggested ("Yes. Accepted.").** Handoffs: `rfcs/handoffs/157-two-faults-in-how-a-control-keeps-its-focus/`, one per unit. Proposed 2026-12-22
(architect).

**Raised.**
- **F-1** by arama's letter of 2026-12-19: a control that is disabled while focused shows its focus again when it is
  enabled, beside the control that has focus by then.
- **F-2** by RFC-155's Unit 0 (C3-P-08, 2026-12-19): since 0.69 the side bar and the tab bar take time that grows with
  the square of their item count.

**Release target.** 0.75 (ROADMAP, "Now"). Both are fixes in `snora-interaction`'s `control.rs`. Neither holds the cut.

---

## The findings

Measured on `main` at `973af5e`, 2026-12-22, by probes that were not committed
(`.git-exclude/tasks/architect/rfc157-evidence/`).

### F-1. Whether a disabled control keeps its focus depends on whether an event arrived

A focused control is rebuilt disabled, then rebuilt enabled. In between, focus is moved to a second control, or not, and one
event arrives, or none. The numbers are the controls that show focus at the end (0 is the one that was disabled):

| | no event while disabled | one event while disabled |
|---|---|---|
| **`snora::control`, focus moved to 1** | **0 and 1: two focus rings** | 1 |
| **`snora::control`, focus not moved** | **0** | none |
| `snora::text_input`, focus moved to 1 | 1 | 1 |
| `snora::text_input`, focus not moved | none | none |

- **Two rings is arama's report, reproduced.** Enter then presses whichever control comes first, which may not be the one
  the reader is looking at.
- **The second row is new.** Even with one ring, the same two updates of an application keep focus or lose it by the
  timing of an event it does not see.
- **snora's text input already has one answer,** in every case: a disabled field lets go of focus.
- **The cause:** only `Control::update` lets go, and iced calls that for an event. A focus operation does not reach a disabled
  control either, because `operate` reports a control only while it has a handler.
- Our tests did not see it: the rig's `rebuilt` sends a redraw after each rebuild.

### F-2. Three bars, not two, take quadratic time

Each item of a bar names every other item of it, so that an item its own press renamed can be told from its neighbors
(0.69, `keeps_place`). That is n names, n times. Building and laying out one bar, best of five, release:

| Items | Side bar | Tab bar | Header's menu titles |
|---|---|---|---|
| 10 | 0.041 ms | 0.029 ms | 0.030 ms |
| 1,000 | 11.1 ms | 9.6 ms | 9.8 ms |
| 10,000 | 755 ms | 726 ms | 742 ms |
| **10,000 against 1,000** (linear is 10) | **68×** | **76×** | **75×** |

- **The header was not timed before.** The book named two bars. It is corrected with this proposal.
- **At the sizes a bar is meant for it is not seen.** It is a fault by the book's own rule: "None of these should ever grow
  superlinearly. If a regression appears […] it is a bug, not a trade-off."

## Proposal

**R-1. A control that is disabled has no focus and is not held down, from the rebuild that disables it.**
- It lets go when it is **rebuilt**, in `Control::diff`. iced calls that at every rebuild, with no event and no operation
  needed, so there is no timing left to depend on.
- `update` keeps its own check only if a case is found that needs it. Otherwise it goes: one rule in one place.
- **The application hears of it as it does today:** where the deprecated `on_focus_change` is set, the focus-lost message is
  published at the control's next update (RFC-120 R-3).
- **RFC-151 Unit 2's key press obeys the same rule.** "Cleared on being disabled" is done here, in the same place. Whichever
  of the two lands second does it.

**R-2. The book says the rule,** in the accessibility guide's focus section: *one control has focus at a time; a control that is
disabled lets go of it, and enabling it again does not give it back.* It points to the guidance 0.74 added: a button that stays
enabled and says what is missing is usually better, and it also keeps the reader's place.

**R-3. A bar names its items once.**
- One value is made per bar, in linear time, and each item takes its place from it. Each place holds what comes **before**
  the item and what comes **after** it, which says the same as "all the others, in order".
- **The rule for finding an item again does not change:** the same name; or the same place, with every other item named as
  before.
- **Prototyped:** 11.2×, 10.6× and 10.7× on the three bars; 10,000 items in 31 to 44 ms; ten items unchanged to 0.001 ms; the rule's
  own tests pass unchanged.

**R-4. The three bars join `bounded_work.rs`,** under its one bound of 20×.

## The owner's ruling, verified

**Q-1, yes: a disabled control has no focus, and enabling it does not give it back.** It holds: one sentence, and the one the
keyboard guide already prints for the text input ("made usable again it is not focused").

**Q-2, yes: `keeps_place` is deprecated in 0.75 and removed in 0.78.** It holds: two ways exist only for the policy's window, in a
crate whose docs say it is not for applications.

**Three amendments from the check:**
- **A-1. R-1 is not enough by itself, and this RFC said it was.** Its principles table claims that "the outcome no longer depends on
  an event's timing". With `diff` alone that is false **after a press:** the page has A, B, C and D, the reader presses B with
  Enter, and that press disables B:

  | | while B is disabled | B enabled again |
  |---|---|---|
  | an event came between | C has focus | C has focus |
  | no event came | not seen by anyone | **B has focus** |

  The same with R-1's change and without it. The cause is not in `Control`: after a press, the tracker (RFC-120) counts one
  control fewer and takes B for removed.
- **A-2. A bar's item is given its place, not the bar and an index** (R-3). The prototype took an index, and a wrong one would
  panic. One place per item, handed out in order, leaves no index to get wrong.
- **A-3. The deprecated `keeps_place` keeps its signature and its result,** and its note says it is still slow, what replaces it,
  and "removed in 0.78.0".

### Q-3 (accepted 2026-12-22). Where is a keyboard user after the focused control is disabled?

Measured on `main`, 2026-12-22, on the same page, with one event after the change:

| B is focused, and then | focus is on | Tab goes to | Enter presses |
|---|---|---|---|
| the application disables B | nothing | **A, the top of the page** | nothing |
| the reader's own Enter on B disables it | **C** | D | **C, which nobody chose** |

- **The first row loses the reader's place.** On a long form that is every control above, again.
- **The second row is a hazard.** Press *Save*, it disables itself while saving, and focus is on the *Cancel* or *Delete* beside
  it. One more Enter presses that. The accessibility guide gives the reason against it: "Leaving nothing focused is the safe
  answer: an inherited focus is what would let one more Enter press a control nobody chose."
- **No RFC ruled the second row.** RFC-120 ruled where focus goes when a control **goes away**. A disabled control is still there.

**Ruled: one rule for both.** *A control that is disabled lets go of focus. Nothing is focused, and the next Tab carries on
from that control:* to C, or with Shift to A. *It is the same whether the application or the reader's own press disabled it.*
- Tab already carries on this way from a clicked control (RFC-121). It is what browsers do too.
- The timing in A-1 goes as well, because the press is no longer read as a removal.
- **What changes:** after a press that disables its own control, focus no longer moves to the next one.
- **Not prototyped.** It needs a disabled control to say where it is without being a Tab stop. Unit 1's Step 0 shows that first.
- **If Step 0 shows it cannot be built soundly,** it comes back to the owner. R-1 would then ship alone, and the book would name both
  rows.

### Amended after Unit 1's Step 0 (architect, 2026-12-22)

Step 0 showed that Q-3's rule can be built: 18 cases (three layouts; the application, Enter and a click; with an event and without) that gave
five answers give one. Each of these holds the ruled sentence where a measurement found it did not reach:
- **A-4. The text input obeys it too:** Tab carries on from a disabled field.
- **A-5. A control with an application's `id` does not get focus back** when it is enabled again with no redraw between (RFC-149's following by id
  gave it back).
- **A-6. "Carries on" is the same as after a click,** so F6 also starts from the disabled control's zone. And when a dialog closes over
  a control that would have had its focus back and is now disabled, Tab carries on from there: *Save*, confirmed in a dialog, disabled while it
  saves.

**Recorded as limits:** a press that disables only **other** controls leaves nothing focused, unless the pressed control declares `keeps_focus` (RFC-120's
count rule, unchanged); and a disabled control that takes a removed one's slot reads differently in a column and in `snora::list`, safely in both.

## Alternatives

- **F-1, letting go in `operate`** (arama's suggestion, and my own triage's). It removes the second ring. **It leaves the table's
  second row as it is:** focus is kept unless an operation or an event happened to come. Probed. Not taken: the outcome
  would still depend on something the application cannot see.
- **F-1, keeping focus through a disabled spell and giving it back.** It would hold the reader's place. But it needs a rule for
  who wins when focus moved meanwhile, it would differ from snora's text input, and a control nobody can press would hold
  Enter and Space. Not taken.
- **F-2, a stated limit on a bar's size.** The performance page already says superlinear growth is a bug, and that prefabs draw
  every item they are given.
- **F-2, dropping the "all the others" half.** An item that its own press renamed would lose focus again (0.69's fix).

## Questions for the owner

**Q-1. Does a control lose focus the moment it is disabled, always (R-1)?** *Suggested: yes.* The one visible change is that
an application that disables a control and enables it again before any event no longer keeps focus on it. In a window
that is rare already, since almost any event between the two has the same effect today.

**Q-2. `snora_interaction::keeps_place` is replaced (R-3). Deprecate it in 0.75 and remove it in 0.78?** *Suggested: yes.* The
crate is published but is for snora's own crates, and `snora` does not re-export this function. The versioning policy still
applies to it, as it did to `Control::on_key`.

## Units

- **Unit 1, F-1:** R-1 and R-2.
- **Unit 2, F-2:** R-3 and R-4, and the book's two "open fault" notes closed.

They do not depend on each other. Each test is shown failing first:
- **Unit 1:** the table above, all eight cells, through the rig's `rebuilt_quiet`. The control with an event must pass before
  and after, so the test is known to tell the two apart.
- **Unit 2:** the three timings, which fail today at 68× to 76×; and the new places against the old rule **over every pair of
  short bars**, not only the examples there are today. A deliberate mistake in the order of the names must fail it.

## What changes for an application

- **Nothing to change in code.**
- CHANGELOG: two Fixed entries, and one Deprecated for `snora-interaction`.
- **arama's reply** is sent when this ships (owner, 2026-12-22). It says today that the fix is the one arama suggested, so
  it is corrected to R-1 first. Their workaround can then go.

## Review against snora's principles

| Principle | How the RFC holds it |
|---|---|
| **Accessible by default** (first) | Two focus rings mislead exactly the readers the ring is for. R-1 ends it with nothing to call |
| **Keyboard** (owner, 2026-11-04) | One place for Enter and Space at all times |
| **Nobody can misunderstand; predictable** | One sentence covers every case, and it is the one the text input already follows |
| **Clean: no two ways, less is more** | One rule in one place (R-1); one way to name a bar (R-3), the old one removed by the policy |
| **Robust** | The outcome no longer depends on an event's timing (after a press, only with Q-3's rule: A-1); the time is held by a test |
| **Correspondence cost** | No letter to every team. One reply, to arama, already ruled |
| **Not by initial cost** | The `operate` fix is as small, and is refused because it leaves half of the fault |
| **Earlier rulings** | RFC-120's and 0.69's rules for finding a control again are unchanged |
