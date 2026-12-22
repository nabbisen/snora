# RFC-157 — Two faults in how a control keeps its focus

**Status.** Proposed 2026-12-22 (architect). Implementation has not started.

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
| **Robust** | The outcome no longer depends on an event's timing; the time is held by a test |
| **Correspondence cost** | No letter to every team. One reply, to arama, already ruled |
| **Not by initial cost** | The `operate` fix is as small, and is refused because it leaves half of the fault |
| **Earlier rulings** | RFC-120's and 0.69's rules for finding a control again are unchanged |
