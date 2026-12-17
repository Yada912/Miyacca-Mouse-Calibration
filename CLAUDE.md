# CLAUDE.md

Read [AGENTS.md](AGENTS.md) first for workspace boundaries, token-saving `graphify` commands, and test shortcuts.

Quick summary:
1. Run `graphify query "<topic>"` or inspect `graphify-out/GRAPH_REPORT.md` before scanning source files.
2. Keep pure logic in `crates/miyacca-core`, Windows APIs in `crates/miyacca-platform`, and UI in `crates/miyacca-app`.
3. Run `cargo test -p miyacca-core`, `cargo clippy --workspace --all-targets -- -D warnings`, and `graphify update .` before wrapping up.
