# RFC-149 — Rows that arrive leave focus on another control

**Status.** Proposed. Unit 0 approved by the owner, 2026-12-05:
`rfcs/handoffs/149-rows-that-arrive-leave-focus-on-another-control/unit0-handoff.md`. Unit 0b approved by the owner,
2026-12-05: `unit0b-handoff.md` beside it.
**Raised.** 2026-12-04, from the third RFC-147 unit
(`.git-exclude/reviewed/rfc147-unit0c/review-result.md`, round 2, R2.2). Its scope was widened on 2026-12-05 by the
RFC-147 build (`.git-exclude/reviewed/rfc147-build/review-result.md`, rounds 1 and 4).
**Release target.** Unit 0 can run now, alongside 0.69. The build target is set when the owner has ruled Q-1, and is
no earlier than 0.70.
**Priority.** **A keyboard reader can press a control they did not choose.** Rows arriving from a feed or a
background load are enough to cause it, with no action of the reader's. If the control is a row's Delete, the press
destroys the wrong thing. That breaks WCAG 2.4.3 (focus order) in spirit, and it falls hardest on the readers the
owner's universal-design ruling of 2026-12-04 names: those who cannot see the page move under them.

---

## The finding

- **iced keeps widget state by position.** `Tree::diff_children` (`iced_core` 0.14, `widget/tree.rs`) pairs old and new
  children by index. `keyed_column` searches for one change, and treats an insert further down as an append, so it
  pairs by position too.
- **The focus flag lives in that state.** When rows are put in above the focused control, the flag stays in its slot,
  and the slot now belongs to another row. Nothing moves focus; the page simply changes under it.
- **Measured** (twenty rows added above the focused control, no press; the third RFC-147 unit, §8):

  | Where the rows went | Focus is then on |
  |---|---|
  | unkeyed column, at the start | **another row** |
  | unkeyed column, after row 1 | **another row** |
  | `keyed_column`, at the start | the same row |
  | `keyed_column`, after row 1 | **another row** |
  | a column of its own, already there | the same row |
  | a column of its own, added with the rows | **another row** |

- **The book says it today** (`keyboard.md`, "A limit: rows that arrive on their own can move focus to another row"),
  with the two layouts that keep focus. A rule that holds in two layouts of six, chosen for reasons an application
  author cannot see, is not one a reader can rely on.
- **Two limits of RFC-147 come from the same cause**, and both name this RFC:
  - a press that puts back as many controls as it took leaves focus at its place, so nothing scrolls;
  - `focus(id)` onto an input that took the old one's place, while the old one is still on the page, scrolls nothing.
- **snora already ruled one case of this, for its own chrome** (the chrome-focus fix, 0.69). A tab, side bar item or
  menu title is followed by its place and its name. Where snora cannot tell that the item is the one the reader chose,
  **nothing is focused, rather than an item the reader did not choose.** Content has no such rule.

## Where it should end up

**Focus stays on the control the reader chose, wherever the rows around it go. Where snora cannot tell which control
that is, nothing is focused, rather than another control.**
- The second sentence is the chrome rule, extended to content: one rule for the whole window.
- **Following focus never scrolls.** RFC-147's sentence stands: "Rows added around the focused control never move the
  page." A control pushed out of view keeps focus there, and the next Tab scrolls as it does today.
- **An application's own `focus(id)` always wins.** Following must never undo a move the application asked for.
- **Nothing to call.** Whatever identity snora uses, an application that forgets to provide it must not get today's
  silent defect. If it cannot follow, nothing is focused: no Enter can then press the wrong control.
- **Measured (Units 0 and 0b): the last two sentences cannot be met in full.** Twins, and inputs and editors without an
  id, carry no signal an operation can read. See "What the units found".

## What snora can see (to be confirmed by Unit 0)

| Signal | Who gives it | Follows the control? |
|---|---|---|
| A widget `Id` (`Control::id`, `text_input`, `text_editor`) | the application, optionally | **yes**, where given and unique |
| `Control`'s serial (RFC-147 F-1) | snora, always | **no**: it lives in the state, so it follows the slot |
| `keyed_column`'s keys | the application | not visible to an operation |
| The text under a control (`Operation::text`) | the application's labels | **often**: not where twins share a label ("Delete" on every row) |
| The name of a chrome item (`keeps_place`) | snora | yes, as ruled for chrome |

## The question: where identity comes from

This is the question RFC-147's unit 0c round 2 asked to be argued, not assumed. An application id is the obvious
answer, and it is an opt-in: an application that forgets it gets the defect silently. The owner's philosophy rules
that out as the whole answer.

**A. Follow the id, where there is one.** Exact, and it covers `Control` and iced's inputs alike. Alone, it leaves
every control without an id as today.

**B. A, and without an id, follow the text under the control.** The same kind of rule as chrome's names.
- If the focused place now carries another text, and exactly one focus target elsewhere carries the old one, focus
  follows it.
