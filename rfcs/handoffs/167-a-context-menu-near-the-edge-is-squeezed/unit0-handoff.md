# Developer handoff — RFC-167 Unit 0: a context menu placed by snora, measured, with a prototype

**Governing RFC.** [RFC-167](../../accepted/167-a-context-menu-near-the-edge-is-squeezed.md), accepted by the owner 2026-12-31.
**Scheduled.** 0.79 (ROADMAP, "Now"), and dropped from it if there is no clean form. **RFC-166 comes first** where the two compete for your time.
**You can start now,** on `origin/main`. **Nothing lands from this unit:** no push, no commit on `main`. The owner rules on it before anything is built.

## The question that may stop it

> **R-2. The keyboard's way is as easy as the pointer's.** A form that serves only the pointer is not built.

**Stop and report** if neither form serves the keyboard with nothing more to write than the pointer needs. That is a good result: 0.79 then ships without it.

## Prototype both

- **A.** The application says where: a point, or a control by its id.
- **B.** The application says nothing. snora puts the menu at the last press, or beside the focused control if a key came last.

In both, the menu is whole and in the window, by the rule that a header's menu and a select follow already. Use that code; do not write a second placing.

The architect leans to B, **if "where the reader asked" is always known when a menu opens.** Try to break that, rather than to confirm it.

## Measure, for each form

1. **How it was opened:** a right-click; a click on a "…" button; a touch; Shift+F10; the Menu key. Then: the view rebuilt between the press and the menu; and a menu opened by a late message or a timer, after the reader has pressed or moved elsewhere.
2. **Where:** the four corners and the middle; both directions; Japanese text; the five text steps; a menu taller than the window; a menu opened from inside a scrolled list, and the focused control scrolled out of view.
3. **What stays the same while it is open:** the window is resized; the text step changes; the page scrolls or is rebuilt beneath. Does the menu jump?
4. **A menu that still has the application's old empty space around it.** What does the reader see? Show the picture.
5. **What the author writes,** in full, for a list whose rows have a context menu by pointer and by keyboard. Put today's code, A and B side by side.
6. Content of the application's own in the slot, not a `render_menu`.

Say what each form costs: new public names, state that snora keeps, and lines in the example.

## Not to do

- No setting. The book is not touched; list the lines that would change.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc167-unit0/README.md`, with `evidence/`, and your own recommendation.
