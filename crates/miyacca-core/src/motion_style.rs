use crate::math::{MAX_EFFECTIVE_GAIN, MIN_EFFECTIVE_GAIN};
use crate::profile::SurfaceProfile;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleCategory {
    #[default]
    Neutral,
    Precision,
    Accessibility,
    Ergonomic,
    Velocity,
    Creative,
    Custom,
}

impl StyleCategory {
    pub const ALL: [Self; 7] = [
        Self::Neutral,
        Self::Precision,
        Self::Accessibility,
        Self::Ergonomic,
        Self::Velocity,
        Self::Creative,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Neutral => "Neutral",
            Self::Precision => "Precision / CAD",
            Self::Accessibility => "Accessibility",
            Self::Ergonomic => "Ergonomic",
            Self::Velocity => "FPS / Velocity",
            Self::Creative => "Illustration",
            Self::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum StyleAccelMode {
    #[default]
    None,
    Linear,
    Natural,
    Synchronous,
    Power,
    CustomCurve,
}

impl StyleAccelMode {
    pub const ALL: [Self; 6] = [
        Self::None,
        Self::Linear,
        Self::Natural,
        Self::Synchronous,
        Self::Power,
        Self::CustomCurve,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "Flat (1:1)",
            Self::Linear => "Linear Ramp",
            Self::Natural => "Natural Capped",
            Self::Synchronous => "Synchronous",
            Self::Power => "Power Curve",
            Self::CustomCurve => "Custom LUT",
        }
    }
}

/// Layer 2 behavioral/ergonomic modifier layered on top of a calibrated `SurfaceProfile`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MotionStyle {
    pub id: String,
    pub name: String,
    pub category: StyleCategory,
    pub description: String,
    #[serde(default)]
    pub citation_note: String,
    pub sensitivity_scale: f64,
    pub yx_bias: f64,
    pub smoothing_add: f64,
    pub deadzone_add: f64,
    pub angle_snap_add_deg: f64,
    pub accel_mode: StyleAccelMode,
    pub accel_strength: f64,
    pub accel_cap: f64,
    pub velocity_midpoint: f64,
    #[serde(default)]
    pub custom_curve_points: Vec<[f64; 2]>,
}

impl MotionStyle {
    pub fn neutral() -> Self {
        Self {
            id: "neutral".to_string(),
            name: "Neutral (Direct 1:1)".to_string(),
            category: StyleCategory::Neutral,
            description: "Pure calibrated surface with zero additional style modification."
                .to_string(),
            citation_note: "Baseline 1:1 control-display transfer (MacKenzie 1992).".to_string(),
            sensitivity_scale: 1.0,
            yx_bias: 1.0,
            smoothing_add: 0.0,
            deadzone_add: 0.0,
            angle_snap_add_deg: 0.0,
            accel_mode: StyleAccelMode::None,
            accel_strength: 0.0,
            accel_cap: 1.0,
            velocity_midpoint: 6.0,
            custom_curve_points: vec![[0.0, 1.0], [5.0, 1.0], [15.0, 1.0]],
        }
    }

    pub fn cad_precision() -> Self {
        Self {
            id: "cad-precision".to_string(),
            name: "CAD & Pixel Precision".to_string(),
            category: StyleCategory::Precision,
            description:
                "Steadies slow micro-adjustments with subtle 1.5 deg axis snap and reduced low-speed jitter."
                    .to_string(),
            citation_note: "Adaptive low-speed filtering (Casiez et al., CHI 2012) + ISO 9241-411."
                .to_string(),
            sensitivity_scale: 0.85,
            yx_bias: 1.0,
            smoothing_add: 0.22,
            deadzone_add: 0.15,
            angle_snap_add_deg: 1.5,
            accel_mode: StyleAccelMode::None,
            accel_strength: 0.0,
            accel_cap: 1.0,
            velocity_midpoint: 6.0,
            custom_curve_points: vec![[0.0, 0.85], [6.0, 0.95], [16.0, 1.05]],
        }
    }

