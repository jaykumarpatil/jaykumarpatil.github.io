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

- Added SEO & OpenGraph metadata: `<meta name="description">`, robots/author tags, canonical URL, full OpenGraph set (og:type/title/description/url/site_name/image/image:alt/locale), Twitter Card tags (summary_large_image), and JSON-LD `Person` structured data (schema.org) in `<head>`; covered by 5 new unit tests (17 total passing).
- Added theme toggle persistence: FOUC-free inline `<head>` bootstrap script applies stored `localStorage` theme before first paint, explicit `:root[data-theme="light"|"dark"]` token overrides, and a header toggle button with synced `aria-pressed` state (4 new unit tests; 12 total passing).

- Added WCAG contrast-ratio verification (layout-a11y): Rust helpers compute sRGB relative luminance and WCAG 2.x contrast ratios, plus a CSS custom-property token parser; 6 new unit tests assert every text/background pair in both light and dark themes (and the theme-toggle hover inversion) meets AA (>= 4.5:1), guarding future color changes (23 tests passing).

## Prioritized Backlog
1. Add unit/integration tests for all HTTP routes, status codes, and HTML escaping.
