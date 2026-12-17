# Contributing to Miyacca Mouse Calibration

Thanks for contributing! Miyacca is built to stay **lightweight, fast, token-efficient, and non-commercial**.

## License Notice
This project is licensed under the **PolyForm Noncommercial License 1.0.0** ([LICENSE](LICENSE)). All contributions must be compatible with non-commercial source-available distribution.

## Getting Started
1. Install Rust (`stable`, MSVC toolchain on Windows 10/11).
2. Optional (for Tier 2 kernel testing): install official signed [RawAccel](https://github.com/RawAccelOfficial/rawaccel/releases).
3. Clone and test:
   ```powershell
   git clone https://github.com/Yada912/Miyacca-Mouse-Calibration.git
   cd Miyacca-Mouse-Calibration
   cargo test --workspace
   ```

## Fast Orientation (Low-Token Workflow)
Instead of reading every file:
1. Open [graphify-out/GRAPH_REPORT.md](graphify-out/GRAPH_REPORT.md) or [graphify-out/graph.html](graphify-out/graph.html) to see the architecture map.
2. Use `graphify query "<concept>"` (or `graphify explain "<Symbol>"`) to jump straight to the exact module.
3. Keep new modules small and single-purpose (`miyacca-core` stays free of OS/UI dependencies).

## Pull Request Checklist
- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`
- Update `graphify-out/` via `graphify update .` if you added or moved Rust modules.
