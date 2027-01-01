# Developer handoff — RFC-167 Unit 1: a control has its context menu

**Governing RFC.** [RFC-167](../../accepted/167-a-context-menu-near-the-edge-is-squeezed.md), "The revised proposal", R-3 to R-5, accepted by the owner 2027-01-01.
**Scheduled.** 0.79 (ROADMAP, "Now"), if it is ready when RFC-166 is; otherwise 0.80. **RFC-166's Unit 2 comes first** where the two compete for your time.
**The gate is passed, 2027-01-01. You can start the build now,** on `origin/main`: see "The build". "Measure first" is done, and is kept as the record.

## Where to begin

`.git-exclude/tasks/architect/rfc167-form-e/`: `prototype-2-with-the-two-rules.patch` (on `MenuAnchor`; the environment variable `FIX` turns R-4 and R-5 on), the probes `zz_form_e.rs` and `zz_break_e.rs`, and their results. **It shows that the form works. It is not the
build:** the code is not in the repository's style, and has no public name.

## Measure first, and stop

1. **R-4 and R-5 by every way to act on the content:** click, touch, Enter, Space, a drag, a wheel. Is there an act that leaves an old press behind, or that forgets a press whose menu is still to come?
2. wgpu; both directions; Japanese; the five text steps; a menu taller than the window; the arrows in all of them.
3. In a scrolled list in a sheet; under a toast; with a select, and with a header's menu, in the same window.
4. A row that is removed, moved or disabled between the press and the menu, in a `snora::list` and in a plain column.
5. A right-click while another menu is open. By RFC-164 the first press closes that one. Say what the reader sees.
6. **What still needs `AppLayout::context_menu`?** Take the `context_menu` and `workbench` examples and the book's snippets, and write each both ways.
7. **The signature.** Propose one, with these bounds:
   - **the open state is said once:** not a flag and an optional menu that can disagree;
   - one message for asking and for closing, as a select's `on_open_change`;
   - the direction is required, as elsewhere;
   - **snora draws the card,** on both paths, with the surface and the room for the focus ring that a header's menu has; an application gives items, and need not build a scrollable;
   - the menu's items are the ones an application has today (`MenuItem`), if that can be done without a trigger that nobody needs.

   Show a list of rows, and one text input, written with it.
8. **R-5's warning.** A debug build could say once that a context menu has no control in its content. Can it tell that from a control that is disabled on purpose? If not, leave the warning out.

**Stop and report at once** if one of these has no clean answer.

## The build

**What lands:** R-3 to R-10 of the RFC ("Rulings after the gate" holds where the text above it differs); the engine and the design form; the `context_menu` example, moved to it, with no subscription of its own; the workbench's "Context menu" button, moved to it; the
CHANGELOG entry under `Added`. The slot stays, and its tests with it.

**Tests, each shown failing with its rule taken out:**

1. R-4 (a), (b) and (c), each by pointer and by key, and that a wheel, a pointer move and a click elsewhere keep a press whose menu is late. For (c): a row removed, and two swapped, in a plain column and in `snora::list`.
2. R-5: plain text, a disabled control, words with a button, a text input.
3. Whole in the window and chosen by the arrows: your matrix of 50 cells, or a part of it that fails when the placing is taken out. Say which.
4. The published `menu_id` is the one given to `context_menu`, when an item's says otherwise.
5. In a dialog, a sheet and a scrolled list in a sheet. Escape, and a press outside, ask for the menu alone.
6. One area in another; a select and a header's menu in the same window.
7. **The page beneath is covered, read from frames** (a pointer over it changes nothing), also under a toast, whose countdown goes on as it does over a select's list.
8. F6 from an open menu does what it does from a select's list.

**Stop and report** if (c) needs more than `Id: PartialEq + 'static`, or if the shared code of a header's menu or a select must change what it draws.

## Not to do

- No setting, no timer, no long press. No second placing: `place` is the one rule, and it scrolls.
- The book is the architect's; list the lines that would change. A new public function may need one line in a page for a guard to pass: put that in a commit of its own.
- No real windows. **Never touch the owner's settings.** Builds and tests go through `.git-exclude/tools/heat-guard.sh`; report duration and peak.

Send `.git-exclude/review-request/rfc167-unit1/README.md`, with `evidence/`.
