# RFC-167 — A context menu near the window's edge is squeezed into what is left

**Status.** Accepted 2026-12-31 (owner): "Yes. Accepted." Proposed the same day (architect). Unit 0: `rfcs/handoffs/167-a-context-menu-near-the-edge-is-squeezed/unit0-handoff.md`. **Unit 0 is done, 2026-12-31. Revised 2027-01-01 (architect), and the revision accepted the same day (owner): "Yes. Agreed."** See "The revised proposal". Unit 1: `rfcs/handoffs/167-a-context-menu-near-the-edge-is-squeezed/unit1-handoff.md`. **Its gate is passed, 2027-01-01: see "Rulings after the gate". Built, and on `main` for 0.80, 2027-01-02.**

**Raised.** By 0.79's scoping (2026-12-31), accepted by the owner the same day: "Accepted as recommended."

**Release target.** **0.80:** 0.79 was cut without it, 2027-01-01, as this line allowed. It was 0.79, **if Unit 0 finds a clean form.** If not, 0.79 ships without it, and `context_menu(menu, on_close)` stays as RFC-165 built it.

---

## The finding

The application places its context menu itself, with empty space above and beside it, as the `context_menu` example does. Five items, in an 800 × 600 window. Probe and picture:
`.git-exclude/tasks/architect/scope079-evidence/`.

| Opened | What the reader sees |
|---|---|
| in the middle | the whole menu |
| 60 px above the bottom | the heading and half of the first item |
| 60 px from the bottom and from the end | the heading only |
| 100 px from the end, at 200 % text | every word broken in two or three |

- **Nothing is lost:** the menu scrolls, and the arrow keys reach every item. But a right-click low in a list is an ordinary case.
- **A header's menu and a select do not have it.** They open on the other side where there is more room, and stay in the window.

## Proposal

> **R-1. snora places a context menu,** beside where the reader asked for it, whole and in the window, by the rule that a header's menu and a select follow.
> **R-2. The keyboard's way is as easy as the pointer's.** Opened by Shift+F10 or the Menu key, the menu is beside the control that has focus. **A form that serves only the pointer is not built.**

**R-2 is a correction.** The scope proposal said that the application gives a point. An application has no point for a focused control: iced does not say where a control is. A point alone would have served the pointer only.

## The forms to measure

| | The application says | For | Against |
|---|---|---|---|
| **A** | where: a point, or a control by its id | Explicit | iced 0.14 gives no point with a press, so the application must track the pointer. Two things to learn |
| **B** | nothing. snora puts it at the last press, or beside the focused control if a key came last | Nothing to pass, nothing to forget; pointer and keyboard are one case | snora must remember. A menu opened by neither (a timer, a late answer) has no place of its own |

*The architect leans to B,* if Unit 0 shows that "where the reader asked" is always known when a menu opens.

**The trap in either form:** an application that keeps its empty space around the menu would have it moved twice. RFC-165 already stops that call compiling in 0.79, so its author reads the guide once. **In a later release the same change
would be silent.** That is the reason to do it now or not lightly.

## Units

- **Unit 0, measurement and prototype. Nothing is built before the owner has ruled on it.**
  1. A and B with a right-click, a click on a "…" button, a touch, Shift+F10, and the Menu key; with the view rebuilt between the press and the menu; and with a menu that a late message opens.
  2. All four corners; both directions; Japanese text; the five text steps; a menu taller than the window; a menu opened from inside a scrolled list.
  3. What a menu with the old empty space around it looks like.
  4. **Stop and report** if neither form serves the keyboard with nothing more to write than the pointer needs.
- **Unit 1,** by what the owner rules.

## What Unit 0 found (2026-12-31)

`.git-exclude/review-request/rfc167-unit0/`. **The placing works:** with the code that places a header's menu, the whole menu is in the window in 116 of 120 cases, against 36 today.

