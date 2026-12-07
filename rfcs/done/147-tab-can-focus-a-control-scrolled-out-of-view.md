# RFC-147 — Tab can focus a control that is scrolled out of view

**Status.** Done — shipped v0.69.0. Accepted 2026-12-04 (owner): Q-1 yes, no companion task; Q-2 the reported reach. Amended 2026-12-04 after
three units.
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

## Proposal (amended 2026-12-04, from three units; 2026-12-05, from the build)

**R-1. Focus that moves without the pointer is scrolled into view, whoever moved it.**
- That covers snora's own movers (`traverse`, `focus_zone`, the neighbour rule after a removal, the opener after a
  cover closes, the menu keys) **and an application's own** iced `focus(id)`, `focus_next` and `focus_previous`.
- **There is nothing for the application to call.** The first draft had a companion task (R-3 below, withdrawn). It
  would have worked only where an application remembered to chain it, and three of five examples had just been found
  forgetting another opt-in wiring.
- **How it is noticed:** snora's root (`Inert`) reads, at each `RedrawRequested`, which widget state holds focus. A
  different state from the last frame is a move. Reading the focused control's **position** was measured and rejected:
  a reader who scrolled away was pulled back when rows were added above.
- **"Another state" is another address or another serial** (2026-12-05). A freed state's address can be reused by
  the next one, so `Control`'s state carries a serial taken when it is created. For iced's `text_input` and
  `text_editor`, which carry no serial, the `id` they register decides as well, but only when the old id is on no focus
  target any more ("no id" counts as an id). So an input swapped in for a removed one is shown, and rows added around
  a focused input still move nothing.
  - **The miss, pinned:** `focus(id)` onto an input that took the old one's place while the old one (or, for an
    unnamed one, another unnamed input) is still on the page scrolls nothing, in a keyed column too. RFC-149's.
- **A removal from the keyboard that changes the number of focus targets is a move,** even at the same address: iced
  hands a removed row's state to the row that moves up.
- **A one-for-one replacement is not a move** (2026-12-05). A press that removes the focused control and puts one
  back in its place leaves the same state focused, and from the tree it is Enter on a control that changed nothing. It
  is a toggle, as the chrome-focus ruling has it. Following the control itself is RFC-149's.
- **A task that moves focus asks for a redraw.** `traverse` and `focus_zone` return their operation and a redraw, so
  the move is seen even when the task completes after the frame (iced requests none after a widget operation).
- **A pointer press never scrolls:** the reader pressed what they could see. The guard records what is focused right
  after a left or touch press.
- **A cover closing counts as a move:** the page scrolls back to the restored control, even if the reader had scrolled
  away. The owner's universal-design ruling (2026-12-04) decides it: focus returned somewhere unseen leaves the reader
  lost.
- **A `keeps_focus` control pressed from the keyboard** is brought into view after its own press, wherever the content
  around it moved. A pointer press on it moves nothing.

**R-2. The least scroll that shows the control and its ring.**
- Every scrollable that holds the focused control moves by the smallest distance that brings the control's bounds,
  grown by the ring's reach, inside its viewport. **A control already in view does not move anything.**
- **The reach is the control's own** (Q-2): `Control` reports its ring's offset through an operation. A widget that
  reports nothing (iced's `text_input` and `text_editor`, an application's own) gets 0.
- **The direction comes from `snora::render`,** which tells the root whether the page is right-to-left. A subtree laid
  out in the other direction takes the page's direction for an oversize control's start edge. Trigger: a report.
- Nested scrollables move from the innermost outwards.
- Both axes move. Under RTL, "start" is the right-hand edge.
- **A control larger than its viewport shows its start edge:** the top, and the start side.
- **Two traps, measured:** iced draws a scrollable at its translation rounded to whole pixels, so the target is
  rounded outward. An operation is not told a scrollable's anchor, so the scroll reads the translation back and moves
  by the rest.
