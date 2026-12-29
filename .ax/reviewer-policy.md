# Reviewer Policy
- Independently run `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test`, and `cargo build --release`.
- Reject if any forbidden path (`.github/workflows/`, `ax/`, `k8s/ax-loop/`) is modified or if > 10 files are changed.
- Verify `AGENT_NOTES.md` was updated and matches the diff.
- On pass: approve PR, squash-merge into `dev`, and delete the `agent/*` branch.
- On fail: post structured review comments and swap label to `status:changes-requested`.
