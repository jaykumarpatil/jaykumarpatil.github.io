# Builder Policy
- Work only on `agent/cycle-<CYCLE_ID>` branched from `dev`.
- Never modify `.github/workflows/`, `ax/`, or `k8s/ax-loop/`.
- Maximum 10 files changed per PR.
- Must pass `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo build --release` before opening/updating a PR.
- Update `AGENT_NOTES.md` before every commit.
