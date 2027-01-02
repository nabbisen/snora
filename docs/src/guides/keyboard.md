# Keyboard map

Every key snora answers, the rules behind them, and what your application wires. Where focus goes after a dialog, a press or
a change of the page is in [Where focus goes](focus.md). The keys of a checkbox, a select and the rest are in
[Form controls](form-controls.md).

## Tab

**`render` answers Tab and Shift+Tab, with nothing to wire.** Focus moves through every control on the page, through
the menus and lists that are open, and on to the toasts. A widget that takes Tab for itself, such as an iced `text_editor`
with a key binding for it, keeps the key.

**One kind of window needs a line: one that holds more than `render`,** or no `render` at all. Wrap its whole view, once:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_accessibility.rs:accessibility_tab}}
```

| The window holds | Without the wrapper |
|---|---|
| only `render` | everything works; the wrapper changes nothing |
| **a layer of your own stacked over `render`** | **Tab does not reach the layer's controls, and nothing says so.** `render` fills the window, takes the key, and cannot see the layer |
| your controls beside `render`, or padding around it | snora leaves the key to your application; a debug build says so once |
| no `render` | nothing answers Tab |

The same wrapper answers the keys that [scroll](#scrolling).

To use Tab for something else, take it in the widget that has focus, and give the reader another way out of that widget. An
`iced::keyboard::listen()` in your application does not hear a Tab that snora took. There is no setting to turn it off.

*Not known: whether a Wayland system sends Tab while a word is being composed (Japanese input, say).*

## Scrolling

**Page Up, Page Down, Home and End scroll the text the reader is in,** a `scrollable` of your own as well as snora's dialogs, sheets and
lists. You write nothing for it, wherever Tab works ([Tab](#tab)).

| What is in your page | What the keys scroll |
|---|---|
| one `scrollable` with more to show | that one, wherever focus is |
| several | the one around the focused control, or the one the reader chose with Tab, a click or a touch. Before any choice, none |
| one inside another | the inner one. Tab to a control outside it, or a click there, gives the keys to the outer one |
| a dialog or a sheet is open | what is in it, and nothing beneath |

- **Text that scrolls and has no control in it is a Tab stop,** with a focus ring, so a reader can choose it. So is a dialog or a sheet of
  words alone. Text that fits is not a stop.
- **A key stays with its text at the end of it:** End pressed twice does not go on to scroll something else.
- **A widget that uses a key keeps it:** a text field's Home and End, a slider's Page Up.
- **Your `iced::keyboard::listen()` does not hear these keys where a text takes them.** Where nothing scrolls, it does.
- **Keep the words off the edge:** the ring is drawn inside the edge of the `scrollable`, so give its content a padding of 4 px or more.
- They go up and down only. [Nothing scrolls sideways from the keyboard](accessibility.md#what-snora-does-not-provide).

## Shortcuts

snora installs no subscription. **The shortcuts are yours to ask for,** from the same data your widgets get:

<!-- not compiled: a fragment of an application's `view`, with its own bars -->
```rust,ignore
use snora::keyboard::{Digits, Shortcuts};

let shortcuts = Shortcuts::new()
    .side_bar(&side_bar)
    .tabs(&tab_bar, &on_tab_action)
    .crumbs(&crumbs, &on_crumb_action)
    .digits(Digits::Tabs); // the digit keys go to tabs, or to `Digits::SideBar`; one, never both

let layout = snora::AppLayout::new(body)
    .shortcuts(shortcuts);
