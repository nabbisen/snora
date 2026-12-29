<div align="center">
  <img src="assets/snora-eyecatch.png" alt="Snora" width="200" height="200">
</div>

# Snora documentation

snora is a small layout and overlay framework for [iced](https://iced.rs) desktop applications. This book holds the tutorials,
the guides, the reference and the contributor notes. The API reference, function by function, is on
[docs.rs](https://docs.rs/snora).

**The book describes the current release.** What changed in each release, and what to do about it, is in the
[migration guides](guides/migrations.md) and the [CHANGELOG](https://github.com/nabbisen/snora/blob/main/CHANGELOG.md). What is
expected next is in the [ROADMAP](https://github.com/nabbisen/snora/blob/main/ROADMAP.md).

## I am new to snora

Read these in order. Each is short and self-contained.

1. [Install](getting-started/01-install.md) — add snora to your `Cargo.toml`.
2. [Hello, snora](getting-started/02-hello-world.md) — the smallest working app.
3. [Add a header, sidebar, footer](getting-started/03-add-a-header.md) — fill the skeleton.
4. [Toasts](getting-started/04-toasts.md) — notifications with framework-managed lifetime.
5. [When to use snora](getting-started/05-when-to-use.md) — fit and non-fit guidance.
6. [The workbench example](getting-started/06-workbench.md) — the chrome and overlays together.
7. [Starter application](getting-started/07-starter-application.md) — a small complete app to copy.

## I have used snora before

Pick the topic you need. These are some starting points; the sidebar lists
every guide.

- [Keyboard map](guides/keyboard.md) — every key, and what it does
- [Where focus goes](guides/focus.md) — when something opens, closes or is disabled
- [Form controls](guides/form-controls.md) — checkbox, toggle, radio group, select, slider, text input
- [Accessibility](guides/accessibility.md) — what snora guarantees, and what is yours
- [Overlays](guides/overlays.md) — dialogs, sheets, context menus
- [Menus](guides/menus.md) — header menus and context menus
- [Direction and ABDD](guides/direction.md)
- [Icons](guides/icons.md) — text, Lucide, SVG
- [Testing UI logic without a renderer](guides/testing.md)
- [Migrating between versions](guides/migrations.md)

## I want to look up a specific symbol or layout

Some starting points; the sidebar lists every reference page.

- API reference (per-symbol): [docs.rs/snora](https://docs.rs/snora) / [docs.rs/snora-core](https://docs.rs/snora-core)
- [Architecture overview](reference/architecture.md) — what each of the six crates contributes
- [Vocabulary cheatsheet](reference/vocabulary.md) — every public enum of `snora-core` at a glance
- [Built-in widgets](reference/widgets.md) — the prefab `app_header` / `app_side_bar` / etc.
- [Binary size budget](reference/binary-size-budget.md) — how snora's contribution to executable size is tracked across releases.

## I want to contribute

Some starting points; the sidebar lists every contributor page:

- [Internal architecture](contributing/architecture.md)
- [Design decisions](contributing/design-decisions.md) — why the API looks the way it does
- [Adding a new overlay kind](contributing/adding-an-overlay.md)
- [Feature-gating criteria](contributing/feature-gating-criteria.md) — when to split the `widgets` feature
- [Release process](contributing/release-process.md)
