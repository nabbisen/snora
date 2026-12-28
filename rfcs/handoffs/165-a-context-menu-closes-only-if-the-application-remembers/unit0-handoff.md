# Developer handoff — RFC-165 Unit 0: a context menu asks to be closed, measured, with a prototype

**Governing RFC.** [RFC-165](../../accepted/165-a-context-menu-closes-only-if-the-application-remembers.md), accepted by the owner 2026-12-28.
**Scheduled.** 0.79 (ROADMAP, "Next").
**Start when RFC-164 has landed,** on that `main`. Nothing lands from this unit: no push, no commit on `main`.

## The question that may stop it

**Can the cover of RFC-164 answer for a menu in a layer too?** That menu is drawn in place, so the cover that takes the pointer from its layer would take it from the menu's own items. **If it needs a second way beside that cover, stop and report** what that way would be, and what it costs.

## Prototype, if it can

A `render_menu` that is open, in `context_menu` and in `header_menu`, by F-1, F-2 and F-5 of RFC-164:
- a press outside it and Escape publish `MenuCloseRequested`, where the application has set no message, and go no further;
- after an ask that was not answered the page is live, and Escape still asks;
- **`escape.menu` alone keeps its work for Escape here,** since it closes this menu today. A press then still asks.

## Measure

- **Four readers:** pointer, touch, keyboard only, and one whose application ignores the message. For each: is there always a way out?
- A toast above; a dialog opened over the menu; a context menu and an open header menu together.
- **The application's own content** in the two slots, with a `render_menu` inside it: which press is outside?
- What an application loses that leaves the page live under its context menu on purpose.
- Where focus is after the menu closes, today and with the prototype.

## Not to do

- No setting. The book is not touched; list the lines that would change.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc165-unit0/README.md`, with `evidence/`.
