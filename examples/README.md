# Snora examples

Each directory is an independent Cargo workspace member. Run any example with:

```bash
cargo run -p <crate-name>
```

## Acceptance matrix

The following examples collectively form the release acceptance matrix. Every
example in this table must compile (`cargo check --workspace --all-features`)
before a release is tagged.

It is the runnable set. The other crates here are infrastructure, compiled in CI like the rest and never published:
`book_snippets` holds the book's compiled code, the four `size_probe_*` crates are measured by the binary-size workflow, and
`opt_out_probe` and `gpu_free_probe` are applications whose dependencies CI inspects.

| Crate | Purpose | Surface demonstrated |
|---|---|---|
| `snora-example-hello` | Minimal app | `AppLayout::new(body)` + `render` — smallest working Snora app |
| **`snora-example-starter`** | **Recommended starting point** | Header menu, dialog, toast, LTR/RTL toggle — minimal but complete |
| `snora-example-skeleton` | Full skeleton | Prefab `app_header`, `app_side_bar`, `app_footer`; slot injection |
| `snora-example-header-menu` | Header menus | `Menu` + `MenuItem` through `app_header`; the dropdown asks to be closed (`MenuCloseRequested`) |
| `snora-example-context-menu` | Context menus | `snora::widget::context_menu`: a right-click, Shift+F10 and the Menu key ask for the menu; a "…" button for touch |
| `snora-example-dialog` | Dialog overlay | `Dialog`; modal dim; outside-click and button close |
| `snora-example-sheet` | Sheet overlay | `Sheet` at all four `SheetEdge` values; `SheetSize` variants |
| `snora-example-toast` | Toast lifecycle | All five `ToastIntent` values; all six `ToastPosition` anchors; nothing to wire for the time |
| `snora-example-rtl` | ABDD / direction | Live LTR↔RTL toggle; sidebar/sheet/toast anchor mirroring |
| `snora-example-tab` | Tab bar | `TabBar`, `Tab`, `TabAction`; direction-aware tab order |
| `snora-example-breadcrumb` | Breadcrumb | `Crumb::ancestor`/`leaf`; `BreadcrumbAction`; RTL separator flip |
| `snora-example-multi-view` | Sidebar navigation | `SideBar`, `SideBarItem`; active-view highlighting |
| `snora-example-workbench` | **All surfaces together** | Header, sidebar, menus, dialog, sheet, toasts (all intents/positions), tab bar, breadcrumb, LTR/RTL toggle |
| `snora-example-design-workbench` | **Snora Design visual QA** | Token presets, high contrast, buttons (all variants/states), cards, notices (all tones), chips (filter/removable), progress (tones, indeterminate), typography |
| `snora-example-responsive` | Width-aware layout | `responsive_render`; application-chosen threshold dropping the sidebar below 600px |
| `snora-example-responsive-body` | Width-aware layout, engine-only | `responsive_render` varying `body`'s own composition (a tab bar) by width; no prefab widgets, no `side_bar` — for consumers who compose their own chrome into `body` |

## Manual QA: design workbench

The design workbench is the primary manual regression target for Snora Design.
Run with:

```bash
cargo run -p snora-example-design-workbench
```

QA checklist, for each of the eight presets:

- Verify all button variants render: primary, secondary, ghost, danger, disabled.
- Verify card variants: surface, raised, selected.
- Verify all notice tones (Info, Success, Warning, Danger, Accent) render
  with legible text; verify dismiss and action buttons are reachable.
- Verify filter chips: selected (solid accent bg) vs unselected state.
- Verify removable chips: label and × button both reachable.
- Verify progress: determinate at various values; the indeterminate suffix
  ("…") visible; each tone shown.
- Inspect typography scale for visible line-height rendering.
- Confirm high-contrast presets show strong border and text contrast.

## Manual QA: workbench

The [workbench page](../docs/src/getting-started/06-workbench.md) has the checklist, and says which of its items tests hold.

## Icons

Every runnable example uses `Icon::Text`. For `lucide-icons` and `svg-icons`, see the
[icons guide](../docs/src/guides/icons.md); its code compiles in `book_snippets`.

## Adding a new example

1. Create `examples/<name>/Cargo.toml` following the pattern of existing
   examples (`publish = false`, `version.workspace = true`).
   It is a workspace member with no other edit.
2. If it needs `default-features = false`, it pins `snora`'s version by hand,
   and every minor release edits it.
3. Add a `//!` doc comment at the top of `src/main.rs` listing the surfaces
   demonstrated and the `cargo run` command.
4. Add a row to the acceptance matrix above.
5. If the example is direction-sensitive, complete the
   [ABDD checklist](../docs/src/contributing/abdd-checklist.md).