**But A and B, and a third form D (a task that asks snora where the reader asked), each leave the keyboard to the application.** It must listen for Shift+F10 and the Menu key, and ask which row has focus. That is the trap that
RFC-161 took away for Tab: an application that handles only the right-click works, and nobody tells its author that the keyboard has no way in. **By R-2, none of the three is built.** B has two faults more: a menu that comes late opens at the wrong
place, and code with the old empty space compiles and shows no menu.

## The revised proposal (architect, 2027-01-01): the control has its context menu

> **R-3. A control, or any content, is given its context menu as a select is given its list.** snora hears the right-click, Shift+F10 and the Menu key on it, and publishes one message. The application answers by showing the menu.

A sketch; the names are settled in Unit 1:

```rust,ignore
// One line for each row. The pointer and the keyboard both come through it.
context_menu(row, self.open == Some(id), menu, move |open| Message::RowMenu(id, open))
```

- **Where:** at the press, or beside the control for a key. The control remembers it, so a late answer still opens in the right place.
- **R-4. An old press is not used again.** Any other act of the reader on the control or its content (a click, a touch, a key that it takes) forgets the press. A menu that is then opened from a "…" button is beside the control.
- **R-5. The pointer can ask only where the keyboard can.** Where nothing in the content can take focus (plain text, or a disabled control), a right-click asks for nothing either. The author sees it at the first run; a menu that only a mouse
  can open is never shipped unseen. It is law 8 of the overlays, read the other way.
- **Closing:** by [RFC-164](../done/164-an-open-menu-closes-only-if-the-application-remembers.md)'s rule. A press outside and Escape publish the message with `false`.
- **Placing:** by the one rule. Where a menu fits on neither side, it scrolls, as a header's menu does. *(Unit 0's Q-1, sliding instead: no. It would be a second rule for 4 of 120 cases.)*
- **Nothing is broken silently.** `AppLayout::context_menu` does not change its meaning. It is deprecated once Unit 1 shows that nothing needs it any more, so that there are not two ways.

**Tried,** in 35 lines on the widget that carries a select's list (`.git-exclude/tasks/architect/rfc167-form-e/`), engine path, tiny-skia, a list of 60 rows:

| | Result |
|---|---|
| Right-click at six places, both directions, scrolled and not | the whole menu in the window, 4 px from the press: 24 of 24 |
| Shift+F10 and the Menu key, on a row near the bottom, scrolled and not | the whole menu beside the row: 8 of 8. The arrows and Enter choose |
| The menu comes late, after a click elsewhere | at the first right-click |
| A timer opens it, and nobody asked | beside its row |
| Escape, a press outside | one message each |
| 30 items in a window of 400 px | scrolls; the arrows reach the last |

**R-4 and R-5 were added at the verification against the owner's principles, 2027-01-01 (architect).** The form as first proposed broke in both, silently:

| | As first proposed | With R-4 and R-5 |
|---|---|---|
| Right-click at x 300, close, then open from "…", by click and by Enter | at the old press, x 300 | beside the row, x 0 |
| Plain text, or a disabled control | right-click asks, and the keyboard never can | neither asks |

In the same run (`results-2.txt`): in a dialog and in a sheet, by press and by key, the menu is whole, the arrows and Enter choose, and Escape and a press outside ask for the menu alone; of two contents, one in the other, the inner answers for
itself; a text input asks by both keys; the design path in Japanese is whole at 100, 150 and 200 %; and 3,000 rows cost 0.14 ms more for a key or a move of the pointer, in a debug build.

**What it does not give:** a finger has no right-click, and iced reports no long press. A menu's commands need a "…" button, or another way, for touch. The book says so.

**Unit 1 measures these first, and stops if one has no clean answer:**

1. R-4 and R-5, by every way to act on the content.
2. wgpu, and both directions in Japanese at every text step.
3. In a scrolled list in a sheet; a list or a select within the content.
4. A row that is removed, moved or disabled between the press and the menu.
5. What still needs `AppLayout::context_menu`.

**Release:** 0.79, if it is ready when RFC-166 is. An application then changes its context menu once, not twice. It does not hold the cut; otherwise 0.80.

