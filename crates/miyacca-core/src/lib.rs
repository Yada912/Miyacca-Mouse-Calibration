pub mod calibrate;
pub mod filter;
pub mod math;
pub mod motion_style;
pub mod profile;
pub mod rawaccel;
pub mod theme;

pub use calibrate::{
    ArenaSize, CalibrationParams, CalibrationPath, CalibrationSession, CustomCalibrationPath,
    TargetPoint, TrackingStepOutcome, COMPASS_ANGLES_DEG, COMPASS_LABELS,
};
pub use filter::{FractionalAccumulator, MotionProcessor, OneEuroFilter, SpikeClamp};
pub use math::{CardinalMetrics, PolarGainCurve, Vec2, BINS};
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
            min_duration_secs: 6.0,
            curve_smooth_passes: 1,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        for _ in 0..220 {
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
    fn false_positive_guard_pauses_when_mouse_is_stationary() {
        let params = CalibrationParams {
            path: CalibrationPath::FullSuite,
            idle_pause_secs: 1.0,
            ..Default::default()
        };
        let mut session = CalibrationSession::new(params);
        let mut paused = false;
        for _ in 0..60 {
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
    fn bundled_theme_profile_and_style_presets_are_valid_json() {
        let theme_jsons = [
            include_str!("../../../presets/themes/dark.json"),
            include_str!("../../../presets/themes/light.json"),
            include_str!("../../../presets/themes/transparent.json"),
        ];
        for raw in theme_jsons {
            let parsed = UiThemePreset::from_json(raw).expect("theme preset must deserialize");
            assert!(!parsed.name.is_empty());
        }

        let profile_jsons = [
            include_str!("../../../presets/profiles/normal_pad.json"),
            include_str!("../../../presets/profiles/wood_grain.json"),
            include_str!("../../../presets/profiles/rough_fabric.json"),
        ];
        for raw in profile_jsons {
            let parsed = SurfaceProfile::from_json(raw).expect("profile preset must deserialize");
            assert!(!parsed.id.is_empty());
        }

        let style_jsons = [
            include_str!("../../../presets/styles/neutral.json"),
            include_str!("../../../presets/styles/cad_precision.json"),
            include_str!("../../../presets/styles/tremor_steady_hand.json"),
            include_str!("../../../presets/styles/ergonomic_wrist_saver.json"),
            include_str!("../../../presets/styles/fps_velocity_flow.json"),
            include_str!("../../../presets/styles/illustration_ink.json"),
        ];
        for raw in style_jsons {
            let parsed = MotionStyle::from_json(raw).expect("style preset must deserialize");
            assert!(!parsed.id.is_empty());
        }
    }
}