- **Cost:** one tree walk per uncovered layer per frame (9 µs on the workbench, 0.26 ms at 10,000 controls), and three
  passes when focus has moved. `menu_arrows.rs`'s survey count rises by one per redraw, with the reason beside it.

**R-3. (Withdrawn 2026-12-04.)** A companion task, `scroll_focused_into_view()`. R-1 makes it unnecessary.

**R-4. Keyboard route** (the owner's ruling of 2026-11-04: every change states its route). No new key. Tab, Shift+Tab,
F6 and the removal and restore rules behave as now, and then the focused control is in view.

**R-5. The book and the tests.**
- **`keyboard.md` and `accessibility.md` state the rule:** "Focus that moves without the pointer is scrolled into
  view."
- **They also state this sentence:** "Rows added around the focused control never move the page. The one exception: a
  `keeps_focus` control you press from the keyboard is in view afterwards."
- **Limits, each with its trigger:**
  - **A focus task that completes later, with no message in front of it, is not drawn until the next event.** This is
    iced's; it applies to the ring today too. Trigger: an iced release that redraws after a completed action.
  - **2.4.11 is not claimed in full:** a layer (the toast stack, a menu) can still cover a focused control.
  - **A ring outside a widget's bounds is cut** at the viewport's edge when the widget reports no reach.
  - **Focus inside an application's own overlay** is not seen.
  - **A press that puts back as many focus targets as it removed** does not scroll (R-1).
  - **`focus(id)` onto an input in a place whose old input is still on the page** does not scroll (R-1). Trigger: a
    report, or RFC-149.
  - **A widget that registers a temporary focus target** could be pulled into view repeatedly. Neither iced's nor
    snora's do. Trigger: a report.
  - **Every widget's `operate` is called once per frame.** An `operate` with side effects is the application's
    defect.
  - **Not measured:** Wayland, Windows, macOS, web, touch.
- **An `on_scroll` handler** sees snora's scroll as an ordinary `Viewport`, indistinguishable from the reader's.
- **Tests, each failing first:**
  - the 26 cases of the third unit, for `Control` and `text_input`;
  - the six layouts × four presses of its §8;
  - a click on a focused `keeps_focus` control moves nothing;
  - item 5's pixel tests: ring whole in the frame as left, for nested and end-anchored scrollables;
  - nested scrollables, RTL, a horizontal scrollable, a control taller than its viewport, `text_editor`, and the
    sheet layer;
  - a Tab onto a control already in view changes no offset and no frame;
  - a real window on X11, both renderers.
- **Breakage rows:** no scroll; a scroll without the ring's reach; outermost first; the pointer guard removed; position
  in place of the state.

**Built after** the tab bar and side bar focus fix (`.git-exclude/reviewed/chrome-focus-lost/`), which touches the same
`resolve`.

## Units

- **Unit 0** (2026-12-03): where snora moves focus, chaining, `on_scroll`, the ring's reach.
  `.git-exclude/reviewed/rfc147-unit0/`.
- **Item 5** (2026-12-03): a parent scrolls its own subtree inside `update`. `.git-exclude/reviewed/rfc147-unit0b/`.
- **Third unit** (2026-12-04): focus that moves without the pointer, three designs, cost, the six layouts.
  `.git-exclude/reviewed/rfc147-unit0c/`.
- **Found on the way, not this RFC's:**
  - toasts squeezed to 0 px, fixed in item T;
  - focus left on another row when rows arrive, RFC-149;
  - the tab and side bar focus loss.

## Questions for the owner

- **Q-1. Is snora to scroll every focus move it did not get from the pointer, with no companion task?** **Suggest:
  yes** (R-1). The companion task the owner agreed to hold is withdrawn.
- **Q-2. The margin.** **Suggest:** the focused control's own reported ring reach (R-2).
- **Q-3. When.** Ruled: alongside 0.69.

## Correspondence

aaai was told on 2026-12-03 that snora plans this alongside 0.69. The release news for the release that ships it says
so, and credits them.
