# Graph Report - Miyacca-Mouse-Calibration  (2026-12-17)

## Corpus Check
- 46 files · ~20,025 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 2 file(s) not represented in the graph (top: (none) 2)

## Summary
- 456 nodes · 897 edges · 24 communities (17 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 43 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `34e2bd73`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SurfaceProfile
- polar_diff.rs
- MiyaccaApp
- UiThemePreset
- BackendManager
- UserModeHookBackend
- math.rs
- RawAccelBackend
- src/calibrate.rs
- dashboard.rs
- miyacca-core/src/lib.rs
- render_calibrate
- AGENTS.md
- current_foreground_app
- miyacca-app
- Contributing to Miyacca Mouse Calibration
- main.rs
- bug_report.md
- feature_request.md
- PULL_REQUEST_TEMPLATE.md

## God Nodes (most connected - your core abstractions)
1. `SurfaceProfile` - 32 edges
2. `MiyaccaApp` - 26 edges
3. `UiThemePreset` - 26 edges
4. `Palette` - 24 edges
5. `render_calibrate()` - 17 edges
6. `CalibrationSession` - 17 edges
7. `AppConfig` - 17 edges
8. `RawAccelBackend` - 17 edges
9. `CalibrateState` - 15 edges
10. `BackendManager` - 15 edges

## Surprising Connections (you probably didn't know these)
- `render_calibrate()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/style.rs
- `render_fullscreen_arena()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/style.rs
- `render_panel()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/dashboard.rs → crates/miyacca-app/src/style.rs
- `render_calibrate()` --calls--> `icon_pill_button()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/icons.rs
- `render_calibrate()` --calls--> `keycap_badge()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/icons.rs

## Import Cycles
- None detected.

## Communities (24 total, 7 thin omitted)

### Community 0 - "SurfaceProfile"
Cohesion: 0.15
Nodes (6): AppConfig, AppRule, default_anti_cheat_watchlist(), DeviceKind, MouseDeviceSpec, SurfaceProfile

### Community 1 - "polar_diff.rs"
Cohesion: 0.26
Nodes (8): draw_dashed_circle(), draw_live_comparison_pad(), draw_polar_and_pad(), draw_polar_mini(), draw_polar_radar(), draw_trail_in_box(), legend_dot(), paint_radial_fill()

### Community 2 - "MiyaccaApp"
Cohesion: 0.07
Nodes (12): build_tray(), config_path(), load_config(), make_crosshair_icon(), MiyaccaApp, push_trail(), save_config(), Tab (+4 more)

### Community 3 - "UiThemePreset"
Cohesion: 0.06
Nodes (27): apply_theme_to_ctx(), color_edit_hex(), hex_to_color(), Palette, panel_frame(), root_frame(), ProfilesAction, ProfilesViewState (+19 more)

### Community 4 - "BackendManager"
Cohesion: 0.18
Nodes (4): BackendPreference, BackendManager, BackendStatus, CalibrationBackend

### Community 5 - "UserModeHookBackend"
Cohesion: 0.12
Nodes (4): HOOK_STATE, HookSharedState, is_kill_switch_pressed(), UserModeHookBackend

### Community 6 - "math.rs"
Cohesion: 0.08
Nodes (16): apply_angle_snap(), FractionalAccumulator, LowPass, MotionProcessor, OneEuroFilter, smoothing_factor(), SpikeClamp, avg_bins() (+8 more)

### Community 7 - "RawAccelBackend"
Cohesion: 0.18
Nodes (6): active_settings_path(), query_rawaccel_driver_version(), RAWACCEL_WRITE_COOLDOWN, RawAccelBackend, RawAccelVersion, write_via_writer_exe()

### Community 8 - "src/calibrate.rs"
Cohesion: 0.09
Nodes (15): angle_to_bin(), ArenaSize, CalibrationParams, CalibrationPath, .ALL, CalibrationSession, circular_smooth(), COMPASS_ANGLES_DEG (+7 more)

### Community 9 - "dashboard.rs"
Cohesion: 0.15
Nodes (11): DashboardAction, DashboardContext, format_signed_pct(), merge(), render_dashboard(), render_panel(), icon_pill_button(), IconKind (+3 more)

### Community 10 - "miyacca-core/src/lib.rs"
Cohesion: 0.08
Nodes (7): rawaccel_projection_contains_verified_keys(), CalibrationDiff, diff_summary(), project_to_rawaccel(), enumerate_mice(), extract_vid_pid(), infer_device_kind()

### Community 11 - "render_calibrate"
Cohesion: 0.17
Nodes (6): CalibrateAction, CalibrateState, finalize_named(), render_calibrate(), render_fullscreen_arena(), draw_follow_dot_arena()

### Community 12 - "AGENTS.md"
Cohesion: 0.06
Nodes (23): 1. Graphify-First Rule (Read Less, Know More), 2. Workspace Map, 3. Lean Verification Commands, 4. Non-Negotiable Constraints, 1. Crate Boundaries, 2. Real-Time Math Pipeline, 3. Expanding to New Mouse Types & Backends, Architecture & Extensibility (+15 more)

### Community 13 - "current_foreground_app"
Cohesion: 0.53
Nodes (3): ActiveAppInfo, current_foreground_app(), find_running_process()

### Community 14 - "miyacca-app"
Cohesion: 1.00
Nodes (3): miyacca-app, miyacca-core, miyacca-platform

### Community 17 - "Contributing to Miyacca Mouse Calibration"
Cohesion: 0.33
Nodes (5): Contributing to Miyacca Mouse Calibration, Fast Orientation (Low-Token Workflow), Getting Started, License Notice, Pull Request Checklist

### Community 19 - "bug_report.md"
Cohesion: 0.50
Nodes (3): Environment, Expected vs Actual Behavior, Steps to Reproduce

## Knowledge Gaps
- **36 isolated node(s):** `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `MAX_TRAIL_POINTS`, `BINS`, `MIN_EFFECTIVE_GAIN` (+31 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 146 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SurfaceProfile` connect `SurfaceProfile` to `polar_diff.rs`, `MiyaccaApp`, `UiThemePreset`, `BackendManager`, `UserModeHookBackend`, `math.rs`, `RawAccelBackend`, `src/calibrate.rs`, `miyacca-core/src/lib.rs`, `render_calibrate`?**
  _High betweenness centrality (0.214) - this node is a cross-community bridge._
- **Why does `MiyaccaApp` connect `MiyaccaApp` to `SurfaceProfile`, `UiThemePreset`, `BackendManager`, `math.rs`, `render_calibrate`?**
  _High betweenness centrality (0.134) - this node is a cross-community bridge._
- **Why does `UiThemePreset` connect `UiThemePreset` to `SurfaceProfile`, `render_calibrate`?**
  _High betweenness centrality (0.092) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `render_calibrate()` (e.g. with `.update()` and `panel_frame()`) actually correct?**
  _`render_calibrate()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `MAX_TRAIL_POINTS` to the rest of the system?**
  _36 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SurfaceProfile` be split into smaller, more focused modules?**
  _Cohesion score 0.1452991452991453 - nodes in this community are weakly interconnected._
- **Should `MiyaccaApp` be split into smaller, more focused modules?**
  _Cohesion score 0.0700354609929078 - nodes in this community are weakly interconnected._