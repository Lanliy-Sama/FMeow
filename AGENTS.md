# AGENTS.md

This file is the entry point for AI coding agents working in this repository. It reflects the repository after the
Flutter frontend was replaced by the GPUI application; the historical Flutter-era guides under `.agents/` are kept for
reference but no longer describe how to build or change anything.

## What lives here

- `gpui/` — the application: one Rust crate (`fmeow-gpui`) on the gpui toolkit, driving the Meow kernel's REST/WS
  external controller. `gpui/src/app.rs` is the shell and router, `gpui/src/meow/` the kernel client and runtime,
  `gpui/src/views/` one module per page, `gpui/src/theme/` the design tokens, `gpui/src/icons.rs` the glyph set.
- `services/helper/` — a small Rust helper crate used by tooling.
- `tool/` — shell and site tooling (`build_site.sh` for `site/`, git hooks in `tool/hooks/`). The `.dart` scripts of
  the Flutter era are gone.
- `PORTING.md` — the authoritative record of the Flutter → GPUI port: design tokens, API mapping, and what remains.
- `assets/`, `snapshots/`, `site/` — images, screenshots and the website; data only.

## Working on `gpui/`

- Design tokens (`gpui/src/theme.rs`, `theme/schemes.rs`) are ported one-to-one from prism_ui and the original
  Flutter sources; keep new constants in the same style and units instead of inventing values.
- Icons are painted glyph paths (`icons.rs`), not assets; extend the same 24-grid system.
- Kernel interaction goes through `meow/runtime.rs` commands and the `Snapshot`; views never call HTTP themselves.
- The vendored `gpui/vendor/xattr-0.2.3` patch exists because of a libc errno change on Linux; see `gpui/Cargo.toml`.

## Build and check

- `make build` (or `cd gpui && cargo build --release`) builds the app; `make rust-check` formats and tests
  `services/helper`.
- Linux needs the gpui system libraries listed in `README.md` and `.github/workflows/nightly.yml`.
- Every push builds all three desktop platforms and republishes the `Nightly` release; keep `main` compilable.

## Highest Priority Rules

- Implement an explicitly requested, scoped, low-risk change directly; ask only when ambiguity, destructive impact,
  extra authority, or scope expansion could change the result.
- A comment carries only what the code cannot say; the `comment-density` gate fails a file whose added lines exceed
  5% standalone comments.
- Commits follow Conventional Commits and carry no `Co-authored-by` trailer for a coding agent.
- Never write machine-local identifiers into the repository: a home directory or user name, an absolute checkout
  path, a host name, or a personal email.
- Do not reintroduce non-Rust application code (Flutter/Dart, web views, scripting languages); the project's goal is
  to stay pure Rust.
