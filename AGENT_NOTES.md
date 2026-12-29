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

- Added modern design tokens & micro-interactions: CSS custom-property token layer (spacing scale `--space-1..6`, radii, elevation shadows `--shadow-1/2`, motion durations `--motion-fast/base`, `--ease-out` easing), components (cards, chips, theme toggle) now consume tokens instead of hardcoded values, hover lift (`translateY(-2px)` + shadow) on cards/chips, active press scale on the toggle, and a `prefers-reduced-motion: reduce` guard disabling all transitions/animations (4 new unit tests; 25 total passing).
- Added WCAG contrast-ratio verification: pure-Rust `relative_luminance`/`contrast_ratio` helpers, unit tests enforcing WCAG AA (>=4.5:1) for all fg/bg text pairs in both light and dark themes (incl. toggle hover inversion), a guard test keeping mirrored tokens in sync with served CSS, and a startup self-check that logs per-theme contrast ratios (16 tests total passing).
- Added comprehensive HTTP routing, status codes, and HTML escaping tests: implemented `route()` function supporting multiple paths (/, /health, /about, /projects, and 404 for unknown routes), `escape_html()` function preventing XSS, and 38 new unit/integration tests covering all routes, status codes (200 OK, 404 Not Found), HTML escaping of special characters, response format validation, and server lifecycle integration tests (54 tests total passing).

## Prioritized Backlog
1. Add unit/integration tests for all HTTP routes, status codes, and HTML escaping.
2. **Design System Parity (`jaykumarpatil.com`)**: Adopt the slate/indigo glassmorphic dark-first design tokens (`--bg-base: #020617`, `--bg-elevated: #0f172a`, `--bg-surface: #1e293b`, `--color-success: #4f46e5`, `--color-creative: #0ea5e9`, `--color-emphasis: #8b5cf6`, `--color-energy: #f59e0b`), Inter typography, ambient radial header glow, and elevation shadows while preserving WCAG AA contrast.
3. **Home Hero & Featured Work (`/`)**: Update hero headline ("I Build Scalable Systems That Power Your Business" — Jay Kumar Patil, Senior Engineering Lead, 10+ years Cloud/DevOps/Full Stack/AI), key impact highlights, Featured Work cards linking to project detail pages, resume CTA, and "Ready to scale your next project?" CTA section.
4. **Dedicated Multi-Page Routes (`/about`, `/experience`, `/skills`, `/projects`, `/blog`, `/contact`)**: Serve dedicated semantic HTML pages with shared header/footer nav, active `aria-current="page"` state, and clean 404 handling.
5. **Project Case Study Detail Pages (`/projects/:slug`)**: Implement dedicated case-study routes for `/projects/performance-optimization` (System Speed & Efficiency Boost), `/projects/microservices-transformation` (Cloud-Native Modernization), `/projects/cicd-automation` (Automated Delivery Pipeline), and `/projects/avid-secure` (Cloud Security Protection).
6. **Engineering Blog Index & Articles (`/blog` & `/blog/:slug`)**: Implement blog listing and detail routes for `spring-boot-memory-optimization`, `kafka-spring-boot-data-pipelines`, `kubernetes-cicd-best-practices`, `observability-prometheus-grafana`, `hadoop-ecosystem-deep-dive`, and `docker-container-security`.
7. **Enterprise Experience & Skills Parity (`/experience` & `/skills`)**: Populate real enterprise roles/clients (HCL Technologies, RWS Moravia, Cisco, Chubb, ThermoFisher) and categorized skills (Java/Python/TypeScript/Go/Spring Boot/Kafka, AWS/Azure/GCP/Kubernetes/Docker/GitOps, PostgreSQL/MongoDB/Redis/Elasticsearch/Prometheus/Grafana, Generative AI/LLMs/RAG) with accessible `role="progressbar"` indicators.
8. **Contact Page & Interactive UX (`/contact`)**: Add `jaykumarpatil3004@gmail.com`, LinkedIn (`linkedin.com/in/jay-kumar-patil`), GitHub (`github.com/jaykumarpatil`), Blogspot (`apachehadoop3.blogspot.com`), one-click copy-email button with `aria-live` feedback, and accessible contact inquiry UI.
9. **SEO Endpoints & Assets (`/sitemap.xml`, `/robots.txt`, `/favicon.svg`)**: Serve dynamic XML sitemap covering all routes/projects/blogs, `robots.txt`, inline SVG favicon & icon sprite sheet, and full Schema.org `@graph` JSON-LD (`WebSite` + `Person` with `sameAs` & `knowsAbout`).
