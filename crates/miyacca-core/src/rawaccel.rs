use crate::math::BINS;
use crate::profile::SurfaceProfile;
use serde_json::{json, Value};

#[derive(Debug, Clone, PartialEq)]
pub struct CalibrationDiff {
    pub overall_pct: f64,
    pub yx_pct: f64,
    pub lr_pct: f64,
    pub ud_pct: f64,
    pub rotation_deg: f64,
    pub directional_variance_pct: f64,
    pub smoothing_pct: f64,
    pub gain_up: f64,
    pub gain_right: f64,
    pub gain_down: f64,
    pub gain_left: f64,
    pub angle_snap_deg: f64,
    pub speed_comp_pct: f64,
    pub micro_deadzone: f64,
    pub zone_consistency_pct: f64,
    pub jitter_score: f64,
}

pub fn diff_summary(profile: &SurfaceProfile) -> CalibrationDiff {
    let metrics = profile.polar.cardinal_metrics();
    let effective_overall = profile.global_gain * metrics.avg_gain;
    let avg = |indices: &[usize]| -> f64 {
        let s: f64 = indices.iter().map(|&i| profile.polar.gains[i % BINS]).sum();
        (s / indices.len() as f64) * profile.global_gain
    };

    CalibrationDiff {
        overall_pct: (effective_overall - 1.0) * 100.0,
        yx_pct: (metrics.yx_ratio - 1.0) * 100.0,
        lr_pct: (metrics.lr_ratio - 1.0) * 100.0,
        ud_pct: (metrics.ud_ratio - 1.0) * 100.0,
        rotation_deg: profile.rotation_deg,
        directional_variance_pct: metrics.anisotropy_pct,
        smoothing_pct: profile.smoothing_strength * 100.0,
        gain_left: avg(&[15, 0, 1]),
        gain_up: avg(&[3, 4, 5]),
        gain_right: avg(&[7, 8, 9]),
        gain_down: avg(&[11, 12, 13]),
        angle_snap_deg: profile.angle_snap_deg,
        speed_comp_pct: profile.speed_compensation * 100.0,
        micro_deadzone: profile.micro_deadzone,
        zone_consistency_pct: profile.zone_consistency_pct,
        jitter_score: profile.jitter_score,
    }
}

/// Projects a Miyacca `SurfaceProfile` into the verified RawAccel `settings.json` format.
///
/// Field names match `RawAccelOfficial/rawaccel/wrapper/wrapper.cpp` (`DriverConfig`).
pub fn project_to_rawaccel(
    profile: &SurfaceProfile,
    driver_version: &str,
    device_id: Option<&str>,
) -> Value {
    let metrics = profile.polar.cardinal_metrics();
    let output_dpi = (1000.0 * profile.global_gain * metrics.avg_gain).clamp(200.0, 5000.0);
    let output_smooth_halflife_ms = (profile.smoothing_strength * 4.5).clamp(0.0, 8.0);
    let use_speed_comp = profile.speed_compensation.abs() > 0.01;
    let accel_mode = if use_speed_comp { "natural" } else { "noaccel" };
    let accel_limit = (1.0 + profile.speed_compensation).clamp(0.6, 2.0);

    let mut devices = Vec::new();
    if let Some(id) = device_id.filter(|s| !s.trim().is_empty()) {
        devices.push(json!({
            "name": profile.name,
            "profile": profile.name,
            "id": id,
            "config": {
                "DPI (normalizes input speed unit: counts/ms -> in/s)": 0,
                "Polling rate Hz (keep at 0 for automatic adjustment)": 0,
                "Use constant time interval based on polling rate": false,
                "Disable": false
            }
        }));
    }

    let profile_obj = json!({
        "name": profile.name,
        "Whole or horizontal accel parameters": {
            "mode": accel_mode,
            "Gain / Velocity": true,
            "Input offset": 0.0,
            "Output offset": 0.0,
            "Acceleration": 0.005,
            "Decay rate": 0.08,
            "Gamma": 1.0,
            "Motivity": 1.5,
            "Exponent": 2.0,
            "Scale": 1.0,
            "Power": 0.05,
            "Limit": round4(accel_limit),
            "Sync speed": 5.0,
            "Smooth": 0.5,
            "Cap / Jump": { "x": 15.0, "y": 1.5 },
            "Cap mode": "output"
        },
        "Vertical accel parameters": {
            "mode": "noaccel"
        },
        "Input speed calculation parameters": {
            "Whole/combined accel (set false for 'by component' mode)": true,
            "Lp norm": 2.0,
            "Time in ms after which an input is weighted at half its original value.": 0.0,
            "Time in ms after which scale is weighted at half its original value.": 0.0,
            "Time in ms after which an output is weighted at half its original value.": output_smooth_halflife_ms
        },
        "Stretches domain for horizontal vs vertical inputs": { "x": 1.0, "y": 1.0 },
        "Stretches accel range for horizontal vs vertical inputs": { "x": 1.0, "y": 1.0 },
        "Output DPI": round4(output_dpi),
        "Y/X output DPI ratio (vertical sens multiplier)": round4(metrics.yx_ratio),
        "L/R output DPI ratio (left sens multiplier)": round4(metrics.lr_ratio),
        "U/D output DPI ratio (up sens multiplier)": round4(metrics.ud_ratio),
        "Degrees of rotation": round4(profile.rotation_deg),
        "Degrees of angle snapping": round4(profile.angle_snap_deg.clamp(0.0, 15.0)),
        "Input Speed Cap": 0.0
    });

    json!({
        "version": driver_version,
        "profiles": [profile_obj],
        "devices": devices
    })
}

fn round4(v: f64) -> f64 {
    (v * 10000.0).round() / 10000.0
}
