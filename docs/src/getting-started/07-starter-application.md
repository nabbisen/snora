# 7 — Starter application

The starter example (`snora-example-starter`) is a minimal but complete
Snora application you can copy and expand. It is intentionally smaller
than the [workbench](06-workbench.md): everything you need, nothing you
don't.

## What it demonstrates

| Pattern | Where |
|---|---|
| `AppLayout` assembly | `view()` — assembles header, sidebar, body, footer |
| Header menu with close sink | `menu_open` state + `on_close_menus` |
| Dialog with Escape close | `show_dialog` state + `on_close_modals`: Escape closes it with nothing to wire (Law 7, from 0.55) |
| Keyboard: Tab between controls | `keyboard::listen()` + `snora::keyboard::traverse` in `update` (iced binds no Tab of its own) |
| Transient toast | `toasts: Vec<Toast<Message>>`, removed on its dismiss message; snora keeps its time ([toasts](04-toasts.md)) |
| LTR/RTL toggle | `direction: LayoutDirection` + `ToggleDirection` message |
| Tab bar | `TabBar` + `TabAction` message |
| Sidebar navigation | `SideBar` + `SideBarItem` |
| Appearance, text size and target size | the Settings tab: four `design::radio_group`s, and Ctrl+Plus, Ctrl+Minus and Ctrl+0 for the text size ([the recipes](../design/soft-presets.md#choosing-one), [text size](../design/text-and-target-size.md)) |
| The design path | `snora::design::render::render(layout, &tokens)`, with every text sized from the tokens (0.71) |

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
   are the Snora close-sink messages; everything else is app logic.
4. **Update** — pure state mutation. Shows the Law 2 pattern (clear menus
   before opening a modal), and routes Tab with `snora::keyboard::traverse`.
   Escape needs no code: the engine closes a menu or dialog that has a close
   message.
5. **View** — builds slots with prefab widgets, assembles `AppLayout`,
   hands it to `snora::design::render::render` with the tokens (the design
   path, since 0.71, so that the text scale reaches everything). The comment on `direction` explains why
   one field drives all mirroring.
6. **Main** — `iced::application`, with the subscriptions.

*(Corrected 2026-11-28, from the 0.67 audit: this gave a line count and
four sections, and said `LayoutDirection` was the only snora state.
Corrected again, from the 0.73 book review: the source has six sections, and
the state also holds the reader's appearance, text size and target size.)*

## Following the system's appearance (recommended)

The starter's Settings tab lets the reader choose a scheme and a contrast level inside the application. **Also follow the
system** (the opt-in `system-appearance` feature, see [Install](01-install.md#optional-features)): the person sets their
preference once, in their system, and the starter starts from it. Keep the system's value as the *default* and the Settings
tab's choice as an override the reader made on purpose; until the system answers, the starter's own default stands. Do not also
read `iced::system::theme`. The [accessibility guide](../guides/accessibility.md#what-follows-the-system-per-platform) has the
code and what each platform reports.

## Expanding the starter

| Want to add | Look at |
|---|---|
| Sheet overlay | `examples/sheet` |
| Context menu | `examples/context_menu` |
| All surfaces together | `examples/workbench` |
| Custom icons | `docs/src/guides/icons.md` |
| RTL deep-dive | `docs/src/guides/direction.md` |

The starter is a **recommended pattern**, not a required architecture.
Snora does not own your domain state, routing, persistence, or async
work. It owns the skeleton and its overlay stack, and ships the widgets
and helpers the starter calls (the controls, the toast lifetime, the Tab
router). *(Corrected 2026-11-30, from the 0.68 coverage triage: this said snora owns only the skeleton
and its overlay stack.)*
