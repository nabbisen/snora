# Developer handoff — RFC-160 Units 1 and 2: a toast that is read whole, and never hides the focused control

**Governing RFC.** [RFC-160](../../accepted/160-a-long-toast-loses-its-end-and-hides-what-the-reader-is-on.md), with "Amended after Unit 0" (owner, 2026-12-26). The amendment is the specification.
**Scheduled.** 0.77, and first in it: 0.77 is not cut without both units (ROADMAP, "Now").
**You can start now.** Send Unit 1 when it is ready, and go on with Unit 2 without waiting for its review.
**Start from** Unit 0's prototype, without its switches (`SNORA_R160_*`). Read the review result first: `.git-exclude/reviewed/rfc160-unit0/review-result.md`.

## Unit 1: the long toast (R-1, R-2)

- The width grows with the body text. What still does not fit scrolls: the title and the text together, with the mark and the × in place. The stack answers the page keys for the toast that has focus.
- **At 100 % text, a toast that fits keeps its pixels.** Keep Unit 0's comparison as a test.
- **Tests, each shown failing on today's code first** (R-4): a long error at every text step, in English and Japanese, on both paths and in both directions: its last line can be brought into sight by the keys and by the wheel.
- **The scroll bar can be seen:** 3:1 against each of the five fills, on both paths, in `nontext_sweep`. It is the only sign that there is more, so a toast that scrolls always shows it.
- **CI time:** the job "Rendered tests on wgpu" has little room under its 25-minute line. Report what your tests add to it and to "Rendered sweeps on wgpu", and put long sweeps in the second. If one would pass the line, propose the split in your README.

## Unit 2: the stack stands aside (R-3)

- Build the four points of the amendment. My probe of them is in `.git-exclude/reviewed/rfc160-unit0/evidence/`: `fit-prototype.diff`, `no-timer-prototype.diff` and `no-timer-rule.txt`. It is to read, not to copy.
- **A known fault in my probe:** the pointer held the stack's place and not its height, so a shortened stack grew back under the pointer. The hold covers both.
- **No timer** for the move. A key release or the window losing focus ends "held down". Show that a window that loses focus in the middle of a held key does not leave the stack waiting.
- **The position of the focus is kept in the widget's state,** not in a cell made at each `render` (your 2.4).
- **Tests, each failing first:**
  - Unit 0's 288 cells: no control or ring is covered after the press's own redraw. If that is too long for one CI job, choose the cells and say which.
  - The pointer resting on the stack, Tab to each control: none covered. The pointer moved on it, and the application moves focus: the same place and height.
  - A toast that arrives over the focused control, with the pointer at rest there.
  - A pointer button pressed on the ×, a key, then the release: the × is pressed, and nothing else.
  - Tab held down, then released: the control is clear, and the stack moved at most twice.
- **Measure and report:**
  - A control so tall that neither space beside it has room for a toast: what is seen, and from which height on.
  - A toast that is shortened after the reader had scrolled it: it keeps the reader's place as nearly as it can, when it is shortened and when it grows back.
  - Three toasts when the stack is shortened: which wait, and that they come back with the time they had left.

## In both units

- Run the drawn tests on wgpu too (one thread); Unit 0 did not.
- Change no expectation of an existing test without asking. What must be `pub` for the crates says "Not for applications".
- A CHANGELOG entry under `[Unreleased]`, in the reader's words. The book is the architect's.
- RFC-161's Unit 1 also changes `render`. Whichever lands second rebases, and runs the tests of both.
- No new API for applications and no setting. No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.
- **No push before the review.**

Send to `.git-exclude/review-request/rfc160-unit1/README.md` and `rfc160-unit2/README.md`.