## Checked against the owner's principles

- **Accessible by default, and keyboard:** R-2 is a condition, not a wish.
- **Predictable:** all three kinds of menu are placed by one rule.
- **Less is more:** the example's empty space goes. No setting is added.
- **Safe:** it does not hold back RFC-166, and it is dropped before it is forced.

*For the revised proposal:*

- **Keyboard and accessible by default:** the keyboard's way comes with the pointer's, and cannot be forgotten.
- **Nobody can misunderstand it:** a header's menu, a select and a context menu are used, placed and closed in one way.
- **Less is more:** no point, no pointer tracking, no subscription, no task.
- **Safe:** the measurement above is a gate, and nothing changes silently.

## Questions for the owner

- **Q-1.** Is this measured for 0.79, with R-2 as its condition? *Answered yes, 2026-12-31.*
- **Q-2.** Is the revised proposal (R-3) accepted, with its measurements as a gate? *Answered yes, 2027-01-01.*

## Rulings after the gate (architect, 2027-01-01)

Evidence: `.git-exclude/review-request/rfc167-unit1/`. R-3 and R-5 held in all that was tried, on both renderers and in both directions at the five text steps. R-4 did not, and is mended here.

- **R-4, in full: a press belongs to one control and to one menu.** It is forgotten (a) by any act of the reader on the content, (b) **when the menu that it asked for has closed,** and (c) **when the place in the tree is given to another `id`.** A
  wheel, a pointer move, an act elsewhere and a late answer keep it.
  - (b) was found by the dev team: a menu that a timer opened after the first had closed was still at the old press.
  - (c) is the architect's. In a plain column, when row 3 was removed, row 4's menu opened at row 3's press. The widget is told the control's `id`, so it can keep the press with the `id` and compare. **No advice to use `snora::list` is then needed:** a rule
    that the author must remember is worse than one that holds.
- **R-6. The signature is the one proposed:** `context_menu(content, id, menu: Option<Vec<MenuItem<Id, ItemId>>>, on_action, direction)`, and its design-path twin. It says the open state once, and its three messages are those of a header's menu, so an author learns
  one vocabulary, and one handler serves all rows. It replaces the `on_open_change` in the sketch above.
- **R-7. `MenuItem::menu_id` is not read here:** what is published always has the `id` given to `context_menu`, and the rustdoc says so. A header's menu has the same field twice over today. To take the field out is a change to both, and is in the backlog.
- **R-8. `AppLayout::context_menu` is not deprecated.** It is for a panel of the application's own, such as a color picker. Its rustdoc begins by sending a menu of items to the new form. Two things have the same name for now; that too is in the backlog.
- **R-9. No warning for content that nothing can focus.** It cannot be told from a control that is disabled on purpose.
- **R-10. With a menu or a list open, the first right-click closes it and the second opens.** It is what a left click does (RFC-164), on every list. Accepted as a cost.
- **Limits that the rustdoc and the book state:** touch has no right-click and no long press, so give a "…" button. On macOS, Control+click is not a right-click: the window library reports a left one (read in winit 0.30's source, not run). A two-finger click is one.

## Found at the review of the build (architect, 2027-01-02)

Four faults, each shown by a test that failed on the build, and mended before it landed:

- **R-11. While its menu is open, the content is beneath it.** RFC-164's F-6 lets the trigger of a header's menu keep its focus, because Enter on it closes the menu. Content that has a context menu is the application's own: after Shift+F10, **Enter
  pressed the row under its own menu**. It is now covered as the rest of the page is, the first ↓ is still the first item, and the focus is back when the menu closes.
- **R-4 in a scrolled list:** a touch on the row did not forget the press. A finger's position is the window's, and the row's place is the scrolled content's.
- **R-4 and a field above:** a key typed in a text field that comes before the control in the page forgot the control's press. It is an act elsewhere.
- **The keys are Shift+F10 and the Menu key alone.** Ctrl+Shift+F10 and Ctrl+Menu were taken from the application too.
