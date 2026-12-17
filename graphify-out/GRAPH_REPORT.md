# Graph Report - Miyacca-Mouse-Calibration  (2026-12-17)

## Corpus Check
- 57 files · ~28,034 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .ico 1, .rc 1)

## Summary
- 559 nodes · 1154 edges · 25 communities (18 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 53 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `b79ff823`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- MotionStyle
- branding.rs
- MiyaccaApp
- UiThemePreset
- BackendManager
- UserModeHookBackend
- math.rs
- RawAccelBackend
- CalibrationSession
- Palette
- SurfaceProfile
- AppConfig
- AGENTS.md
- current_foreground_app
- miyacca-app
- Contributing to Miyacca Mouse Calibration
- bug_report.md
- feature_request.md
- PULL_REQUEST_TEMPLATE.md
- style.rs

## God Nodes (most connected - your core abstractions)
1. `SurfaceProfile` - 35 edges
2. `Palette` - 32 edges
3. `MiyaccaApp` - 31 edges
4. `UiThemePreset` - 30 edges
5. `CalibrationSession` - 26 edges
6. `AppConfig` - 24 edges
7. `MotionStyle` - 23 edges
8. `render_calibrate()` - 18 edges
9. `render_panel()` - 17 edges
10. `RawAccelBackend` - 17 edges

## Surprising Connections (you probably didn't know these)
- `hex_to_color()` --calls--> `parse_hex_rgba()`  [INFERRED]
  crates/miyacca-app/src/style.rs → crates/miyacca-core/src/theme.rs
- `color_edit_hex()` --calls--> `format_hex_rgb()`  [INFERRED]
  crates/miyacca-app/src/style.rs → crates/miyacca-core/src/theme.rs
- `color_edit_hex()` --calls--> `parse_hex_rgba()`  [INFERRED]
  crates/miyacca-app/src/style.rs → crates/miyacca-core/src/theme.rs
- `render_calibrate()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/style.rs
- `render_fullscreen_arena()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/calibrate.rs → crates/miyacca-app/src/style.rs

## Import Cycles
- 2-file cycle: `crates/miyacca-core/src/calibrate.rs -> crates/miyacca-core/src/profile.rs -> crates/miyacca-core/src/calibrate.rs`
- 2-file cycle: `crates/miyacca-core/src/motion_style.rs -> crates/miyacca-core/src/profile.rs -> crates/miyacca-core/src/motion_style.rs`

## Communities (25 total, 7 thin omitted)

### Community 0 - "MotionStyle"
Cohesion: 0.10
Nodes (12): draw_style_curve_full(), draw_style_curve_mini(), map_x(), map_y(), compose_surface_and_motion_style_layers_cleanly(), compose_effective_profile(), interp_curve(), MotionStyle (+4 more)

### Community 1 - "branding.rs"
Cohesion: 0.17
Nodes (6): BADGE_PNG, decode_rgba(), load_logo_texture(), LOGO_PNG, tray_icon(), window_icon()

### Community 2 - "MiyaccaApp"
Cohesion: 0.07
Nodes (11): build_tray(), config_path(), load_config(), MiyaccaApp, push_trail(), save_config(), Tab, TrayHandles (+3 more)

### Community 3 - "UiThemePreset"
Cohesion: 0.14
Nodes (15): default_geometry(), default_layout(), default_typography(), format_hex_rgb(), LayoutDensity, LayoutDirection, PanelId, .ALL (+7 more)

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

### Community 8 - "CalibrationSession"
Cohesion: 0.06
Nodes (26): CalibrateAction, CalibrateState, finalize_named(), render_calibrate(), render_fullscreen_arena(), ArenaOutput, draw_follow_dot_arena(), angle_to_bin() (+18 more)

### Community 9 - "Palette"
Cohesion: 0.07
Nodes (26): main(), Palette, DashboardAction, DashboardContext, draw_calibration_style_link(), format_signed_pct(), hover_row(), merge() (+18 more)

### Community 10 - "SurfaceProfile"
Cohesion: 0.06
Nodes (13): rawaccel_projection_contains_verified_keys(), default_anti_cheat_watchlist(), default_custom_paths(), default_style_id(), default_styles(), DeviceKind, MouseDeviceSpec, SurfaceProfile (+5 more)

### Community 11 - "AppConfig"
Cohesion: 0.15
Nodes (10): panel_frame(), root_frame(), ProfilesAction, ProfilesSubTab, ProfilesViewState, render_profiles(), render_style_pipeline(), render_surface_and_rules() (+2 more)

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

### Community 24 - "style.rs"
Cohesion: 0.11
Nodes (11): apply_theme_to_ctx(), BgImageCache, color_edit_hex(), discover_system_fonts(), FontManager, hex_to_color(), paint_background_image(), resolve_font_bytes() (+3 more)

## Knowledge Gaps
- **39 isolated node(s):** `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `SNAP_POINTS` (+34 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 160 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SurfaceProfile` connect `SurfaceProfile` to `MotionStyle`, `MiyaccaApp`, `BackendManager`, `UserModeHookBackend`, `math.rs`, `RawAccelBackend`, `CalibrationSession`, `Palette`, `AppConfig`?**
  _High betweenness centrality (0.180) - this node is a cross-community bridge._
- **Why does `MiyaccaApp` connect `MiyaccaApp` to `BackendManager`, `math.rs`, `CalibrationSession`, `SurfaceProfile`, `AppConfig`, `style.rs`?**
  _High betweenness centrality (0.131) - this node is a cross-community bridge._
- **Why does `UiThemePreset` connect `UiThemePreset` to `CalibrationSession`, `Palette`, `SurfaceProfile`, `AppConfig`, `style.rs`?**
  _High betweenness centrality (0.089) - this node is a cross-community bridge._
- **What connects `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG` to the rest of the system?**
  _39 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MotionStyle` be split into smaller, more focused modules?**
  _Cohesion score 0.09915966386554621 - nodes in this community are weakly interconnected._
- **Should `MiyaccaApp` be split into smaller, more focused modules?**
  _Cohesion score 0.07180851063829788 - nodes in this community are weakly interconnected._
- **Should `UiThemePreset` be split into smaller, more focused modules?**
  _Cohesion score 0.13825757575757575 - nodes in this community are weakly interconnected._