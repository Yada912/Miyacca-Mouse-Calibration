pub mod calibrate;
pub mod filter;
pub mod kinematics;
pub mod math;
pub mod micro_drift;
pub mod motion_style;
pub mod profile;
pub mod rawaccel;
pub mod theme;

pub use calibrate::{
    ArenaSize, CalibrationParams, CalibrationPath, CalibrationPhase, CalibrationSession,
    CustomCalibrationPath, TargetPoint, TrackingStepOutcome, COMPASS_ANGLES_DEG, COMPASS_LABELS,
};
pub use filter::{FractionalAccumulator, MotionProcessor, OneEuroFilter, SpikeClamp};
pub use kinematics::{KinematicEstimator, KinematicSample};
pub use math::{CardinalMetrics, PolarGainCurve, Vec2, BINS};
pub use micro_drift::{MicroDriftOffset, PassiveMicroDriftTracker};
pub use motion_style::{compose_effective_profile, MotionStyle, StyleAccelMode, StyleCategory};
pub use profile::{
    AppConfig, AppRule, BackendPreference, DeviceKind, MouseDeviceSpec, SurfaceProfile,
};
pub use rawaccel::{diff_summary, project_to_rawaccel, CalibrationDiff};
pub use theme::{
    format_hex_rgb, parse_hex_rgba, LayoutDensity, LayoutDirection, PanelId, ThemeColors,
    ThemeGeometry, ThemeLayout, ThemeMode, ThemeTypography, UiThemePreset,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;

    #[test]
    fn polar_wraparound_interpolation_is_continuous() {
        let mut curve = PolarGainCurve::default();
        curve.gains[0] = 2.0;
        curve.gains[BINS - 1] = 1.0;

        let just_above_neg_pi = curve.sample_gain(-PI + 0.01);
        let just_below_pos_pi = curve.sample_gain(PI - 0.01);
        assert!((just_above_neg_pi - 2.0).abs() < 0.08);
        assert!(just_below_pos_pi > 1.85);
    }

    #[test]
    fn fractional_accumulator_preserves_exact_sum() {
        let mut acc = FractionalAccumulator::default();
        let mut total_x = 0;
        let mut total_y = 0;
        for _ in 0..1000 {
            let (ox, oy) = acc.accumulate(Vec2::new(1.25, 0.4));
            total_x += ox;
            total_y += oy;
        }
        assert_eq!(total_x, 1250);
        assert_eq!(total_y, 400);
    }

    #[test]
    fn all_follow_dot_paths_stay_in_arena_bounds() {
        for path in CalibrationPath::ALL {
            let params = CalibrationParams {
                path,
                custom_path: Some(CustomCalibrationPath::example_zigzag()),
                ..Default::default()
            };
            let session = CalibrationSession::new(params);
            for i in 0..=100 {
                let tp = session.target_at(i as f32 / 100.0);
                assert!(tp.pos.0.abs() <= 0.85 && tp.pos.1.abs() <= 0.85);
            }
        }
    }

    #[test]
    fn follow_dot_tracking_recovers_vertical_lag() {
        let params = CalibrationParams {
            path: CalibrationPath::OrbitalLoop,
            laps: 1,
            countdown_secs: 0.0,
            curve_smooth_passes: 1,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        session.start_with_countdown();
        for _ in 0..360 {
            let t = session.current_target();
            let cursor = (t.pos.0 - t.vel.0 * 0.004, t.pos.1 - t.vel.1 * 0.018);
            session.step_tracking(
                0.025,
                Some(cursor),
                t.vel.0 as f64 * 2.0,
                t.vel.1 as f64 * 1.2,
            );
        }
        assert!(session.can_finish());
        let profile = session.finalize("Vertical Lag", "", 1600.0, DeviceKind::StandardMouse);
        let metrics = profile.polar.cardinal_metrics();
        assert!(
            metrics.yx_ratio > 1.15,
            "expected yx_ratio > 1.15, got {}",
            metrics.yx_ratio
        );
    }

    #[test]
    fn calibration_starts_with_countdown_and_ignores_idle_during_countdown() {
        let params = CalibrationParams {
            path: CalibrationPath::OrbitalLoop,
            countdown_secs: 3.0,
            idle_pause_secs: 1.0,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        session.start_with_countdown();
        assert_eq!(session.phase, CalibrationPhase::Countdown);

        // Even with 0 movement for 2.5s (< 3.0s countdown), it stays in Countdown cleanly.
        for _ in 0..100 {
            let out = session.step_tracking(0.025, Some((0.0, 0.0)), 0.0, 0.0);
            assert_eq!(out, TrackingStepOutcome::Countdown);
        }
        assert_eq!(session.discarded_false_positives, 0);

        // Finishing the final 0.55s transitions into Recording.
        let mut switched = false;
        for _ in 0..25 {
            let out = session.step_tracking(0.025, Some((0.0, -0.64)), 2.0, 0.0);
            if out == TrackingStepOutcome::Running {
                switched = true;
                break;
            }
        }
        assert!(switched, "expected Countdown to transition to Recording");
        assert_eq!(session.phase, CalibrationPhase::Recording);
    }

    #[test]
    fn discrete_snap_waits_for_cursor_reach_and_dwell_before_advancing() {
        let params = CalibrationParams {
            path: CalibrationPath::PointToPointSnap,
            laps: 1,
            countdown_secs: 0.0,
            dwell_confirm_secs: 0.12,
            idle_pause_secs: 5.0,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        session.start_with_countdown();

        let first = session.current_target().pos;
        // Move elsewhere without reaching `first` -> target must NOT jump!
        for i in 0..80 {
            let cx = 0.55 + (i % 2) as f32 * 0.005;
            session.step_tracking(0.025, Some((cx, 0.55)), 2.0, 0.0);
            assert_eq!(session.current_target().pos, first);
        }

        // Now move inside `first` and dwell > 0.12s -> advances to next snap target.
        let mut advanced = false;
        for _ in 0..15 {
            session.step_tracking(0.025, Some(first), 1.5, 0.0);
            if session.current_target().pos != first {
                advanced = true;
                break;
            }
        }
        assert!(
            advanced,
            "target should advance once cursor reaches and dwells on it"
        );
    }

    #[test]
    fn continuous_rubber_band_waits_when_cursor_lags_far_behind() {
        let params = CalibrationParams {
            path: CalibrationPath::OrbitalLoop,
            laps: 1,
            countdown_secs: 0.0,
            lock_radius_norm: 0.18,
            outlier_reject_sigma: 4.5,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        session.start_with_countdown();

        let start_pos = session.current_target().pos;
        // Cursor sits at origin far outside tether (distance 0.64 >> 0.18 * 1.45), nudging slightly
        // so idle guard doesn't trip: target dot must pause and wait for cursor.
        for i in 0..40 {
            let jitter = (i % 2) as f32 * 0.004;
            session.step_tracking(0.025, Some((jitter, jitter)), 0.8, 0.0);
        }
        assert!(session.waiting_for_cursor);
        let after_wait = session.current_target().pos;
        let moved =
            ((after_wait.0 - start_pos.0).powi(2) + (after_wait.1 - start_pos.1).powi(2)).sqrt();
        assert!(
            moved < 1e-4,
            "continuous dot should wait for cursor instead of moving away (moved {moved})"
        );

        // Catch up onto the dot: now it resumes smoothly.
        for _ in 0..12 {
            let cur = session.current_target().pos;
            session.step_tracking(0.025, Some(cur), 2.0, 0.0);
        }
        assert!(!session.waiting_for_cursor);
        let after_catchup = session.current_target().pos;
        let resumed = ((after_catchup.0 - start_pos.0).powi(2)
            + (after_catchup.1 - start_pos.1).powi(2))
        .sqrt();
        assert!(
            resumed > 0.01,
            "dot should resume moving once cursor catches up"
        );
    }

    #[test]
    fn false_positive_guard_pauses_when_mouse_is_stationary() {
        let params = CalibrationParams {
            path: CalibrationPath::FullSuite,
            countdown_secs: 0.0,
            idle_pause_secs: 1.0,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        session.start_with_countdown();
        let mut paused = false;
        for _ in 0..80 {
            let outcome = session.step_tracking(0.025, Some((0.0, 0.0)), 0.0, 0.0);
            if outcome == TrackingStepOutcome::PausedFalsePositive {
                paused = true;
                break;
            }
        }
        assert!(paused, "idle mouse must trigger false-positive auto-pause");
        assert!(session.false_positive_warning.is_some());
        assert!(session.discarded_false_positives > 0);
    }

    #[test]
    fn app_config_default_starts_as_clean_slate() {
        let cfg = AppConfig::default();
        assert!(cfg.profiles.is_empty());
        assert!(cfg.styles.is_empty());
        assert!(cfg.custom_paths.is_empty());
        assert!(cfg.app_rules.is_empty());
        assert!(!cfg.enabled);
        assert!(!cfg.style_enabled);
        assert!(!cfg.any_compensation_active());
        assert!(cfg.active_profile().is_none());
        assert!(cfg.active_style().is_none());
    }

    #[test]
    fn compose_surface_and_motion_style_layers_cleanly() {
        let surf = SurfaceProfile::example_wood_grain();
        let style = MotionStyle::tremor_steady_hand();
        let combined = compose_effective_profile(Some(&surf), Some(&style));
        assert!(combined.smoothing_strength > surf.smoothing_strength);
        assert!(combined.micro_deadzone > surf.micro_deadzone);
        assert!(combined.name.contains("Tremor"));

        let style_only = compose_effective_profile(None, Some(&style));
        assert!((style_only.global_gain - style.sensitivity_scale).abs() < 1e-6);
    }

    #[test]
    fn rawaccel_projection_contains_verified_keys() {
        let mut profile = SurfaceProfile::example_wood_grain();
        profile.angle_snap_deg = 2.0;
        let json = project_to_rawaccel(&profile, "1.6.1", Some("HID\\VID_046D&PID_C08B"));
        assert_eq!(json["version"], "1.6.1");
        let p = &json["profiles"][0];
        assert!(p.get("Output DPI").is_some());
        assert!(p
            .get("Y/X output DPI ratio (vertical sens multiplier)")
            .is_some());
        assert!(p
            .get("L/R output DPI ratio (left sens multiplier)")
            .is_some());
        assert!(p.get("U/D output DPI ratio (up sens multiplier)").is_some());
        assert!(p.get("Degrees of rotation").is_some());
        assert_eq!(p["Degrees of angle snapping"], 2.0);
        assert_eq!(json["devices"][0]["id"], "HID\\VID_046D&PID_C08B");
    }

    #[test]
    fn theme_json_roundtrip_and_sanitization() {
        let mut theme = UiThemePreset::transparent();
        theme.typography.font_size_base = 999.0;
        theme.colors.window_alpha = -5.0;
        theme.colors.background_image_opacity = 5.0;
        let json = theme.to_pretty_json().unwrap();
        let parsed = UiThemePreset::from_json(&json).unwrap();
        assert_eq!(parsed.mode, ThemeMode::Transparent);
        assert!((parsed.typography.font_size_base - 26.0).abs() < 1e-4);
        assert!((parsed.colors.window_alpha - 0.0).abs() < 1e-4);
        assert!((parsed.colors.background_image_opacity - 1.0).abs() < 1e-4);
        assert_eq!(parsed.layout.panel_order.len(), PanelId::ALL.len());
    }

    #[test]
    fn bundled_theme_presets_are_valid_json() {
        let theme_jsons = [
            include_str!("../../../presets/themes/dark.json"),
            include_str!("../../../presets/themes/light.json"),
            include_str!("../../../presets/themes/transparent.json"),
        ];
        for raw in theme_jsons {
            let parsed = UiThemePreset::from_json(raw).expect("theme preset must deserialize");
            assert!(!parsed.name.is_empty());
        }
    }

    #[test]
    fn savitzky_golay_recovers_exact_polynomial_velocity_accel_and_jerk() {
        let mut est = KinematicEstimator::new();
        let dt = 0.02_f64;
        // x(t) = 2 t^3 + 3 t^2 + 4 t + 1 -> x'(0.06)=4.3816, x''(0.06)=6.72, x'''(0.06)=12.0
        let mut last = KinematicSample::default();
        for i in 0..7 {
            let t = i as f64 * dt;
            let x = 2.0 * t.powi(3) + 3.0 * t.powi(2) + 4.0 * t + 1.0;
            last = est.push(x, 0.0, dt);
        }
        assert!((last.vel.0 - 4.3816).abs() < 1e-6, "vel {:?}", last.vel);
        assert!((last.accel.0 - 6.72).abs() < 1e-4, "accel {:?}", last.accel);
        assert!(
            (last.jerk_mag - 12.0).abs() < 1e-3,
            "jerk {}",
            last.jerk_mag
        );
    }

    #[test]
    fn passive_micro_drift_stays_bounded_and_never_mutates_saved_profile() {
        let saved = SurfaceProfile::example_wood_grain();
        let snapshot = saved.clone();
        let mut tracker = PassiveMicroDriftTracker::new();

        // Feed baseline strokes: horizontal = 100 counts, vertical = 100 counts.
        for _ in 0..6 {
            tracker.observe(50.0, 0.0, 10.0);
            tracker.observe(50.0, 0.0, 10.0);
            tracker.observe(0.0, 50.0, 120.0);
            tracker.observe(0.0, 50.0, 10.0);
            tracker.observe(0.0, 0.0, 120.0);
        }

        // Now simulate moving to a desk where vertical drags softly -> larger vertical strokes (130 vs 100).
        for _ in 0..14 {
            tracker.observe(50.0, 0.0, 120.0);
            tracker.observe(50.0, 0.0, 10.0);
            tracker.observe(0.0, 65.0, 120.0);
            tracker.observe(0.0, 65.0, 10.0);
            tracker.observe(0.0, 0.0, 120.0);
        }

        let off = tracker.offset();
        assert!((0.90..=1.12).contains(&off.yx_mult));
        assert!((0.92..=1.08).contains(&off.lr_mult));
        assert!((-4.0..=4.0).contains(&off.rotation_nudge_deg));

        let runtime = off.apply_ephemeral(&saved);
        // Saved profile remains byte-for-byte untouched!
        assert_eq!(saved, snapshot);
        assert_ne!(runtime.name, saved.name);

        tracker.reset();
        assert!(tracker.offset().is_neutral());
    }
}
