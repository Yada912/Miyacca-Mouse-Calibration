# Graph Report - Miyacca-Mouse-Calibration  (2026-12-17)

## Corpus Check
- Corpus is ~15,881 words - fits in a single context window. You may not need a graph.

## Summary
- 369 nodes · 747 edges · 17 communities (15 shown, 2 thin omitted)
- Extraction: 97% EXTRACTED · 3% INFERRED · 0% AMBIGUOUS · INFERRED: 25 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Community Hubs (Navigation)
- Calibration Solvers & Surface Profiles
- App Entry & Theme Styling
- App Controller & Tray Integration
- JSON UI Theme & Layout Schema
- Platform Backend Orchestration
- User-Mode Fallback Hook & Raw Input
- Motion Filtering & Sub-Pixel Pipeline
- Tier 2 RawAccel Driver Bridge
- Polar Directional Math & Metrics
- Dashboard & Polar Radar Views
- Core Exports & Unit Tests
- Guided Calibration UI View
- Profiles & App Rules View
- Foreground App & Anti-Cheat Watcher
- Workspace Crate Manifests

## God Nodes (most connected - your core abstractions)
1. `SurfaceProfile` - 29 edges
2. `MiyaccaApp` - 24 edges
3. `UiThemePreset` - 24 edges
4. `Palette` - 17 edges
5. `AppConfig` - 17 edges
6. `RawAccelBackend` - 17 edges
7. `CalibrationSession` - 16 edges
8. `BackendManager` - 15 edges
9. `Vec2` - 14 edges
10. `UserModeHookBackend` - 12 edges

## Surprising Connections (you probably didn't know these)
- `color_edit_hex()` --calls--> `format_hex_rgb()`  [INFERRED]
  crates/miyacca-app/src/style.rs → crates/miyacca-core/src/theme.rs
- `render_calibrate()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/style.rs
- `render_panel()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/dashboard.rs → crates/miyacca-app/src/style.rs
- `render_profiles()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/profiles.rs → crates/miyacca-app/src/style.rs
- `render_calibrate()` --calls--> `draw_calibration_animation()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/widgets/calib_anim.rs

## Import Cycles
- None detected.

## Communities (17 total, 2 thin omitted)

### Community 0 - "Calibration Solvers & Surface Profiles"
Cohesion: 0.07
Nodes (19): angle_to_bin(), CalibrationMode, CalibrationSession, circular_smooth(), COMPASS_ANGLES_DEG, COMPASS_LABELS, estimate_principal_tilt(), MAX_TRAIL_POINTS (+11 more)

### Community 1 - "App Entry & Theme Styling"
Cohesion: 0.07
Nodes (18): main(), apply_theme_to_ctx(), color_edit_hex(), hex_to_color(), Palette, panel_frame(), root_frame(), render_theme_editor() (+10 more)

### Community 2 - "App Controller & Tray Integration"
Cohesion: 0.08
Nodes (9): build_tray(), config_path(), load_config(), make_crosshair_icon(), MiyaccaApp, push_trail(), save_config(), Tab (+1 more)

### Community 3 - "JSON UI Theme & Layout Schema"
Cohesion: 0.15
Nodes (14): default_geometry(), default_layout(), default_typography(), format_hex_rgb(), LayoutDensity, LayoutDirection, PanelId, .ALL (+6 more)

### Community 4 - "Platform Backend Orchestration"
Cohesion: 0.13
Nodes (6): BackendManager, BackendStatus, CalibrationBackend, RawMouseSample, run_raw_input_loop(), spawn_raw_input_listener()

### Community 5 - "User-Mode Fallback Hook & Raw Input"
Cohesion: 0.12
Nodes (4): HOOK_STATE, HookSharedState, is_kill_switch_pressed(), UserModeHookBackend

### Community 6 - "Motion Filtering & Sub-Pixel Pipeline"
Cohesion: 0.15
Nodes (6): FractionalAccumulator, LowPass, MotionProcessor, OneEuroFilter, smoothing_factor(), SpikeClamp

