# Developer handoff — RFC-164 Unit 0: an open menu closes with nothing to wire, measured, with a prototype

**Governing RFC.** [RFC-164](../../accepted/164-an-open-menu-closes-only-if-the-application-remembers.md), accepted by the owner 2026-12-27, with A-1.
**Scheduled.** 0.78 if it is ready, after RFC-162. It does not hold the cut (ROADMAP, "Now").
**You can start now,** but RFC-162's Unit 1 comes first if you cannot do both. Base the prototype on that unit's branch, since both change `menu_anchor.rs`. Nothing lands from this unit: no push, no commit on `main`.

## 1. First, the question that may stop it

**Can the reader always get out?** With the page covered and no `on_close_menus`, take applications that exist: one whose title toggles, one whose title only opens, one that ignores the message (`_ => {}`, as `starter` does for its other
actions), and one that refuses it while a dialog is up. For each: Escape, a press outside, and the title. **If any of them leaves a reader with a covered page and an open menu, say which and stop there for that way.** Today that page is live.

## 2. The header menu's message (A-1)

Compare them on the four applications above, with two Escapes in one batch, an Escape and a press in one batch, and a held Escape:

| Way | What to find out |
|---|---|
| `MenuPressed`, at most once until the application has rebuilt | whether "until it has rebuilt" can be known surely; what its documentation would have to say |
| a new `MenuAction`, for a menu that was left | the enum is exhaustive, so a `match` without a wildcard stops compiling, which tells its author. One with a wildcard says nothing and closes nothing: what happens to its reader? |
| a better one, if you find it | the same |

**Do not choose.** Give the table filled in, and your suggestion.

## 3. The prototype

- **The select first:** it publishes its own `on_open_change(false)` for a press outside, the page is covered while its list is open, and nothing depends on section 2.
- **Where `on_close_menus` is set, nothing changes:** the same messages, the same count, for the tests of today.
- **How the engine learns** that the open list has a message of its own. No public name.
- **Focus:** what the menus guide promises with `on_close_menus` (focus goes back to the title after Escape, and after an item is chosen) holds without it too, or say what does not.

## 4. Measure

- Two lists open at once. A list in a dialog, and in a sheet. Another menu's title pressed while one is open (today, with `on_close_menus`, that press closes and does not switch).
- An application that leaves the page live on purpose: what it loses.
- A context menu by `render_menu`, and content of the application's own in `header_menu`: whether there is a message to send, and what Escape does there today without `on_close_menus`.
- Every example that shows a menu or a select and does not set `on_close_menus`.

## Not to do

- No setting. The book is not touched; list the lines that would change.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc164-unit0/README.md`, with `evidence/`.
