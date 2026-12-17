use crate::math::{PolarGainCurve, BINS};
use crate::theme::UiThemePreset;
use serde::{Deserialize, Serialize};

/// Mouse hardware classification so calibration & heuristics can adapt to future pointer types.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DeviceKind {
    #[default]
    StandardMouse,
    VerticalMouse,
    Trackball,
    HighPollingWireless,
    Custom(String),
}

impl DeviceKind {
    pub fn label(&self) -> &str {
        match self {
            Self::StandardMouse => "Standard Mouse",
            Self::VerticalMouse => "Vertical Mouse",
            Self::Trackball => "Trackball",
            Self::HighPollingWireless => "High-Polling Wireless",
            Self::Custom(name) => name.as_str(),
        }
    }

    pub fn standard_variants() -> Vec<Self> {
        vec![
            Self::StandardMouse,
            Self::VerticalMouse,
            Self::Trackball,
            Self::HighPollingWireless,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseDeviceSpec {
    pub id: String,
    pub name: String,
    pub vid_pid: String,
    pub kind: DeviceKind,
    pub dpi_hint: u32,
    pub polling_hz_hint: u32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SurfaceProfile {
    pub id: String,
    pub name: String,
    pub description: String,
    pub device_kind: DeviceKind,
    pub global_gain: f64,
    pub rotation_deg: f64,
    pub polar: PolarGainCurve,
    pub smoothing_strength: f64,
    pub spike_clamp: f64,
    pub baseline_counts_per_ref: f64,
    /// Measured raw sensor response per bin relative to 1.0 normal before calibration.
    pub measured_raw_bins: [f64; BINS],
}

impl SurfaceProfile {
    pub fn normal_baseline() -> Self {
        Self {
            id: "normal-pad".to_string(),
            name: "Normal Mousepad".to_string(),
            description: "Neutral 1.0x reference baseline with no surface distortion.".to_string(),
            device_kind: DeviceKind::StandardMouse,
            global_gain: 1.0,
            rotation_deg: 0.0,
            polar: PolarGainCurve::default(),
            smoothing_strength: 0.0,
            spike_clamp: 220.0,
            baseline_counts_per_ref: 1600.0,
            measured_raw_bins: [1.0; BINS],
        }
    }

    pub fn example_wood_grain() -> Self {
        // Simulates wood grain: slower across grain (vertical), slight sensor tilt.
        let mut raw = [1.0; BINS];
        let mut gains = [1.0; BINS];
        for i in 0..BINS {
            let theta = PolarGainCurve::bin_angle_rad(i);
            let grain_factor = 1.0 - 0.16 * theta.sin().powi(2) + 0.04 * theta.cos();
            raw[i] = grain_factor;
            gains[i] = (1.0 / grain_factor).clamp(0.35, 2.8);
        }
        Self {
            id: "wood-grain".to_string(),
            name: "Wood Table (Grain)".to_string(),
            description: "Compensates cross-grain drag and subtle desk tilt.".to_string(),
            device_kind: DeviceKind::StandardMouse,
            global_gain: 1.06,
            rotation_deg: -2.5,
            polar: PolarGainCurve {
                gains,
                angle_offsets_deg: [0.0; BINS],
            },
            smoothing_strength: 0.18,
            spike_clamp: 180.0,
            baseline_counts_per_ref: 1600.0,
            measured_raw_bins: raw,
        }
    }

    pub fn example_rough_fabric() -> Self {
        let mut raw = [1.0; BINS];
        let mut gains = [1.0; BINS];
        for i in 0..BINS {
            let theta = PolarGainCurve::bin_angle_rad(i);
            let weave = 0.84 + 0.09 * (2.0 * theta).cos() - 0.05 * theta.sin();
            raw[i] = weave;
            gains[i] = (1.0 / weave).clamp(0.35, 2.8);
        }
        Self {
            id: "rough-fabric".to_string(),
            name: "Rough Fabric / Couch".to_string(),
            description: "Boosts dropped tracking on uneven weave and adds gentle jitter damping."
                .to_string(),
            device_kind: DeviceKind::StandardMouse,
            global_gain: 1.15,
            rotation_deg: 1.5,
            polar: PolarGainCurve {
                gains,
                angle_offsets_deg: [0.0; BINS],
            },
            smoothing_strength: 0.35,
            spike_clamp: 150.0,
            baseline_counts_per_ref: 1600.0,
            measured_raw_bins: raw,
        }
    }

    pub fn to_pretty_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }

    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppRule {
    pub id: String,
    pub name: String,
    pub process_name: String,
    pub title_contains: Option<String>,
    pub profile_id: String,
    pub theme_preset_name: Option<String>,
    pub enabled: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BackendPreference {
    RawAccelPreferred,
    UserModeFallback,
    ObserveOnly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppConfig {
    pub active_profile_id: String,
    pub enabled: bool,
    pub backend_preference: BackendPreference,
    pub rawaccel_writer_path: Option<String>,
    pub selected_device_id: Option<String>,
    pub baseline_counts_per_ref: f64,
    pub profiles: Vec<SurfaceProfile>,
    pub app_rules: Vec<AppRule>,
    pub active_theme: UiThemePreset,
    pub anti_cheat_watchlist: Vec<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            active_profile_id: "normal-pad".to_string(),
            enabled: true,
            backend_preference: BackendPreference::RawAccelPreferred,
            rawaccel_writer_path: None,
            selected_device_id: None,
            baseline_counts_per_ref: 1600.0,
            profiles: vec![
                SurfaceProfile::normal_baseline(),
                SurfaceProfile::example_wood_grain(),
                SurfaceProfile::example_rough_fabric(),
            ],
            app_rules: vec![AppRule {
                id: "rule-cad-example".to_string(),
                name: "CAD / Precision Example".to_string(),
                process_name: "blender.exe".to_string(),
                title_contains: None,
                profile_id: "normal-pad".to_string(),
                theme_preset_name: None,
                enabled: false,
            }],
            active_theme: UiThemePreset::dark(),
            anti_cheat_watchlist: default_anti_cheat_watchlist(),
        }
    }
}

impl AppConfig {
    pub fn active_profile(&self) -> &SurfaceProfile {
        self.profiles
            .iter()
            .find(|p| p.id == self.active_profile_id)
            .or_else(|| self.profiles.first())
            .expect("AppConfig always retains at least one profile")
    }

    pub fn match_app_rule(&self, process_name: &str, window_title: &str) -> Option<&AppRule> {
        let proc_lower = process_name.to_ascii_lowercase();
        let title_lower = window_title.to_ascii_lowercase();
        self.app_rules.iter().find(|r| {
            if !r.enabled || r.process_name.trim().is_empty() {
                return false;
            }
            let proc_match = proc_lower == r.process_name.trim().to_ascii_lowercase();
            if !proc_match {
                return false;
            }
            match &r.title_contains {
                Some(sub) if !sub.trim().is_empty() => {
                    title_lower.contains(&sub.trim().to_ascii_lowercase())
                }
                _ => true,
            }
        })
    }
}

pub fn default_anti_cheat_watchlist() -> Vec<String> {
    vec![
        "vgc.exe".to_string(),
        "vgtray.exe".to_string(),
        "EasyAntiCheat.exe".to_string(),
        "EasyAntiCheat_EOS.exe".to_string(),
        "BEService.exe".to_string(),
        "FACEITClient.exe".to_string(),
        "VALORANT-Win64-Shipping.exe".to_string(),
    ]
}
