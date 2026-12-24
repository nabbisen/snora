# RFC-160 — A long toast loses its end, and a toast hides what the reader is on

**Status.** **Accepted 2026-12-24 (owner): "Yes to the two."** Q-1 to Q-3 as suggested. Unit 0:
`rfcs/handoffs/160-a-long-toast-loses-its-end-and-hides-what-the-reader-is-on/unit0-handoff.md`. Proposed 2026-12-24 (architect).

**Raised.** By 0.77's scoping (2026-12-24), which drew the surfaces that no crowded scene covers. The scope is accepted by the owner the same day: "Yes to all."

**Release target.** 0.77. **It is the first thing in 0.77, and 0.77 is not cut without it.**

---

## The findings

Measured on `main` at `b0ed42a`, 2026-12-24, tiny-skia, with CI's fonts. Probe, figures and pictures: `.git-exclude/tasks/architect/scope077-evidence/`.

### F-1. The end of a long message is cut, with no sign of it

A toast is 340 px wide, or 360 with its mark, **at every text size**. Large text makes it tall, and one taller than the window is cut at the bottom of its box. The longest message that is whole, under a
title of five words, on the design path (counted in steps of 5 words; the engine path is within 10 words of it):

| Window | 100 % text | 125 % | 150 % | 175 % | 200 % |
|---|---|---|---|---|---|
| 800 × 600 | 160 words | 85 | 50 | 40 | **20** |
| 480 × 640 | 175 | 95 | 55 | 40 | **25** |
| 320 × 480 | 75 | 40 | 20 | 10 | **5** |

- **It is worst for the readers who enlarge text,** and for errors, whose message says what went wrong and what to do.
- **Nothing says that there is more.** The text stops, sometimes through the middle of a line.
- `04-toasts.md` has named the cut since 0.69 as a detail of the stack. It was never measured at large text.

### F-2. A toast hides the control that the keyboard is on

An ordinary page: a header with two menus and two buttons, a side bar of three items, four rows of two buttons. Tab goes through all 15 controls, and each was compared with the toasts' boxes:

| Error toasts | Window | Text | Wholly hidden when focused | Partly hidden |
|---|---|---|---|---|
| 1 | 800 × 600 | 100 % | 0 | 4 |
| 1 | 480 × 640 | 100 % | **1** | 3 |
| 1 | 800 × 600 | 200 % | **3** | 9 |
| 3 | 800 × 600 | 150 % | **4** | 7 |

- **An error toast stays until it is closed,** and the default place, the top end corner, is over the header's end controls.
- **Enter presses the hidden control.** The reader sees neither the control nor its ring.
- The book names it as a limit (WCAG 2.4.11, Focus Not Obscured, level AA).

## Proposal

> **A toast shows its whole message, and never hides the control the keyboard is on.**

**R-1. A toast's width grows with the text,** as a sheet's does: its width at 16 px body text, in proportion, up to the window less its margins. At 100 % text it does not change by a pixel.

**R-2. What still does not fit scrolls inside the toast.** The mark, the title's start and the × stay in sight. With focus on the ×, Page Up, Page Down, Home and End scroll it, as they do in a menu drawn inside the page. Its
time does not run while the reader is on it, as today.

**R-3. The stack steps aside when the focused control is beneath it.** It moves along its own edge, by the least distance that clears the control and its ring, and goes back when focus is elsewhere.
- It never moves while the pointer is on it: a reader about to press the × must not press something else.
- **The look is the owner's to rule, from Unit 0's pictures.**

**R-4. The crowded scenes hold it:** a long toast, and a page under toasts, at every text step, on both paths and in both directions. Each is shown failing on today's code first.

## What was weighed and not chosen

- **Growing without scrolling.** At 200 % text it helps, and a longer message is still cut.
- **Scrolling without growing.** At 200 % text the column holds about three words a line. That can be scrolled and is still hard to read.
- **Scrolling the page to clear the control.** It does nothing for the header, which does not scroll, and that is what the default place covers.
- **Moving the stack to the other side of the window.** It is a long jump, away from where the reader learned to look, and it can cover something else.
- **Making the toast fade or hide while it covers the control.** The message would be lost in place of the control.
- **Telling applications to keep messages short.** The book says it now, as a way around the fault. An error's text often comes from somewhere else.

## Units

- **Unit 0, measurement and prototype. Nothing is built before the owner has ruled on it.**
  1. R-1 and R-2 on every text step and window, with English and Japanese text, a long word, and a title of two lines: what is whole, and what a line holds.
  2. R-3: how far the stack moves, and **where there is no room to clear the control** (a wide toast in a small window). If that happens, measure what a limit on the stack's height would give.
  3. What R-1 does to F-2's table: a wider toast covers more.
  4. Pictures, before and after, for the owner.
- **Unit 1:** R-1 and R-2. **Unit 2:** R-3. R-4 goes with each.

## Checked against the owner's principles

- **Safe:** nobody presses a control that a toast hides.
- **Accessible by default:** no application has to do anything.
- **Nobody can misunderstand it:** a toast answers "too much" as a dialog and a sheet do, and a cut message can no longer be taken for the whole one.
- **Predictable:** it grows by the sheet's rule, and there is one reason for the stack to move.
- **Less is more:** no new API and no setting.

## Questions for the owner

- **Q-1.** Is the rule as quoted? *Suggested: yes.*
- **Q-2.** Does a toast grow with the text, and scroll what still does not fit? *Suggested: yes, both.*
- **Q-3.** May the stack move to clear the focused control, with the look ruled by you after Unit 0? *Suggested: yes.*
