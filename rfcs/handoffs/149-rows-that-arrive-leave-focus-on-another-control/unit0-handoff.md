# Unit 0 handoff — RFC-149: rows that arrive leave focus on another control

**Status.** Inherited from [RFC-149](../../done/149-rows-that-arrive-leave-focus-on-another-control.md). *Earlier note:* Approved by the owner, 2026-12-05: Unit 0 only. The RFC itself stays proposed; nothing here approves a
build.
**RFC.** `rfcs/done/149-rows-that-arrive-leave-focus-on-another-control.md`, for the finding, the target and options
A to C. This handoff is what to do; where the two differ, this handoff decides.
**Kind.** A measurement. **Nothing is pushed:** no commit to `main`, no branch on the remote. Work in a throwaway
worktree off `main`, with its own target directory.
**Release target.** Alongside 0.69. The build's target is set by the owner's Q-1, after this unit.
**Send it as** `.git-exclude/review-request/rfc149-unit0/README.md`, with `evidence/`.

---

## What the unit must answer

**Can snora keep focus on the control the reader chose when rows arrive, with nothing for the application to call? And
where it cannot tell which control that is, can it leave nothing focused rather than another control?**

## 1. The inventory, by driving, not by searching

Drive every cell and record the focus as left, before any operation (pixel rows or the focus read, not a later frame).

- **Changes, with no press:**
  - rows put in above, below and between;
  - rows taken out above;
  - a re-sort;
  - a swap of two rows;
  - a filter that hides rows above;
  - a control replaced in its place.
- **Layouts:**
  - an unkeyed column;
  - a `keyed_column`;
  - a nested column;
  - a column of their own, already there and appearing with the rows.
- **Controls:**
  - `Control` with an id and without;
  - `text_input` and `text_editor` with an id and without;
  - `design::button`;
  - one chrome item for comparison (a tab bar, under the chrome-focus rule).
- **For each cell, record:**
  - where focus lands today;
  - where the reader would expect it;
  - what the next Enter would press.

## 2. What an operation can read at a frame

- **The ids** each focus target registers.
- **The texts under a `Control`:** does its `operate` report its content's texts (`Operation::text`), so that a walk
  can tell they belong to that control?
- **`keyed_column`'s keys:** can an operation reach them at all? If not, say so from the code.

## 3. A focus operation, told from a rebuild

R-3 needs an application's `focus(id)` never to be undone by following.
- **`Control`:** can its own `Focusable::focus` record that an operation focused it, readable at the next frame?
- **`text_input` and `text_editor`:** what does their state expose? `text_input`'s focus carries a time; is it
  readable from snora?
- If inputs cannot be told apart, say so. Q-1 must then name it.

## 4. Twins

**In snora's examples and the book's snippets:** for every focusable control, is its text shared by another focus
target on the same page?
- Measure by driving every focusable control, not by reading the source.
- Report the share of twins, and which controls they are (for example, Delete on every row).

## 5. Throwaway prototypes of A and B

**A:** follow by id where there is one. **B:** A, and without an id, follow the text under the control, with nothing
focused where the text is lost or shared.
- Measure each against every cell of item 1.
- **Cost:** per frame at 10,000 focus targets, against RFC-147's walk, interleaved runs, ranges and medians.
- RFC-147's suites (`into_view`, the focus suites) and the chrome-focus tests must stay green under each.
  - If one cannot, say which, and why.
- **For B:** write the one sentence the book would carry.
  - If no single sentence is true across item 1, say so. That decides against B.

## 6. iced upstream, read only

Does anything after iced 0.14 change how widget state is paired, for example keys or a stable tree id? Give the
commit or the release. A change there could make this RFC smaller.

## Rules of the unit

- **Failing first does not apply:** nothing is fixed. Validate every negative finding, though: show that the probe can
  see the thing before reporting that it is absent.
- **Vary the layout and the control kind** before stating any rule. One layout is not a rule.
- **Real window:** X11, both renderers, for the item 1 cells that the prototypes change. Use the private X server.
- Your own suggestion between A, B and C is welcome, with its reasons. The suggestion to the owner is the architect's.

## Who can start

**The dev team can start now.**
