# Graph Report - Miyacca-Mouse-Calibration  (2026-12-17)

## Corpus Check
- 49 files · ~30,752 words
- Verdict: corpus is large enough that graph structure adds value.
- Unclassified: 4 file(s) not represented in the graph (top: (none) 2, .ico 1, .rc 1)

## Summary
- 588 nodes · 1262 edges · 26 communities (19 shown, 7 thin omitted)
- Extraction: 95% EXTRACTED · 5% INFERRED · 0% AMBIGUOUS · INFERRED: 57 edges (avg confidence: 0.85)
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `c70e47ae`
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
- profiles.rs
- AGENTS.md
- current_foreground_app
- miyacca-app
- Contributing to Miyacca Mouse Calibration
- bug_report.md
- feature_request.md
- PULL_REQUEST_TEMPLATE.md
- style.rs
- polar_diff.rs

## God Nodes (most connected - your core abstractions)
1. `Palette` - 37 edges
2. `CalibrationSession` - 37 edges
3. `SurfaceProfile` - 35 edges
4. `UiThemePreset` - 33 edges
5. `MiyaccaApp` - 31 edges
6. `AppConfig` - 24 edges
7. `MotionStyle` - 22 edges
8. `render_calibrate()` - 18 edges
9. `render_panel()` - 17 edges
10. `RawAccelBackend` - 17 edges

## Surprising Connections (you probably didn't know these)
- `hex_to_color()` --calls--> `parse_hex_rgba()`  [INFERRED]
  crates/miyacca-app/src/style.rs → crates/miyacca-core/src/theme.rs
- `render_theme_editor()` --calls--> `color_edit_hex()`  [INFERRED]
  crates/miyacca-app/src/views/theme_editor.rs → crates/miyacca-app/src/style.rs
- `render_style_pipeline()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/profiles.rs → crates/miyacca-app/src/style.rs
- `render_surface_and_rules()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/profiles.rs → crates/miyacca-app/src/style.rs
- `render_theme_editor()` --calls--> `panel_frame()`  [INFERRED]
  crates/miyacca-app/src/views/theme_editor.rs → crates/miyacca-app/src/style.rs

## Import Cycles
- 2-file cycle: `crates/miyacca-core/src/motion_style.rs -> crates/miyacca-core/src/profile.rs -> crates/miyacca-core/src/motion_style.rs`
- 2-file cycle: `crates/miyacca-core/src/calibrate.rs -> crates/miyacca-core/src/profile.rs -> crates/miyacca-core/src/calibrate.rs`

## Communities (26 total, 7 thin omitted)

### Community 0 - "MotionStyle"
Cohesion: 0.13
Nodes (9): draw_style_curve_full(), draw_style_curve_mini(), map_x(), map_y(), MotionStyle, StyleAccelMode, .ALL, StyleCategory (+1 more)

### Community 1 - "branding.rs"
Cohesion: 0.17
Nodes (6): BADGE_PNG, decode_rgba(), load_logo_texture(), LOGO_PNG, tray_icon(), window_icon()

### Community 2 - "MiyaccaApp"
Cohesion: 0.06
Nodes (14): build_tray(), config_path(), load_config(), MiyaccaApp, push_trail(), save_config(), Tab, TrayHandles (+6 more)

### Community 3 - "UiThemePreset"
Cohesion: 0.13
Nodes (16): color_edit_hex(), default_geometry(), default_layout(), default_typography(), format_hex_rgb(), LayoutDensity, LayoutDirection, PanelId (+8 more)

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

### Community 8 - "CalibrationSession"
Cohesion: 0.08
Nodes (25): angle_to_bin(), ArenaSize, CalibrationParams, CalibrationPath, .ALL, CalibrationPhase, CalibrationSession, circular_smooth() (+17 more)

### Community 9 - "Palette"
Cohesion: 0.06
Nodes (30): Palette, panel_frame(), root_frame(), bullet(), citation_item(), math_block(), render_about(), section_card() (+22 more)

### Community 10 - "SurfaceProfile"
Cohesion: 0.05
Nodes (14): compose_surface_and_motion_style_layers_cleanly(), rawaccel_projection_contains_verified_keys(), compose_effective_profile(), interp_curve(), AppConfig, AppRule, default_anti_cheat_watchlist(), DeviceKind (+6 more)

### Community 11 - "profiles.rs"
Cohesion: 0.26
Nodes (6): ProfilesAction, ProfilesSubTab, ProfilesViewState, render_profiles(), render_style_pipeline(), render_surface_and_rules()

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
Cohesion: 0.16
Nodes (7): apply_theme_to_ctx(), BgImageCache, discover_system_fonts(), FontManager, hex_to_color(), paint_background_image(), resolve_font_bytes()

### Community 25 - "polar_diff.rs"
Cohesion: 0.20
Nodes (10): draw_dashed_circle(), draw_live_comparison_pad(), draw_polar_and_pad(), draw_polar_mini(), draw_polar_radar(), draw_trail_in_box(), legend_dot(), paint_radial_fill() (+2 more)

## Knowledge Gaps
- **39 isolated node(s):** `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG`, `COMPASS_LABELS`, `SNAP_POINTS` (+34 more)
  These have ≤1 connection - possible missing edges or undocumented components. (Counts symbols only; 167 node(s) total have ≤1 connection when file, concept and rationale nodes are included.)
- **7 thin communities (<3 nodes) omitted from report** — run `graphify query` to explore isolated nodes.

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `SurfaceProfile` connect `SurfaceProfile` to `MiyaccaApp`, `BackendManager`, `UserModeHookBackend`, `math.rs`, `RawAccelBackend`, `CalibrationSession`, `Palette`, `polar_diff.rs`?**
  _High betweenness centrality (0.173) - this node is a cross-community bridge._
- **Why does `MiyaccaApp` connect `MiyaccaApp` to `BackendManager`, `math.rs`, `Palette`, `SurfaceProfile`, `profiles.rs`, `style.rs`?**
  _High betweenness centrality (0.129) - this node is a cross-community bridge._
- **Why does `UiThemePreset` connect `UiThemePreset` to `MiyaccaApp`, `Palette`, `SurfaceProfile`, `profiles.rs`, `style.rs`?**
  _High betweenness centrality (0.091) - this node is a cross-community bridge._
- **What connects `LOGO_PNG`, `BADGE_PNG`, `COMPASS_ANGLES_DEG` to the rest of the system?**
  _39 weakly-connected nodes found - possible documentation gaps or missing edges._
- **Should `MotionStyle` be split into smaller, more focused modules?**
  _Cohesion score 0.12698412698412698 - nodes in this community are weakly interconnected._
- **Should `MiyaccaApp` be split into smaller, more focused modules?**
  _Cohesion score 0.06363636363636363 - nodes in this community are weakly interconnected._
- **Should `UiThemePreset` be split into smaller, more focused modules?**
  _Cohesion score 0.12773109243697478 - nodes in this community are weakly interconnected._