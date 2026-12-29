# Agent Notes & Architectural Invariants

## Architecture
- **Runtime**: Rust (`edition = "2021"`), HTTP server on `0.0.0.0:3000` (`PORT` / `BIND_ADDR` configurable).
- **Branches**:
  - `dev`: Active integration branch targeted by `agent/cycle-*` PRs.
  - `stage`: Promoted from `dev` after automated review & merge.
  - `prod`: Promoted from `stage` after verification.

## Completed
- Bootstrap zero-dependency Rust HTTP portfolio server (`src/main.rs`) with semantic HTML (`<header>`, `<main>`, `<footer>`), dark/light `prefers-color-scheme` tokens, and unit tests.
- Added structured portfolio sections (About, Projects, Experience, Skills, Contact) with responsive CSS Grid/Flexbox layout and an accessible `<nav>` with anchor links; covered by new unit tests.

## Prioritized Backlog
2. Add keyboard focus-visible states, skip-to-content link, and ARIA landmarks/labels verified with Playwright.
3. Add theme toggle persistence (`localStorage` + FOUC-free inline script) and `aria-pressed` state.
4. Add unit/integration tests for all HTTP routes, status codes, and HTML escaping.
