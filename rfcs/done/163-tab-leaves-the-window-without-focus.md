# RFC-163 — One press of Tab leaves the window with nothing focused

**Status.** Done — shipped v0.78.0. Accepted 2026-12-27 (owner): "Accepted." Q-1 and Q-2 as suggested. Unit 1: `rfcs/handoffs/163-tab-leaves-the-window-without-focus/unit1-handoff.md`. Proposed the same day (architect).

**Raised.** By knotra, 2026-12-27: it keeps its own Tab because snora's stops at the ends, and asks for `traverse`, which goes in 0.80, to stay under some name.

**Release target.** 0.78 if it is ready, and **before 0.80**, which removes `traverse`. **It does not hold the cut.**

---

## The finding

**Tab on the last control takes focus away and gives it to nothing.** No ring is drawn anywhere, and Enter presses nothing. The next Tab starts at the first control. Shift+Tab on the first control does the same the other way. In an open dialog it happens inside the dialog.

**The reason for this rule has gone.** It came with RFC-116, and `traverse`'s documentation gives the reason: "a wrap would trap a keyboard user inside whichever group they were in". That was so when the move could be one group among others. Since 0.77 the move is always over the whole window: `render` answers when it fills the window, and `answer_tab` wraps the whole view of any other. Nothing in the window is outside the group, so there is nowhere for focus to leave to.

**It makes an application write its own Tab.** knotra did, for two rules:
1. **It wraps at both ends.** This is the finding above.
2. **After a button disables itself, Tab goes on from there.** snora has done this since 0.75 (RFC-157), with one gap: when that button was the last control, the next Tab goes nowhere.

## Proposal

> **Tab goes round: after the last control comes the first, and Shift+Tab goes back the same way.**

**R-1. While anything in the window can take focus, a press of Tab or Shift+Tab leaves something focused.** The order and the starting points do not change. Only the two ends do.
- **It holds for every starting point:** a focused control, a clicked one, and one that was disabled while it had focus.
- **In a dialog or a sheet it goes round within what covers the page,** as Tab is already limited to that. It is also what the WAI-ARIA practices ask of a modal dialog.
- **With one control, it stays on it.**

**R-2. There is no setting,** and no second function for applications to move focus with.

**R-3. `traverse` goes in 0.80 as planned.** It runs the same operation, so it goes round too until then.

**Nobody is trapped.** Leaving a dialog is Escape's work and does not change. A widget that takes Tab for itself still keeps it. The window's own way out is the system's.

**A-1, found by a trial of R-1 on 0.77.0 (architect, 2026-12-27): a toast that is alone in its window.** A toast waits while its × has focus. Until now a second Tab let go of it, and the toast then ran out. When the × is the only control
in the window, Tab now stays on it, and the toast waits until it is closed or the reader clicks elsewhere. That is the rule for one control, and it is the safe side: nothing goes away while a reader is on it. With any other
control in the window, Tab moves on as before. Nothing else that was tested depends on the press that focused nothing.

## What was weighed and not chosen

- **Keep `traverse`, or offer the operation to applications** (what knotra asks first). There would be two ways to answer Tab, and every application would go on meeting the press that loses the ring. knotra says that having the rule in snora suits it as well.
- **A setting for the ends.** An application would have to know of it to give its readers a ring.
- **Leave it.** iced's `focus_next` does the same, but iced's is a tool for an application to build on, and snora's Tab is the finished behaviour.

## Units

- **One unit:** R-1, with these tests: every starting point at both ends; a page, a dialog, a sheet, a menu and toasts; one control; none; a window wrapped in `answer_tab`. The test that holds today's rule
  (`tab_past_the_last_control_leaves_the_group_for_one_press_then_starts_again`) is turned round, not deleted. The book says "does not wrap" in the keyboard and accessibility guides and in the accessibility boundary page.

## Checked against the owner's principles

- **Accessible by default:** a keyboard reader always sees where they are.
- **Predictable:** one rule with no exception at the ends. ↓ and ↑ in a menu, Ctrl+Tab and F6 already go round.
- **No two ways to do one thing:** knotra's own Tab can go, and no function is kept for it.
- **Less is more:** no new name, and no setting.
- **Correspondence:** knotra is answered. The others read it in the migration guide.

## Questions for the owner

- **Q-1.** Does Tab go round at both ends (R-1)? *Suggested: yes.*
- **Q-2.** Does `traverse` still go in 0.80, with no replacement for moving focus from `update` (R-2, R-3)? *Suggested: yes.*
