# Agent Notes & Architectural Invariants

## Architecture
- **Runtime**: Rust (`edition = "2021"`), HTTP server on `0.0.0.0:3000` (`PORT` / `BIND_ADDR` configurable).
- **Branches**:
  - `dev`: Active integration branch targeted by `agent/cycle-*` PRs.
  - `stage`: Promoted from `dev` after automated review & merge.
  - `prod`: Promoted from `stage` after verification.

## Completed
- Bootstrap zero-dependency Rust HTTP portfolio server (`src/main.rs`) with semantic HTML (`<header>`, `<main>`, `<footer>`), dark/light `prefers-color-scheme` tokens, and unit tests.
- Structured portfolio sections (About, Projects, Experience, Skills, Contact) with responsive CSS Grid (projects) / Flexbox (nav, skills chips), accessible `<nav aria-label>` with anchor links, `scroll-margin-top` for anchored sections, and unit tests covering sections, navigation, and layout.

- Keyboard accessibility completed: skip-to-content link targeting focusable `<main tabindex="-1">`, `:focus-visible` outlines with `:focus`/`:not(:focus-visible)` fallback for older browsers, native ARIA landmarks (`header`/`nav`/`main`/`footer`) with `aria-label`/`aria-labelledby`, covered by unit tests.
- Repo hygiene: `target/` build artifacts were accidentally committed on the agent branch (72-file PR diff). Added `/target` to `.gitignore` and squashed the branch onto `dev` so the PR diff stays <= 10 files. CI `cargo fmt` failure was an environment issue (rustfmt component missing in CI toolchain); code is fmt-clean locally.

## Prioritized Backlog
1. Add theme toggle persistence (`localStorage` + FOUC-free inline script) and `aria-pressed` state.
2. Add unit/integration tests for all HTTP routes, status codes, and HTML escaping.