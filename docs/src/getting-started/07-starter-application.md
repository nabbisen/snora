# 7 — Starter application

The starter example (`snora-example-starter`) is a minimal but complete
Snora application you can copy and expand. It is intentionally smaller
than the [workbench](06-workbench.md): everything you need, nothing you
don't.

## What it demonstrates

| Pattern | Where |
|---|---|
| `AppLayout` assembly | `view()` — assembles header, sidebar, body, footer |
| Header menu that closes on an outside click or Escape | `menu_open` state + the message `header_menu` takes with the menu |
| Dialog with Escape close | `show_dialog` state + `Closes::OutsideOrEscape`: Escape closes it with nothing to wire |
| Keyboard: Tab between controls | nothing to wire: `render` answers Tab and Shift+Tab |
| Transient toast | `toasts: Vec<Toast<Message>>`, removed on its dismiss message; snora keeps its time ([toasts](04-toasts.md)) |
| LTR/RTL toggle | `direction: LayoutDirection` + `ToggleDirection` message |
| Tab bar | `TabBar` + `TabAction` message |
| Sidebar navigation | `SideBar` + `SideBarItem` |
| Appearance, text size and target size | the Settings tab: four `design::radio_group`s, and Ctrl+Plus, Ctrl+Minus and Ctrl+0 for the text size ([the recipes](../design/soft-presets.md#choosing-one), [text size](../design/text-and-target-size.md)) |
| The design path | `snora::design::render::render(layout, &tokens)`, with every text sized from the tokens |

## Running it

```bash
cargo run -p snora-example-starter
```

## Code walkthrough

The source is split into six sections with inline comments: State,
Appearance, Message, Update, View and Main.

1. **State** (`struct App`) — overlay flags, navigation state, the toast
   queue, and what the reader chose for appearance, text size and target size.
   Nothing Snora-specific beyond `LayoutDirection` and the toasts.
2. **Appearance** — the choices a reader makes, labelled in the application's
   own words.
3. **Message** — one variant per user action. `CloseMenus` / `CloseModals`
   are the messages snora sends when an overlay is closed; everything else is app logic.
4. **Update** — pure state mutation. Shows the Law 2 pattern (clear menus
   before opening a modal). Tab and Escape need no code:
   `render` moves focus, and closes a menu or dialog that has a close message.
5. **View** — builds slots with prefab widgets, assembles `AppLayout`,
   hands it to `snora::design::render::render` with the tokens (the design
   path, so that the text scale reaches everything). The comment on `direction` explains why
   one field drives all mirroring.
6. **Main** — `iced::application`, with the subscriptions.

## Following the system's appearance (recommended)

The starter's Settings tab lets the reader choose a scheme and a contrast level inside the application. **Also follow the
system** (the opt-in `system-appearance` feature, see [Install](01-install.md#optional-features)): the person sets their
preference once, in their system, and the starter starts from it. Keep the system's value as the *default* and the Settings
tab's choice as an override the reader made on purpose; until the system answers, the starter's own default stands. Do not also
read `iced::system::theme`. [Following the system's appearance](../guides/system-appearance.md) has the
code and what each platform reports.

## Expanding the starter

| Want to add | Look at |
|---|---|
| Sheet overlay | `examples/sheet` |
| Context menu | `examples/context_menu` |
| All surfaces together | `examples/workbench` |
| Custom icons | [Icons](../guides/icons.md) |
| Right-to-left in depth | [Direction and ABDD](../guides/direction.md) |

The starter is a **recommended pattern**, not a required architecture.
Snora does not own your domain state, routing, persistence, or async
work. It owns the skeleton and its overlay stack, and ships the widgets
and helpers the starter calls (the controls, the toast lifetime, the Tab
router).
