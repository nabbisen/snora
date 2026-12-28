# Developer handoff — RFC-164 Unit 2: the trigger of an open list keeps its focus

**Governing RFC.** [RFC-164](../../accepted/164-an-open-menu-closes-only-if-the-application-remembers.md), F-6, accepted by the owner 2026-12-28.
**Scheduled.** 0.78 if it is ready. It does not hold the cut (ROADMAP, "Now").
**You can start now,** on your Unit 1 stack, after its two corrections (`.git-exclude/reviewed/rfc164-unit1/review-result.md`). **The two units are sent together and land together.**

## What lands

> **The title or trigger of the open list stays in the keyboard's reach.** It keeps its focus and its ring, and Enter or Space on it publishes what it publishes today. Everything else beneath stays covered, and the pointer's rules do not change: a press on the trigger is a press outside the list.

For a select and a header menu, with and without `on_close_menus`, in the page and in a dialog or a sheet. **Under a modal, the trigger of a list left open in the page is out of reach,** as today.

My trial is `.git-exclude/reviewed/rfc164-unit1/f6-trial.patch`, on `23e083f7`, with its probe `zz_kb.rs`. **It shows that it works, and not how to build it:**
- `Hide` lets through the focus targets inside an open list's trigger (`OpenMenu`, then `Part::Trigger`).
- Parking takes focus from everything but that trigger. What was focused is still noted, so focus comes back after an item is chosen.
- Enter and Space reach the content while that trigger is focused. **Build this one more narrowly if you can:** in the trial the whole layer is offered the key, and only the focused control should be.

## To be prevented

**F6 does nothing under an open list,** as the book says. In the trial it moved focus from nothing. `rule_5_under_a_cover_f6_does_nothing` caught it, and does not change.

## Tests, each shown failing with its rule taken out

- **The walk of `zz_kb.rs`,** for each kind and wiring: opened by Enter, focus and ring are on the trigger, read from the frame; Enter closes; ↓ goes to the first item; after an item, and after Escape, focus is on the trigger.
- **Tab round:** trigger, items, toasts, trigger. After a click on the trigger, Tab goes to the first item.
- **A shortcut, a character and Ctrl+Enter with the trigger focused** reach nothing beneath.
- **A page control that had focus** when the application opened the list: nothing beneath is focused, Enter presses nothing, and focus comes back at the close.
- **Two lists open, a dialog, a sheet, a page's list left open under a dialog.**

## The tests that go red

With my trial, 18 did. 17 of them state that the trigger is out of reach, by a count or a premise.
- **Take back first what Unit 1 changed for that reason** (the ring tests, `pressed_ring`'s target, the thirty targets).
- **In `bars_keep_focus`, only the premise "the menu is open: nothing is focused" may change.** What the tests say about a title that was renamed, moved or removed holds as it is. If one of those fails, it is a defect of this unit.
- Give the table, as in Unit 1.

## Text

CHANGELOG, "Changed": Enter on the title and its ring are no longer among the losses. Where `on_close_menus` is set, the trigger now keeps both, and it is one more stop for Tab. The book is the architect's.

## Not to do

- No setting and no public name. Nothing for a menu in a layer: that is RFC-165.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc164-unit2/README.md`, with `evidence/`: pictures of a select and a header menu opened by Enter, both paths, light and dark, on `main` and on the tip.
