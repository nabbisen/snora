# RFC-161 — The keyboard works only if the application remembers to wire Tab

**Status.** **Accepted 2026-12-24 (owner): "Yes to the two."** Q-1 to Q-3 as suggested. Unit 0:
`rfcs/handoffs/161-the-keyboard-works-only-if-the-application-wires-tab/unit0-handoff.md`. Proposed 2026-12-24 (architect).

**Raised.** By 0.77's scoping (2026-12-24). The owner accepted the same day that it is proposed, although it changes an accepted rule: "Yes to all."

**Release target.** 0.77 if it is ready. **It does not hold the cut.**

---

## The finding

**Every control snora draws can be reached by Tab, and snora does not answer Tab.** iced binds no Tab key either. So the application must subscribe to the keyboard, handle the key and return
`snora::keyboard::traverse`'s task. If it does not:
- **no control can be reached from the keyboard,** which keeps out everyone who cannot use a pointer;
- **nothing says so:** no error, no warning, and nothing on the screen.

**The tutorial leads there.** Its page 3 builds a window with a side bar whose items are pressed, and never says that Tab must be wired. That comes up only in the starter application, on page 7.

**It is the trap that RFC-148 took away for toasts:** something that works only if the application remembers to wire it.

## The rule this changes

RFC-116 (Q-4) and RFC-126 (R-3) accepted: *"Keys that move between controls (Tab, F6) are routed by the application,"* because an application may already use the key, and an upgrade must not take a key away.
- **For F6 the reason holds.** A debugger's "step over" is F6. **F6 does not change.**
- **For Tab it is weak.** On every desktop platform Tab moves focus. Where a widget uses it for something else, such as an editor that indents, the widget takes the key itself, and R-1 respects that.

## Proposal

> **Tab and Shift+Tab move focus in every window snora draws, with nothing to wire.**

**R-1. `render` and `design::render` answer Tab and Shift+Tab when nothing else took the key.** The move is `traverse`'s, unchanged: the same order, the same start after a click, the same end of the
group, and only within what covers the page.
- **A widget that takes Tab keeps it:** an iced `text_editor` with its own binding for Tab, or an application's own widget.
- **With Ctrl, Alt or the logo key, it is not Tab,** as today.
- **There is no setting.** Whoever needs the key takes it in the widget that has focus, and gives the reader another way out of it.

**R-2. An application that routes Tab today changes nothing.** `iced::keyboard::listen()` passes on only the keys that nothing took (read in iced 0.14's source), so its own call no longer runs, and focus moves once.
- **Not covered:** an application that listens to every key, taken or not (`iced::event::listen_with`). Focus would move twice. The migration guide tells it to delete its call.

**R-3. `traverse` stays,** for a window that snora does not draw (snora's controls placed in an application's own iced view). Its documentation says that this is its only use. The examples and the tutorial drop the wiring.
- *The accepted scope said that it would be deprecated. That was wrong: nothing replaces it there, and those windows would lose the keyboard.*

**R-4. One sentence for which keys snora answers:** *snora answers Tab, Escape, and the keys inside its own controls and menus. F6 and shortcuts are the application's to ask for.*

## What was weighed and not chosen

- **A warning in a debug build when Tab is pressed and nothing answers.** A developer who never presses Tab never sees it, and it leaves the trap in place. RFC-148 weighed the same, "make it loud", and refused it.
- **Only fixing the tutorial and the examples.** Safety and access cannot depend on remembering.
- **Answering F6 too.** An upgrade would take a key that applications use.
- **A setting to turn it off.** It would be a switch that takes the keyboard away from readers, and the widget that has focus can already keep the key.

## Units

- **Unit 0, measurement and prototype:**
  1. **An open menu's items and a select's list are in iced's overlay,** which a widget at the root of the page does not reach by itself (read in the source). Show that Tab goes through them exactly as `traverse` does today,
     or stop and report.
  2. The same order and the same stops as `traverse`, on every scene of the keyboard tests, with a dialog, a sheet, a menu and toasts open.
  3. Every example as it is today, with its own routing left in: focus moves once per press.
  4. A `text_editor` that binds Tab keeps it, and one that does not lets focus move on. What a press of Tab does while text is being composed (Japanese input): from the source, since no real window is used on the owner's machine.
  5. An application with two windows. Today's task runs over every window (read in the source). Does a press then move focus in one window only?
- **Unit 1:** R-1 to R-4, with the book, the tutorial and the examples.

## Checked against the owner's principles

- **Keyboard access is required, and accessible by default:** it becomes true of every application, including one whose author never thought of it.
- **No opt-in trap:** the last thing an application had to remember for basic keyboard use goes away.
- **No two ways to do one thing:** in a window snora draws there is one way, and it needs no code. `traverse` serves the windows it does not draw.
- **Safe:** Tab moves focus and presses nothing. A key that something else uses is not taken.
- **Less is more:** no new API and no setting; every application can delete lines.
- **Correspondence:** it changes how a key behaves, so the teams are told once, with the release that has it.

## Questions for the owner

- **Q-1.** Does snora answer Tab and Shift+Tab when nothing else took them (R-1), with F6 left as it is? *Suggested: yes.*
- **Q-2.** Does `traverse` stay for windows snora does not draw (R-3)? *Suggested: yes.*
- **Q-3.** Is there no setting to turn it off? *Suggested: none.*