### Community 7 - "Tier 2 RawAccel Driver Bridge"
Cohesion: 0.18
Nodes (6): active_settings_path(), query_rawaccel_driver_version(), RAWACCEL_WRITE_COOLDOWN, RawAccelBackend, RawAccelVersion, write_via_writer_exe()

### Community 8 - "Polar Directional Math & Metrics"
Cohesion: 0.13
Nodes (9): avg_bins(), BINS, CardinalMetrics, MAX_EFFECTIVE_GAIN, MIN_EFFECTIVE_GAIN, PolarGainCurve, sample_periodic(), Vec2 (+1 more)

### Community 9 - "Dashboard & Polar Radar Views"
Cohesion: 0.16
Nodes (9): DashboardAction, DashboardContext, format_signed_pct(), merge(), render_dashboard(), render_panel(), enumerate_mice(), extract_vid_pid() (+1 more)

### Community 10 - "Core Exports & Unit Tests"
Cohesion: 0.12
Nodes (4): rawaccel_projection_contains_verified_keys(), CalibrationDiff, diff_summary(), project_to_rawaccel()

### Community 11 - "Guided Calibration UI View"
Cohesion: 0.19
Nodes (4): CalibrateAction, CalibrateState, render_calibrate(), return_compass_hint()

### Community 12 - "Profiles & App Rules View"
Cohesion: 0.31
Nodes (3): ProfilesAction, ProfilesViewState, render_profiles()

### Community 13 - "Foreground App & Anti-Cheat Watcher"
Cohesion: 0.53
Nodes (3): ActiveAppInfo, current_foreground_app(), find_running_process()

### Community 14 - "Workspace Crate Manifests"
Cohesion: 1.00
Nodes (3): miyacca-app, miyacca-core, miyacca-platform

## Knowledge Gaps
- **9 isolated node(s):** `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `MIN_CIRCLE_SAMPLES`, `MIN_COMPASS_TRAVEL_PER_DIR`, `MAX_TRAIL_POINTS` (+4 more)
  These have ≤1 connection - possible missing edges. (Counts symbols only; 106 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **2 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SurfaceProfile` connect `Calibration Solvers & Surface Profiles` to `App Entry & Theme Styling`, `Platform Backend Orchestration`, `User-Mode Fallback Hook & Raw Input`, `Motion Filtering & Sub-Pixel Pipeline`, `Tier 2 RawAccel Driver Bridge`, `Polar Directional Math & Metrics`, `Core Exports & Unit Tests`, `Guided Calibration UI View`?**
  _High betweenness centrality (0.268) - this node is a cross-community bridge._
- **Why does `MiyaccaApp` connect `App Controller & Tray Integration` to `Calibration Solvers & Surface Profiles`, `App Entry & Theme Styling`, `Platform Backend Orchestration`, `Motion Filtering & Sub-Pixel Pipeline`, `Guided Calibration UI View`, `Profiles & App Rules View`?**
  _High betweenness centrality (0.187) - this node is a cross-community bridge._
- **Why does `UiThemePreset` connect `JSON UI Theme & Layout Schema` to `Calibration Solvers & Surface Profiles`, `App Entry & Theme Styling`, `Guided Calibration UI View`?**
  _High betweenness centrality (0.121) - this node is a cross-community bridge._
- **What connects `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `MIN_CIRCLE_SAMPLES` to the rest of the system?**
  _9 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `Calibration Solvers & Surface Profiles` be split into smaller, more focused modules?**
  _Cohesion score 0.07329462989840348 - nodes in this community are weakly interconnected._
- **Should `App Entry & Theme Styling` be split into smaller, more focused modules?**
  _Cohesion score 0.07246376811594203 - nodes in this community are weakly interconnected._
- **Should `App Controller & Tray Integration` be split into smaller, more focused modules?**
  _Cohesion score 0.08232118758434548 - nodes in this community are weakly interconnected._