    pub fn tremor_steady_hand() -> Self {
        Self {
            id: "tremor-steady-hand".to_string(),
            name: "Tremor & Steady-Hand Assist".to_string(),
            category: StyleCategory::Accessibility,
            description:
                "Attenuates involuntary 4-8 Hz hand tremor and resting micro-shimmer while preserving intentional sweeps."
                    .to_string(),
            citation_note:
                "Feys et al. (JRRD 2001), Wobbrock & Gajos (TACCESS 2008), Casiez et al. (CHI 2012)."
                    .to_string(),
            sensitivity_scale: 0.80,
            yx_bias: 1.0,
            smoothing_add: 0.58,
            deadzone_add: 0.85,
            angle_snap_add_deg: 1.0,
            accel_mode: StyleAccelMode::Natural,
            accel_strength: 0.18,
            accel_cap: 1.25,
            velocity_midpoint: 7.5,
            custom_curve_points: vec![[0.0, 0.72], [4.0, 0.9], [14.0, 1.2]],
        }
    }

    pub fn ergonomic_wrist_saver() -> Self {
        Self {
            id: "ergonomic-wrist-saver".to_string(),
            name: "Ergonomic Wrist Saver".to_string(),
            category: StyleCategory::Ergonomic,
            description:
                "Capped natural CD-gain boost for compact desks and multi-monitor travel with less wrist strain."
                    .to_string(),
            citation_note:
                "Control-display gain trade-offs (Casiez, Vogel, Balakrishnan & Cockburn, HCI 2008)."
                    .to_string(),
            sensitivity_scale: 0.95,
            yx_bias: 1.05,
            smoothing_add: 0.10,
            deadzone_add: 0.0,
            angle_snap_add_deg: 0.0,
            accel_mode: StyleAccelMode::Natural,
            accel_strength: 0.42,
            accel_cap: 1.65,
            velocity_midpoint: 5.5,
            custom_curve_points: vec![[0.0, 0.92], [5.0, 1.28], [15.0, 1.62]],
        }
    }

    pub fn fps_velocity_flow() -> Self {
        Self {
            id: "fps-velocity-flow".to_string(),
            name: "FPS Velocity Flow".to_string(),
            category: StyleCategory::Velocity,
            description:
                "Crisp low-speed tracking transitioning smoothly into a bounded high-speed flick ceiling."
                    .to_string(),
            citation_note:
                "Fitts's Law ballistic/corrective submovements (MacKenzie 1992) + RawAccel Synchronous."
                    .to_string(),
            sensitivity_scale: 0.90,
            yx_bias: 1.0,
            smoothing_add: 0.0,
            deadzone_add: 0.0,
            angle_snap_add_deg: 0.0,
            accel_mode: StyleAccelMode::Synchronous,
            accel_strength: 0.35,
            accel_cap: 1.45,
            velocity_midpoint: 7.0,
            custom_curve_points: vec![[0.0, 0.90], [7.0, 1.15], [16.0, 1.45]],
        }
    }

    pub fn illustration_ink() -> Self {
        Self {
            id: "illustration-ink".to_string(),
            name: "Illustration & Ink Flow".to_string(),
            category: StyleCategory::Creative,
            description:
                "Silky stroke stabilization for pen-like curves and vector art without corner overshoot."
                    .to_string(),
            citation_note: "Speed-adaptive stroke smoothing (Casiez et al., CHI 2012).".to_string(),
            sensitivity_scale: 0.92,
            yx_bias: 1.0,
            smoothing_add: 0.38,
            deadzone_add: 0.1,
            angle_snap_add_deg: 0.0,
            accel_mode: StyleAccelMode::None,
            accel_strength: 0.0,
            accel_cap: 1.0,
            velocity_midpoint: 6.0,
            custom_curve_points: vec![[0.0, 0.92], [8.0, 0.92], [16.0, 0.92]],
        }
    }