- If none does, or more than one, **nothing is focused**.
- Twins (the same label on every row) then lose focus instead of moving it to a twin. That is safe, but the reader
  must find their place again. Giving the control an id restores following.

**C. A, plus a list container of snora's whose key is required** (`snora::rows(items, key, view)`, with a full keyed
diff). The rows built with it cannot forget identity. A plain `column` is still a second way, and the defect stays
there unless A or B covers it.

**Not an option:** keeping position as identity and documenting the layouts. That is today, and it is the defect.

## What the units found (2026-12-05)

Reviews: `.git-exclude/reviewed/rfc149-unit0/` and `.git-exclude/reviewed/rfc149-unit0b/`. 390 cells, read by what
Enter presses.
- **Today, 206 of 390 cells press another control.**
- **A (follow an id that stays the same) is exact in every cell.** Without an id, it is today.
- **No rule without an id holds.** Six candidates were measured: B, a stricter B, "let go where the words change",
  and the chrome rule extended to content (D, in two readings of "its group"). Each either fails a one-sentence test a
  reader could check from the screen, or breaks typing that works today (D: 18 of 84 chat cells).
  - **An operation cannot tell a wrapper from a column of one,** so any "group" depends on nesting the reader cannot
    see.
  - **Twins read as before at any place.**
- **This RFC's earlier claim that "twins then lose focus" under B was wrong.** B compares only the focused place.
- **An id that is gone counts as none** (architect's ruling): `Id::unique()` in `view` keeps working as today.
- **Following an input cannot keep its caret.** The caret is in the position-paired state, and no operation reads it.
- **C is possible** from the code. A widget's own `diff` can reorder its child trees by key before iced pairs them by
  position, so every state, focus and caret included, stays with its row.

## Proposal (to be written after Unit 0 and the owner's Q-1)

**R-1. Follow.** By the identity Q-1 rules, after a rebuild with no press and no focus operation since the last frame.
**R-2. Never the wrong control.** Where the identity is lost or ambiguous, nothing is focused.
**R-3. The application's `focus(id)` wins**, including onto an input that took the old one's place (RFC-147's miss).
**R-4. Keyboard route.** No new key. Tab continues from the followed control, or, where nothing is focused, as Tab
does today when nothing is focused.
**R-5. The book and the tests.** The `keyboard.md` limit is replaced by the rule. Tests are failing first: every row
of the inventory (Unit 0, item 1), and the two RFC-147 limits this closes. Breakage rows include "follow by position"
and "follow undoes `focus(id)`".

## Unit 0 (dev team, a measurement, no change promised)

1. **The inventory, by driving, not by searching.**
   - **Changes:** rows put in above, below and between; rows taken out above; a re-sort; a swap; a filter; a control
     replaced in its place.
   - **Layouts:** unkeyed, keyed, nested, and a column of their own, already there and new.
   - **Controls:** `Control` with and without an id, `text_input` and `text_editor` with and without one,
     `design::button`, and chrome items for comparison.
   - **For each case, record** where focus lands today, and where the reader would expect it.
2. **What an operation can read at a frame:** ids; the texts under a `Control` and whether its `operate` reports them
   inside the control; whether keyed keys are reachable at all.
3. **Can snora tell a focus operation from a rebuild?**
   - For `Control`, its own `Focusable::focus` can record it.
   - For iced's inputs, say what their state exposes (`text_input`'s focus carries a time; is it readable?).
   - Without this, R-3 cannot hold for inputs, and Q-1 must say so.
4. **Twins.** In snora's examples and the book's snippets, how often is the focused control's text shared by another
   focus target? Measure by driving every focusable control.
5. **A throwaway prototype of A and of B,** each measured against item 1, with the per-frame cost at 10,000 targets
   against RFC-147's walk. RFC-147's tests must stay green.
6. **iced upstream, read only:** does anything after 0.14 change how state is paired (keys, a stable tree id)? A
   change there could make this RFC smaller.

## Questions for the owner (after Units 0 and 0b)

- **Q-1. How focus stays on the chosen control. Suggest: A.**
  - An id that stays the same keeps focus wherever its row moves. Nothing scrolls, and the application's `focus(id)`
    wins.
  - Without such an id, as today.
  - A debug-build warning where snora cannot tell, naming the fix. snora's chrome is exempt, twins are reported first,
    and snora's own examples get ids.
  - The book states the limit plainly.
  - **It is an opt-in, and the reader of an application without ids is not protected.** Q-2 is the answer for rows.
- **Q-2. A list of snora's that keeps each row's state with its key** (the key required). **Suggest: yes, a unit, then a
  build.** It gives identity with no id at all, twins and inputs included. A plain `column` remains a second way; the
  book teaches the list for rows that change.
- **Q-3. When. Suggest:** A, the warning and the book alongside 0.70, after RFC-148. Q-2's unit alongside 0.70, its
  build in 0.71.

## Correspondence

None now. The release that ships this says in its news that focus no longer moves to another row when rows arrive,
since it changes where focus lands in any application whose lists update.
