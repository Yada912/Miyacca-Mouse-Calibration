# Graph Report - Miyacca-Mouse-Calibration  (2026-12-17)

## Corpus Check
- 48 files · ~20,878 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .ico 1, .rc 1)

## Summary
- 475 nodes · 920 edges · 24 communities (17 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 43 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `204e623e`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- SurfaceProfile
- branding.rs
- MiyaccaApp
- UiThemePreset
- BackendManager
- UserModeHookBackend
- math.rs
- RawAccelBackend
- src/calibrate.rs
- dashboard.rs
- miyacca-core/src/lib.rs
- Palette
- AGENTS.md
- current_foreground_app
- miyacca-app
- Contributing to Miyacca Mouse Calibration
- bug_report.md
- feature_request.md
- PULL_REQUEST_TEMPLATE.md

## God Nodes (most connected - your core abstractions)
1. `SurfaceProfile` - 32 edges
2. `MiyaccaApp` - 27 edges
3. `UiThemePreset` - 26 edges
4. `Palette` - 24 edges
5. `render_calibrate()` - 17 edges
6. `CalibrationSession` - 17 edges
7. `AppConfig` - 17 edges
8. `RawAccelBackend` - 17 edges
9. `CalibrateState` - 15 edges
10. `BackendManager` - 15 edges

## Surprising Connections (you probably didn't know these)
- `render_theme_editor()` --calls--> `color_edit_hex()`  [INFERRED]
  crates/miyacca-app/src/views/theme_editor.rs → crates/miyacca-app/src/style.rs
- `render_panel()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/dashboard.rs → crates/miyacca-app/src/style.rs
- `render_calibrate()` --calls--> `icon_pill_button()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/icons.rs
- `render_calibrate()` --calls--> `keycap_badge()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/icons.rs
- `render_fullscreen_arena()` --calls--> `icon_pill_button()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/icons.rs

## Import Cycles
- None detected.

## Communities (24 total, 7 thin omitted)

### Community 0 - "SurfaceProfile"
Cohesion: 0.15
Nodes (6): AppConfig, AppRule, default_anti_cheat_watchlist(), DeviceKind, MouseDeviceSpec, SurfaceProfile

### Community 1 - "branding.rs"
Cohesion: 0.17
Nodes (6): BADGE_PNG, decode_rgba(), load_logo_texture(), LOGO_PNG, tray_icon(), window_icon()

### Community 2 - "MiyaccaApp"
Cohesion: 0.07
Nodes (12): build_tray(), config_path(), load_config(), MiyaccaApp, push_trail(), save_config(), Tab, TrayHandles (+4 more)

### Community 3 - "UiThemePreset"
Cohesion: 0.11
Nodes (17): color_edit_hex(), hex_to_color(), default_geometry(), default_layout(), default_typography(), format_hex_rgb(), LayoutDensity, LayoutDirection (+9 more)

### Community 4 - "BackendManager"
Cohesion: 0.18
Nodes (4): BackendPreference, BackendManager, BackendStatus, CalibrationBackend

### Community 5 - "UserModeHookBackend"
Cohesion: 0.10
Nodes (5): main(), HOOK_STATE, HookSharedState, is_kill_switch_pressed(), UserModeHookBackend

### Community 6 - "math.rs"
Cohesion: 0.08
Nodes (16): apply_angle_snap(), FractionalAccumulator, LowPass, MotionProcessor, OneEuroFilter, smoothing_factor(), SpikeClamp, avg_bins() (+8 more)

### Community 7 - "RawAccelBackend"
Cohesion: 0.17
Nodes (6): active_settings_path(), query_rawaccel_driver_version(), RAWACCEL_WRITE_COOLDOWN, RawAccelBackend, RawAccelVersion, write_via_writer_exe()

### Community 8 - "src/calibrate.rs"
Cohesion: 0.09
Nodes (15): angle_to_bin(), ArenaSize, CalibrationParams, CalibrationPath, .ALL, CalibrationSession, circular_smooth(), COMPASS_ANGLES_DEG (+7 more)

### Community 9 - "dashboard.rs"
Cohesion: 0.15
Nodes (11): DashboardAction, DashboardContext, format_signed_pct(), merge(), render_dashboard(), render_panel(), icon_pill_button(), IconKind (+3 more)

### Community 10 - "miyacca-core/src/lib.rs"
Cohesion: 0.08
Nodes (6): rawaccel_projection_contains_verified_keys(), CalibrationDiff, project_to_rawaccel(), enumerate_mice(), extract_vid_pid(), infer_device_kind()

### Community 11 - "Palette"
Cohesion: 0.06
Nodes (24): Palette, panel_frame(), root_frame(), CalibrateAction, CalibrateState, finalize_named(), render_calibrate(), render_fullscreen_arena() (+16 more)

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
- **38 isolated node(s):** `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `MAX_TRAIL_POINTS` (+33 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 159 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SurfaceProfile` connect `SurfaceProfile` to `MiyaccaApp`, `BackendManager`, `UserModeHookBackend`, `math.rs`, `RawAccelBackend`, `miyacca-core/src/lib.rs`, `Palette`?**
  _High betweenness centrality (0.199) - this node is a cross-community bridge._
- **Why does `MiyaccaApp` connect `MiyaccaApp` to `SurfaceProfile`, `Palette`, `BackendManager`, `math.rs`?**
  _High betweenness centrality (0.138) - this node is a cross-community bridge._
- **Why does `UiThemePreset` connect `UiThemePreset` to `SurfaceProfile`, `MiyaccaApp`, `Palette`?**
  _High betweenness centrality (0.088) - this node is a cross-community bridge._
- **Are the 6 inferred relationships involving `render_calibrate()` (e.g. with `.update()` and `panel_frame()`) actually correct?**
  _`render_calibrate()` has 6 INFERRED edges - model-reasoned connections that need verification._
- **What connects `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG` to the rest of the system?**
  _38 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `SurfaceProfile` be split into smaller, more focused modules?**
  _Cohesion score 0.14814814814814814 - nodes in this community are weakly interconnected._
- **Should `MiyaccaApp` be split into smaller, more focused modules?**
  _Cohesion score 0.0700354609929078 - nodes in this community are weakly interconnected._