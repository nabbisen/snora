# RFC-149 — Rows that arrive leave focus on another control

**Status.** **Done: part 1 shipped v0.70.0, and part 2 (`snora::list`) v0.72.0.** Part 2's build: a frame costs about 7 % more than a column's at 10,000 controls (0.14 ms), left with a trigger (an adopter reports it, or the bounded-work step fails); a covered row is restored only where exactly one target matches its key. Accepted 2026-12-05 (owner): Q-1 A, Q-2 yes, Q-3 as suggested. Units 0 and 0b ran from handoffs the owner
approved, in `rfcs/handoffs/149-rows-that-arrive-leave-focus-on-another-control/`. The build handoffs are beside them.
**Raised.** 2026-12-04, from the third RFC-147 unit
(`.git-exclude/reviewed/rfc147-unit0c/review-result.md`, round 2, R2.2). Its scope was widened on 2026-12-05 by the
RFC-147 build (`.git-exclude/reviewed/rfc147-build/review-result.md`, rounds 1 and 4).
**Release target.** Part 1 (following an id, the warning, the book) alongside 0.70, after RFC-148. Part 2 (the keyed
list): its unit (measured during 0.69), its build in 0.72. Nothing lands before the 0.69 cut. *(Part 2's build moved
from 0.71 to 0.72 by the owner's 0.70 scope, 2026-12-07, with RFC-144 step 3.)*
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

## Proposal (accepted 2026-12-05)

### Part 1: an id that stays the same is followed (Q-1)

**R-1. Follow a stable id.** This applies at each uncovered redraw where, since the last frame, there was no pointer
press and no focus operation. If the chosen control's id is now on another focus target, focus moves to it.
- Only an id the application gave counts. A `Control` without one makes `Id::unique()` each build, and snora tells the
  two apart.
- Letting go (Escape) is read from the key, not from a state's address, which can be reused (Unit 0b).
- **It runs at each redraw, and before an operation or a key** that reaches the layer after a rebuild and before its
  redraw. Otherwise a Tab there starts from the wrong control (build, Q-4).
- **An id on two controls focuses nothing** (build, Q-3).
- **No rule second-guesses a focus that moved by itself.** A rule that left alone "focus on another state than the one
  chosen" was removed (build, B-2): nothing tested it alone, and with a list it pressed another row. Limit: a widget
  that moves focus between its own states in `update`, with no operation and no press, may be moved back.

**R-2. An id that is gone counts as none,** and focus stays where iced left it, as today. So `Id::unique()` made in
`view` keeps working, and a control replaced in its place keeps focus (the toggle of the chrome ruling).

**R-3. A focus operation or a pointer press always wins,** and becomes the new choice. `Inert` sees every operation, an
application's `focus(id)` included.

**R-4. Following never scrolls.** RFC-147's sentence stands: "Rows added around the focused control never move the
page."

**R-5. A warning in debug builds, where snora cannot tell.**
- **When:** focus is on a control without a stable id, and the focus targets around it changed.
- **What it says:** "Focus is on a control without a stable id, and the controls around it changed: snora cannot tell
  whether it is the one the reader chose. Give it an id that stays the same."
- **Not for snora's chrome:** `keeps_place` items follow the chrome rule.
- **Reported first:** a control whose words another focus target shares (twins).
- **Release builds are silent.**
- snora's own examples give ids where it fires, rather than being silenced.
- **Every focusable control snora ships can take the fix the warning names** (build, B-1). `design::button` and
  `design::chip` take `.id(Id)`. **Their return types change** to `Button`, `Chip` and `Removable`, so a caller that
  names `Element` adds `.into()` (owner, 2026-12-06; the 0.70 migration guide). A toast's × is named from its toast's id.
  The crumbs, a notice's buttons and a menu's items carry `unwarned`, and each has a limit in the book. A guard test
  fails on a new control that is none of these.
- The warning prints with `eprintln!` in debug builds only. A logger would hide it from most developers (build, Q-5).

**R-6. Keyboard route.** No new key.

**R-7. The book and the tests.**
- **The book:** `keyboard.md` replaces its rows limit with the rule and its plain limit. "A control without an id that
  stays the same, above all one of several with the same words, can keep focus on another row when rows arrive." The
  caret of a followed input goes to its end.
- **Tests, failing first:**
  - every inventory cell where an id makes A right and today wrong;
  - Unit 0b's ten typing cells for inputs with an id;
  - `Id::unique()` in `view` as today;
  - the warning, and its silence for chrome and in release.
- **RFC-147's suites stay green,** including `rows_added_above_a_focused_input_never_move_the_page`. The pinned
  `focus(id)` miss is updated for the order this closes.
- **Breakage rows:**
  - follow by position;
  - follow undoes `focus(id)`;
  - a gone id unfocuses;
  - follow scrolls;
  - the warning fires for chrome.
- **Cost:** a steady frame stays near RFC-147's walk; the page is searched only when the chosen id is not at the focused
  place.

### Part 2: a list of snora's that keeps each row's state with its key (Q-2)

**R-8.** A list widget whose key is required pairs each row's state with its key, at every insert, removal, move and
swap. Focus, the caret and every widget's state stay with their row, with no id on any control.
- **Its unit comes first:** the name and the key's bound, duplicate keys, the 390 cells and the chat cells, cost, and
  whether it replaces iced's `keyed_column` in the book and the examples.
- **Then the build.** The book teaches it for rows that change, and R-5's warning names it as the fix for rows.
- **Ruled from the unit (2026-12-06):**
  - **The name is `snora::list(items, key, view)`,** with `.push(key, element)` for rows that are not items. The key is
    `Hash + Eq + Clone + 'static`.
  - **`Inert` restores a cover by list and key,** not by position.
  - **Duplicate keys give their rows fresh state** and a debug warning. An unchanged key list takes a fast path.
  - **A row moving between two lists is let go,** and an id follows it.
  - **The book says to build the list always,** empty or not.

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
