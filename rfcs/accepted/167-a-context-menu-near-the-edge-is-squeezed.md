# RFC-167 — A context menu near the window's edge is squeezed into what is left

**Status.** Accepted 2026-12-31 (owner): "Yes. Accepted." Proposed the same day (architect). Unit 0: `rfcs/handoffs/167-a-context-menu-near-the-edge-is-squeezed/unit0-handoff.md`. Unit 1 waits for the owner's ruling on Unit 0.

**Raised.** By 0.79's scoping (2026-12-31), accepted by the owner the same day: "Accepted as recommended."

**Release target.** 0.79, **if Unit 0 finds a clean form.** If not, 0.79 ships without it, and `context_menu(menu, on_close)` stays as RFC-165 built it.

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

## Checked against the owner's principles

- **Accessible by default, and keyboard:** R-2 is a condition, not a wish.
- **Predictable:** all three kinds of menu are placed by one rule.
- **Less is more:** the example's empty space goes. No setting is added.
- **Safe:** it does not hold back RFC-166, and it is dropped before it is forced.

## Question for the owner, answered yes 2026-12-31

- **Q-1.** Is this measured for 0.79, with R-2 as its condition? *Suggested: yes.*
