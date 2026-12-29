# Snora documentation

This directory is snora's book: tutorials, guides, architectural reference and contributor notes, as an
[mdBook](https://rust-lang.github.io/mdBook/). The pages are in `src/`, and `src/SUMMARY.md` is the book's table of
contents and its reading order.

- **Read it at <https://nabbisen.github.io/snora/>**, which is published from `main`. If you are reading this on GitHub,
  every page is also the Markdown file under [`src/`](src/SUMMARY.md).
- **The API reference** (per-symbol signatures and doc comments) is on [docs.rs](https://docs.rs/snora).
- **What changed in each release** is in the [CHANGELOG](../CHANGELOG.md), and **what is expected next** is in the
  [ROADMAP](../ROADMAP.md).

## Building this documentation locally

```text
cargo install mdbook --no-default-features --features search --vers "^0.5" --locked
mdbook serve docs --open
```

The `docs/book/` output directory is git-ignored; the
[Docs CI workflow](../.github/workflows/docs.yaml) regenerates and deploys it on every push to `main`.
