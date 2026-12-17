# AGENTS.md

Token-efficient contributor guide for AI agents and developers working on **Miyacca Mouse Calibration**.

## 1. Graphify-First Rule (Read Less, Know More)
`graphify-out/graph.json` and `graphify-out/GRAPH_REPORT.md` map the entire workspace.
- **Always query the graph before grepping or opening files:**
  - `graphify query "<question>"` for broad module/feature lookup
  - `graphify path "<NodeA>" "<NodeB>"` to trace call/data flows
  - `graphify explain "<Symbol>"` for focused inspection
- Only read the exact line range you need (`100-150` lines max).
- After modifying Rust files, refresh the AST graph at zero LLM token cost:
  - `graphify update .`

## 2. Workspace Map
- `crates/miyacca-core/` — Pure Rust (zero OS/GUI deps):
  - `math.rs`: `Vec2`, 16-bin `PolarGainCurve`, `cardinal_metrics`
  - `filter.rs`: `SpikeClamp`, `OneEuroFilter`, `FractionalAccumulator`, `MotionProcessor`
  - `calibrate.rs`: `CalibrationSession`, `CalibrationParams`, `CalibrationPath` (`FullSuite`, `OrbitalLoop`, `PointToPointSnap`, `EightWayStar`, `MultiZoneGrid`, `SpeedRamp`, `Custom`), `CustomCalibrationPath`
  - `motion_style.rs`: `MotionStyle`, `StyleCategory`, `StyleAccelMode`, `compose_effective_profile`
  - `profile.rs`: `DeviceKind`, `SurfaceProfile`, `AppRule`, `AppConfig`
  - `rawaccel.rs`: `project_to_rawaccel`, `diff_summary`
  - `theme.rs`: `UiThemePreset` (Dark/Light/Transparent, colors, fonts, geometry, layout)
- `crates/miyacca-platform/` — Windows OS layer (`windows-sys`):
  - `raw_input.rs`: read-only `WM_INPUT` delta listener
  - `rawaccel_backend.rs`: Tier 2 `\\.\rawaccel` probe + rate-limited `writer.exe`
  - `hook_backend.rs`: Tier 1 `WH_MOUSE_LL` fallback + `Ctrl+Alt+Esc` kill-switch
  - `active_app.rs`: foreground app polling + anti-cheat process detection
  - `devices.rs`: mouse enumeration & `VID/PID` extraction
- `crates/miyacca-app/` — Lightweight `eframe`/`egui 0.31` GUI + `tray-icon`:
  - `style.rs`, `app.rs`, `main.rs`, `views/*`, `widgets/*`

## 3. Lean Verification Commands
Run the smallest check first:
```powershell
cargo test -p miyacca-core
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all -- --check
```

## 4. Non-Negotiable Constraints
- Keep `miyacca-core` 100% OS- and UI-agnostic.
- Never use `Interception` or unverified kernel injection; keep Tier 2 strictly via signed RawAccel (`rawaccel.sys`) and keep Tier 1 fallback auto-paused when anti-cheat processes run.
- Preserve `Ctrl+Alt+Esc` kill-switch and `[0.2, 5.0]` gain bounds.
- Keep modules focused and under ~300 lines so future edits stay cheap.
- Respect `LICENSE` (**PolyForm Noncommercial License 1.0.0**).
