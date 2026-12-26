# RFC-160 — A long toast loses its end, and a toast hides what the reader is on

**Status.** Done — shipped v0.77.0. **Accepted 2026-12-24 (owner): "Yes to the two."** Q-1 to Q-3 as suggested. Unit 0:
`rfcs/handoffs/160-a-long-toast-loses-its-end-and-hides-what-the-reader-is-on/unit0-handoff.md`. Proposed 2026-12-24 (architect).
**Amended 2026-12-26 after Unit 0 (owner): "Your suggestions are accepted."** Where the amendment and the text below it differ, the amendment holds. Units 1 and 2:
`rfcs/handoffs/160-a-long-toast-loses-its-end-and-hides-what-the-reader-is-on/units1-2-handoff.md`.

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

## Amended after Unit 0 (2026-12-26)

Unit 0 found that R-1 and R-2 work, and that moving aside alone is not enough: at large text a toast can be as tall as the window. The best way of moving still left a focused control covered, wholly or partly, in many cells.

| 288 cells: window, text step, position, number of toasts, direction | Cells with a covered control or ring | Lowest stack, 480 × 640 at 200 % |
|---|---|---|
| The stack moves along the side of the window | 178 | 241 px |
| The same, and no stack is ever taller than a third of the window | 0 | 195 px |
| **The same, and it is shortened only when no move clears the control** | **0** | **241 px** |

**R-2, corrected: the title scrolls with the text.** The mark and the × stay in sight. A title that stays leaves no room for the message at 320 × 480 and 200 % text. The stack answers Page Up, Page Down, Home and End for the toast that has focus.

**R-3, made exact:**
1. **The stack moves down or up its side of the window,** by the least distance that clears the focused control and its ring.
2. **Only if no such move clears it, the stack is made shorter:** no taller than the larger of the two spaces above and below the control. Its text then scrolls, and a toast that no longer fits waits, by the rule for a stack that is too
   tall for the window (its time does not run). When focus leaves, all of it comes back.
   - **A space is room only if a toast can be read in it:** the title and two lines of the message, with the padding, or the whole toast if that is less. **If neither space is, the stack stands at its own place, no taller than half the window.**
     *(Made exact 2026-12-26, from the review of Unit 2.)* The case is ordinary, and not rare as Unit 0 took it to be: a text editor that fills the page is one control as tall as the page. Without this, a short error became 0 to 9 px tall for as
     long as the person typed. Such a control is partly covered, as it is today, and never wholly.
   - **The limit is never more than half the room less the ring's reach.** *(Added 2026-12-26, from the second review of Unit 2.)* In a low window with large text (360 px high at 200 %), a readable toast is taller than that half; the stack at its own place then
     covered the whole control. With this limit one side of the control's ring is always seen (0 of 29 232 readings hidden; 541 of 26 352 before).
3. **It moves at once, with the press. While a key is held down it stays, and moves when the key is released.** There is no timer.
4. **The pointer holds the stack still, in place and in height, from when it moves on it until it leaves or a key is pressed.** While a pointer button is down on it, nothing moves it.

**Points 3 and 4 correct what the review proposed,** found when each point was checked against the owner's principles:
- **The review had the stack move after focus had rested for 150 ms.** The control was then covered at first (43 % in the scene measured), and cleared only by a timer. On Wayland such a wake-up can come about 2 s late. A reader who
  pressed Tab and then Enter could still press what they could not see. Moving at once needs no timer, and measured on the same scenes no control is covered after its own press. A held Tab moves the stack once or twice, as the timer did.
- **"The pointer was used last" did not cover a toast that arrives under a pointer at rest.** The pointer had not come to the toast, and the toast still held still over the control. Now only a movement on the stack holds it.

**What can still be covered, and is said in the book:** a control that focus passes while a key is held down; a control that the application focuses while the reader's pointer holds the stack, until a key is pressed; and a part of a control so tall that neither space beside it
has room for a toast (point 2).

## What was weighed and not chosen

- **Growing without scrolling.** At 200 % text it helps, and a longer message is still cut.
- **Scrolling without growing.** At 200 % text the column holds about three words a line. That can be scrolled and is still hard to read.
- **Scrolling the page to clear the control.** It does nothing for the header, which does not scroll, and that is what the default place covers.
- **Moving the stack to the other side of the window.** It is a long jump, away from where the reader learned to look, and it can cover something else.
- **A stack never taller than a third of the window** (Unit 0). It clears every control too, and shortens every long message for good, also when nothing is beneath it.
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
