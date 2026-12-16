# Recipe index

Recipes are copy-paste doc patterns built from Snora Design primitives.
They are not stable public APIs — they are starting points you adapt for
your application.

See [Recipes and dogfood process](../../contributing/recipes.md) for the
nine-section format, promotion criteria, and the dogfood feedback template.

## Catalog

| Recipe | Primitives used | Promotion status | Added |
|---|---|---|---|
| [Empty state](empty-state.md) | `card::surface`, `button::primary` | Recipe | v0.23 |
| [Background task card](background-task.md) | `card::surface`, `progress::row`, `button::ghost` (and optionally `chip::filter` for a pause toggle) | Recipe | v0.23 |
| [Friendly error recovery notice](error-recovery.md) | `notice::Notice` (its `action` and `dismiss`) | Recipe | v0.23 |
| [Result card](result-card.md) | `card::surface`, `card::selected`, `design::control`, `chip::tag` | Recipe | v0.23 |
| [An option that cannot be chosen yet](unavailable-option.md) | `radio_group` (its `disabled_options`) | Recipe | v0.71 |
| [Say what is missing, instead of disabling](say-whats-missing.md) | `button::primary` | Recipe | v0.74 |

## Status key

| Status | Meaning |
|---|---|
| **Recipe** | Copy-paste pattern; no stability guarantee |
| **Candidate** | Active consideration for promotion; feedback welcome |
| **Promoted** | Moved to a stable primitive — see link |