    pub fn defaults() -> Vec<Self> {
        vec![
            Self::neutral(),
            Self::cad_precision(),
            Self::tremor_steady_hand(),
            Self::ergonomic_wrist_saver(),
            Self::fps_velocity_flow(),
            Self::illustration_ink(),
        ]
    }

    /// Evaluates the style's speed-to-multiplier transfer curve for previews & live processing.
    pub fn eval_speed_multiplier(&self, speed_cps: f64) -> f64 {
        let s = speed_cps.max(0.0);
        let base = self.sensitivity_scale.clamp(0.3, 3.0);
        let cap = self.accel_cap.clamp(1.0, 3.0);
        let str_k = self.accel_strength.clamp(0.0, 1.0);
        let mid = self.velocity_midpoint.max(0.5);

        let dynamic = match self.accel_mode {
            StyleAccelMode::None => 1.0,
            StyleAccelMode::Linear => (1.0 + str_k * (s / mid) * 0.5).min(cap),
            StyleAccelMode::Natural => {
                let decay = (-str_k * 0.35 * s / (mid * 0.4)).exp();
                1.0 + (cap - 1.0) * (1.0 - decay)
            }
            StyleAccelMode::Synchronous => {
                let ratio = (s / mid).clamp(0.0, 4.0);
                let logistic = 1.0 / (1.0 + (-2.4 * (ratio - 1.0) * (0.4 + str_k)).exp());
                1.0 + (cap - 1.0) * logistic
            }
            StyleAccelMode::Power => (1.0 + str_k * (s / mid).powf(0.65) * 0.55).min(cap),
            StyleAccelMode::CustomCurve => interp_curve(&self.custom_curve_points, s),
        };

        (base * dynamic).clamp(MIN_EFFECTIVE_GAIN, MAX_EFFECTIVE_GAIN)
    }

    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

fn interp_curve(pts: &[[f64; 2]], x: f64) -> f64 {
    if pts.is_empty() {
        return 1.0;
    }
    if x <= pts[0][0] {
        return pts[0][1];
    }
    for w in pts.windows(2) {
        if x <= w[1][0] && (w[1][0] - w[0][0]).abs() > 1e-6 {
            let t = (x - w[0][0]) / (w[1][0] - w[0][0]);
            return w[0][1] + t * (w[1][1] - w[0][1]);
        }
    }
    pts.last().map(|p| p[1]).unwrap_or(1.0)
}

/// Composes Layer 1 (`SurfaceProfile`) and Layer 2 (`MotionStyle`) into one effective profile.
pub fn compose_effective_profile(
    surface: Option<&SurfaceProfile>,
    style: Option<&MotionStyle>,
) -> SurfaceProfile {
    let mut out = surface
        .cloned()
        .unwrap_or_else(SurfaceProfile::normal_baseline);

    if let Some(st) = style {
        out.global_gain =
            (out.global_gain * st.sensitivity_scale).clamp(MIN_EFFECTIVE_GAIN, MAX_EFFECTIVE_GAIN);
        if (st.yx_bias - 1.0).abs() > 1e-3 {
            out.apply_cardinal_trim(st.yx_bias, 1.0, 1.0);
        }
        out.smoothing_strength = (out.smoothing_strength + st.smoothing_add).clamp(0.0, 0.95);
        out.micro_deadzone = (out.micro_deadzone + st.deadzone_add).clamp(0.0, 3.0);
        out.angle_snap_deg = (out.angle_snap_deg + st.angle_snap_add_deg).clamp(0.0, 12.0);
        if st.accel_mode != StyleAccelMode::None {
            let style_boost = (st.accel_cap - 1.0) * (0.4 + 0.6 * st.accel_strength);
            out.speed_compensation = (out.speed_compensation + style_boost).clamp(-0.5, 1.25);
        }
        if surface.is_some() {
            out.name = format!("{} + {}", out.name, st.name);
        } else {
            out.name = st.name.clone();
        }
    }

    out
}