```

A route you leave out answers nothing. Without `.digits(…)`, no digit key does anything.

## The keys

| Keys (Windows, Linux) | Keys (macOS) | What it does | Needs |
|---|---|---|---|
| `Tab` / `Shift+Tab` | the same | Moves focus to the next / previous control. **Goes round:** after the last comes the first, and before the first the last | nothing; [one line](#tab) in a window that holds more than `render` |
| `PgUp` / `PgDn`, `Home` / `End` | the same | Scrolls the text the reader is in, by a page or to its ends ([above](#scrolling)) | the same as Tab |
| `Enter`, `Space` | the same | Presses the focused control, publishing exactly what a click publishes. **Held, it presses once.** With Ctrl, Alt or the logo key (`Cmd` on macOS) held it is not a press, and reaches your shortcuts; Shift does not count | nothing |
| `Escape` (with or without modifiers) | the same | Closes the open overlay: a dialog, a sheet, then a menu or a select | the message you give with the dialog, the sheet or the menu; nothing, for a header menu or a select ([below](#escape)) |
| `F6` / `Shift+F6` | the same | Moves focus to the first control of the next / previous **zone** (header, sidebar, body, footer) | `cycle_zones` and `focus_zone` ([below](#f6-moves-between-zones)) |
| `↓` / `↑`, `Home` / `End` | the same | **Inside an open snora menu:** the next / previous item (wrapping), the first / last. With nothing focused, ↓ is the first item and ↑ the last ([Menus](menus.md#the-keyboard-inside-an-open-menu)) | nothing |
| `Ctrl+Tab` / `Ctrl+Shift+Tab`, and `Ctrl+PgDn` / `Ctrl+PgUp` | `Control+Tab` / `Control+Shift+Tab`, and `Shift+Cmd+]` / `Shift+Cmd+[` | Next / previous **tab**. **Wraps** from the last to the first, as browsers do | `.tabs(…)` |
| `Ctrl+1`…`Ctrl+9` | `Cmd+1`…`Cmd+9` | Tab *n*, or sidebar item *n*: whichever you chose with `.digits(…)`. `9` is the last; a digit beyond the count does nothing | `.digits(…)` and that destination |
| `Alt+↑` | `Cmd+↑` | The breadcrumb's parent: the crumb just before the current page | `.crumbs(…)` |

**Tab and Ctrl+Tab are different things, and both go round.** Tab moves *focus* through the controls; Ctrl+Tab changes the
*selected tab*. So a reader is never stuck at an end, and never left with nothing focused: while anything in the window can
take focus, a press of Tab leaves something focused. With one control, focus stays on it.

**The digits are the number row's physical keys,** so they work on every keyboard layout. On a French AZERTY keyboard,
`Ctrl+&`, the key marked 1, goes to destination 1. Named keys (Tab, the arrows, Page Up and Page Down) are matched as named.

**The macOS keys follow Apple's conventions, but they have not yet been checked on a Mac.** If one does not behave as this
table says, please tell us.

## The rules

1. **A shortcut does exactly what a click on that control does.** It publishes the same message, takes focus away from
   wherever it was, and makes that control the place Tab carries on from. A disabled control, or one not drawn, does
   nothing.
2. **A shortcut works unless the focused control uses that key, and a focused text field uses every arrow key, with any
   modifier.** A code editor keeps `Alt+↑`. A text field keeps `Cmd+↑` (macOS: start of text) and `Alt+↑`.
   **Ctrl (Cmd on macOS) with a key, and without Alt, never types a character** in anything `render` or `design::render`
   draws, overlays included. So `Ctrl+1` from a focused text field changes tab and types nothing, and an application's own
   listener hears `Ctrl+0` beside a field. Copy, cut, paste and select-all still work, and AltGr still types. A field an
   application places outside the element `render` returns is its own.
3. **Every shortcut needs a modifier** (Ctrl, Alt or Cmd). No single key is ever a shortcut, so a stray keystroke cannot
   trigger one.
4. **The keyboard does what the pointer can.** With a dialog, a sheet, an open header menu or select, or a menu in a
   slot, Tab, Enter and every shortcut reach only the overlay and the toasts. The one exception is the
   title or box of an open header menu or select: it keeps focus, and Enter on it closes the list.
5. **A click presses a control, and does not focus it.** No ring appears, and the next Tab carries on from the control you
   clicked. **So it does from a control that was disabled while it had focus.** There is one starting point at a time, the
   latest.

**Which keys snora's own controls use,** so that you can predict rule 2: a focused snora control, `snora::control` included,
uses Enter and Space, without Ctrl, Alt or the logo key, and nothing else. `Ctrl+Enter` is yours even while a snora control
has focus. The [form controls](form-controls.md) also use the keys in their table. A `text_input` or `text_editor` uses what
iced gives it, and every arrow key.

## Escape

| Your overlay has | Escape |
|---|---|
| a dialog or a sheet with `Closes::OutsideOrEscape(message)` or `Closes::EscapeOnly(message)` | publishes the message |
| a dialog or a sheet with `Closes::FromInside` | does nothing: a control inside it is the only way out |
| an element in the `header_menu` or `context_menu` slot | publishes the message given with it |
| an open header menu, control's context menu or select | asks for it to be closed: `MenuCloseRequested`, `on_open_change(false)` |

**With several open, the upper one answers alone:** a dialog before a sheet, and either before a menu. A list that is open inside one is
closed first. The deprecated `on_close_menus` is published instead for a list in the page, until it is removed in 0.82.0.

`EscapeOnly` is right for a question that a stray click must not answer
([which to choose](overlays.md#closing-an-overlay)). A focused text field in a dialog takes the first Escape itself; the second closes the dialog.

For an overlay of your own outside `AppLayout`, match the key yourself:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_keyboard.rs:keyboard_escape}}
```

## Shift+F10 and the Menu key

With focus in a control that has [a context menu](menus.md#a-controls-context-menu), they ask for it, and it opens beside the control.
Nothing to wire. With another modifier they are not these keys, and where the control has no such menu they are your application's.

## F6 moves between zones

The zones are the frame's parts: the header, the sidebar, the body and the footer. Route the key, from
`iced::keyboard::listen()`:

```rust,ignore
{{#include ../../../examples/book_snippets/src/guide_accessibility.rs:accessibility_f6}}
```

- **F6 / Shift+F6** move focus to the first control of the next / previous zone, **counted from the zone that holds focus
  when you press the key.** After a Tab, a click or a disabled control in the sidebar, F6 goes to the body.
- **A zone with nothing to focus is skipped.** The order wraps, and it does not mirror under right-to-left: the sidebar
  follows the header in either direction.
- **With focus in no zone** (nothing focused, or a toast), F6 goes to the first zone and Shift+F6 to the last.
- **F6 lands only on a zone's own controls, never inside an open menu.**
- **While the page is covered, F6 does nothing:** the zones are beneath the cover (rule 4).
- **F6 never presses anything.** Held, it keeps moving, one zone per repeat, as Tab does.

**Why you route it, when snora answers Tab and Escape by itself:** your application may already use F6, a debugger's "step
over" for instance, and an upgrade must not take a key away. snora answers Tab, Escape, and the keys inside its own controls
and menus. F6 and shortcuts are your application's to ask for.

## Under right-to-left

- **Tab, Shift+Tab, F6 and the tab shortcuts follow reading order** under both directions: start to end. Under `Rtl` that is
  right to left on screen. `Ctrl+Tab` goes to the declared next tab, which is the one on the left under `Rtl`.
- **Horizontal arrows follow the screen:** → moves right under both directions, as platforms do. Only a focused radio group
  or slider answers ← and →, and a focused text field keeps every arrow.
