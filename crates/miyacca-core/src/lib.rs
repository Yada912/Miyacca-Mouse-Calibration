pub mod calibrate;
pub mod filter;
pub mod math;
pub mod profile;
pub mod rawaccel;
pub mod theme;

pub use calibrate::{CalibrationMode, CalibrationSession, COMPASS_ANGLES_DEG, COMPASS_LABELS};
pub use filter::{FractionalAccumulator, MotionProcessor, OneEuroFilter, SpikeClamp};
pub use math::{CardinalMetrics, PolarGainCurve, Vec2, BINS};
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
        curve.gains[0] = 2.0; // -pi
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
    fn quick_circle_calibration_recovers_anisotropy() {
        let mut session = CalibrationSession::new(CalibrationMode::QuickCircle);
        // Simulate raw sensor reporting 0.7x vertically and 1.2x horizontally.
        for i in 0..160 {
            let theta = (i as f64) * (std::f64::consts::TAU / 40.0);
            let dx = 10.0 * theta.cos() * 1.2;
            let dy = 10.0 * theta.sin() * 0.7;
            session.push_sample(dx, dy, 4.0);
        }
        assert!(session.can_finish());
        let profile = session.finalize("Test Surface", 1600.0, DeviceKind::StandardMouse);
        let metrics = profile.polar.cardinal_metrics();
        // Vertical gain should compensate by being higher than horizontal gain.
        assert!(
            metrics.yx_ratio > 1.35,
            "expected yx_ratio > 1.35, got {}",
            metrics.yx_ratio
        );
    }

    #[test]
    fn eight_way_compass_recovers_lr_asymmetry() {
        let mut session = CalibrationSession::new(CalibrationMode::EightWayCompass);
        for &deg in &COMPASS_ANGLES_DEG {
            let rad = deg.to_radians();
            // Leftward (-x) under-reports at 0.65x.
            let scale = if rad.cos() < -0.5 { 0.65 } else { 1.0 };
            for _ in 0..18 {
                session.push_sample(rad.cos() * 10.0 * scale, rad.sin() * 10.0, 4.0);
            }
        }
        assert!(session.can_finish());
        let profile = session.finalize("Compass Test", 1600.0, DeviceKind::StandardMouse);
        let metrics = profile.polar.cardinal_metrics();
        assert!(
            metrics.lr_ratio > 1.2,
            "expected lr_ratio > 1.2, got {}",
            metrics.lr_ratio
        );
    }

    #[test]
    fn rawaccel_projection_contains_verified_keys() {
        let profile = SurfaceProfile::example_wood_grain();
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
        assert_eq!(json["devices"][0]["id"], "HID\\VID_046D&PID_C08B");
    }

    #[test]
    fn theme_json_roundtrip_and_sanitization() {
        let mut theme = UiThemePreset::transparent();
        theme.typography.font_size_base = 999.0;
        theme.colors.window_alpha = -5.0;
        let json = theme.to_pretty_json().unwrap();
        let parsed = UiThemePreset::from_json(&json).unwrap();
        assert_eq!(parsed.mode, ThemeMode::Transparent);
        assert!((parsed.typography.font_size_base - 26.0).abs() < 1e-4);
        assert!((parsed.colors.window_alpha - 0.0).abs() < 1e-4);
        assert_eq!(parsed.layout.panel_order.len(), PanelId::ALL.len());
    }

    #[test]
    fn bundled_theme_and_profile_presets_are_valid_json() {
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
    }
}
