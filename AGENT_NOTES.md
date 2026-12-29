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
- Added explicit ARIA landmark roles (`banner`, `main`, `contentinfo`), labeled skip-to-content link, `role="list"`/`listitem` semantics for the experience timeline, and unit tests asserting focus-visible styles, skip link, and ARIA landmarks/labels (Playwright e2e deferred: no Node/Playwright toolchain in CI image).

- Added modern design tokens + micro-interactions: `--shadow`/`--shadow-hover` elevation tokens (theme-aware), `--dur`/`--ease` motion tokens, card hover lift, animated nav underline (gradient background-size), chip hover scale, and a `prefers-reduced-motion` guard that neutralizes transitions/transforms (4 new unit tests; 16 total passing).
- Added theme toggle persistence: FOUC-free inline `<head>` bootstrap script applies stored `localStorage` theme before first paint, explicit `:root[data-theme="light"|"dark"]` token overrides, and a header toggle button with synced `aria-pressed` state (4 new unit tests; 12 total passing).

## Prioritized Backlog
1. Add unit/integration tests for all HTTP routes, status codes, and HTML escaping.
