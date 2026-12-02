# RFC-147 — Tab can focus a control that is scrolled out of view

**Status.** Proposed.
**Raised.** 2026-12-02, from aaai's letter on 0.67.0 (`.git-exclude/upstream/receive/0.67.0/aaai-to-snora-2026-12-02.md`).
The owner accepted that snora does this, built alongside 0.69, on 2026-12-03
(`.git-exclude/tasks/architect/letters-2026-12-02.md`, Q-1). aaai has been told so.
**Release target.** Built alongside 0.69.
**Priority.** A keyboard user loses their place today, in any application with a scrollable and `traverse`. It is not
a regression, and no claim in the book says otherwise.

---

## The finding

- **`snora::keyboard::traverse` moves focus and does nothing else** (`crates/snora/src/keyboard.rs:268`). A control
  inside a `scrollable` and below the fold receives focus, and its ring is drawn where nobody can see it. aaai reports
  it in their file list and inspector.
- **WCAG 2.4.11 (Focus Not Obscured, Minimum, AA):** a control that receives keyboard focus must not be entirely
  hidden. Browsers scroll a focused element into view, and readers expect it.
- **`traverse` is the Tab snora asks every application to use,** so the gap is snora's, not each application's. Six
  applications would each build the same operation.
- **snora already does this inside one widget:** an open dropdown keeps its focused item in view with a scroll
  operation (`snora-interaction/src/menu_anchor.rs`, `offset_to_show`). iced 0.14's scrollable operation can set the
  offset without an `Id`.

## Proposal

**R-1. Wherever snora moves focus, the focused control is scrolled into view.**
- That means `traverse`, `focus_zone`, and the places snora moves focus for itself: after a removal (the neighbour
  rule), and back to the opener when a cover closes.
- Unit 0 lists those places from what the code does, not by searching for names.
- **A pointer press does not scroll:** the reader pressed what they could see.

**R-2. The least scroll that shows the control and its ring.**
- Every scrollable that holds the focused control moves by the smallest distance that brings the control's bounds,
  grown by the ring's reach, inside its viewport. **A control already in view does not move anything.**
- Nested scrollables move from the innermost outwards.
- Both axes move. Under RTL, "start" is the right-hand edge.
- **A control larger than its viewport shows its start edge:** the top, and the start side.

**R-3. A companion task for an application's own focus.** An application that focuses a control itself (`focus(id)`
after a search, for example) can chain one public task that applies R-2 to whatever has focus. Name and place: Q-1.

**R-4. Keyboard route** (the owner's ruling of 2026-11-04: every change states its route). No new key. Tab, Shift+Tab,
F6 and the removal and restore rules behave as now, and then the focused control is in view.

**R-5. The book and the tests.**
- `keyboard.md` and `accessibility.md` say that focus moved by snora is scrolled into view, and name the companion task.
- **Tests:**
  - a Tab onto a control below the fold scrolls it into view, with its ring on all four sides inside the viewport,
    read from pixels;
  - nested scrollables;
  - RTL;
  - a horizontal scrollable;
  - a control taller than its viewport;
  - and **a Tab onto a control already in view changes no offset and no frame.**
- Breakage rows: no scroll; a scroll without the ring's reach; outermost first.

## Unit 0 (dev team, a measurement, no change promised)

1. **Every place snora moves focus,** found by driving the code (Tab, F6, a removal, a cover closing), with whether
   each can land off-screen today.
2. **Chaining:** can a scroll operation that runs after the focus task, in the same `Task` chain, read the control that
   has just been focused, in iced 0.14? Show it in a test, not from reading.
3. **The application's own scroll messages:** does setting an offset by operation publish the scrollable's `on_scroll`?
   If it does, an application that stores its offset sees the change. Say what it sees.
4. **The ring's reach:** `traverse` has no tokens. Measure the options, so Q-2 can be ruled:
   - a fixed margin, the largest reach of any preset (5 px);
   - or the reach read from the focused control itself, through an operation.

## Questions for the owner (after Unit 0)

- **Q-1. The companion task's name and place.** **Suggest:** `snora::keyboard::scroll_focused_into_view()`, beside
  `traverse`, returning a `Task`.
- **Q-2. The margin.** **Suggest:** the focused control's own ring reach, if Unit 0 shows it can be read cheaply; else
  the largest preset reach, with the limit written down.
- **Q-3. When.** Ruled: alongside 0.69.

## Correspondence

aaai was told on 2026-12-03 that snora plans this alongside 0.69. The release news for the release that ships it says
so, and credits them.
