use crate::math::{PolarGainCurve, Vec2, BINS};
use crate::profile::{DeviceKind, SurfaceProfile};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationMode {
    QuickCircle,
    EightWayCompass,
    BaselineSwipe,
}

impl CalibrationMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::QuickCircle => "Quick Circle",
            Self::EightWayCompass => "8-Way Compass",
            Self::BaselineSwipe => "Baseline Span",
        }
    }
}

/// Prompted 8-way compass directions in screen-space degrees (0 = Right, 90 = Down, -90 = Up).
pub const COMPASS_ANGLES_DEG: [f64; 8] = [-90.0, -45.0, 0.0, 45.0, 90.0, 135.0, 180.0, -135.0];
pub const COMPASS_LABELS: [&str; 8] = [
    "Up",
    "Up-Right",
    "Right",
    "Down-Right",
    "Down",
    "Down-Left",
    "Left",
    "Up-Left",
];

const MIN_CIRCLE_SAMPLES: usize = 90;
const MIN_COMPASS_TRAVEL_PER_DIR: f64 = 120.0;
const MAX_TRAIL_POINTS: usize = 160;

#[derive(Debug, Clone)]
pub struct CalibrationSession {
    pub mode: CalibrationMode,
    pub sample_count: usize,
    pub trail: Vec<(f32, f32)>,
    trail_pos: (f32, f32),
    bin_dist_sum: [f64; BINS],
    bin_counts: [usize; BINS],
    bin_jitter_sum: [f64; BINS],
    compass_travel: [f64; 8],
    compass_drift_sum: [f64; 8],
    compass_samples: [usize; 8],
    active_compass_idx: usize,
    baseline_travel_x: f64,
}

impl CalibrationSession {
    pub fn new(mode: CalibrationMode) -> Self {
        Self {
            mode,
            sample_count: 0,
            trail: Vec::with_capacity(MAX_TRAIL_POINTS),
            trail_pos: (0.0, 0.0),
            bin_dist_sum: [0.0; BINS],
            bin_counts: [0; BINS],
            bin_jitter_sum: [0.0; BINS],
            compass_travel: [0.0; 8],
            compass_drift_sum: [0.0; 8],
            compass_samples: [0; 8],
            active_compass_idx: 0,
            baseline_travel_x: 0.0,
        }
    }

    pub fn push_sample(&mut self, dx: f64, dy: f64, _dt_ms: f64) {
        let v = Vec2::new(dx, dy);
        let mag = v.magnitude();
        if mag < 1.2 {
            return;
        }
        self.sample_count += 1;

        self.trail_pos.0 = (self.trail_pos.0 + dx as f32 * 0.0025).clamp(-1.0, 1.0);
        self.trail_pos.1 = (self.trail_pos.1 + dy as f32 * 0.0025).clamp(-1.0, 1.0);
        if self.trail.len() >= MAX_TRAIL_POINTS {
            self.trail.remove(0);
        }
        self.trail.push(self.trail_pos);

        match self.mode {
            CalibrationMode::QuickCircle => self.record_circle_sample(v, mag),
            CalibrationMode::EightWayCompass => self.record_compass_sample(v, mag),
            CalibrationMode::BaselineSwipe => {
                self.baseline_travel_x += dx.abs();
            }
        }
    }

    fn record_circle_sample(&mut self, v: Vec2, mag: f64) {
        let bin = angle_to_bin(v.angle());
        self.bin_dist_sum[bin] += mag;
        self.bin_counts[bin] += 1;
        // Track short-step jitter variation proxy.
        if mag < 3.5 {
            self.bin_jitter_sum[bin] += 1.0;
        }
    }

    fn record_compass_sample(&mut self, v: Vec2, _mag: f64) {
        if self.active_compass_idx >= 8 {
            return;
        }
        let target_rad = COMPASS_ANGLES_DEG[self.active_compass_idx].to_radians();
        let target_dir = Vec2::new(target_rad.cos(), target_rad.sin());
        let proj = v.x * target_dir.x + v.y * target_dir.y;

        if proj > 0.5 {
            self.compass_travel[self.active_compass_idx] += proj;
            let err_rad = wrap_angle_pi(target_rad - v.angle());
            self.compass_drift_sum[self.active_compass_idx] += err_rad.to_degrees();
            self.compass_samples[self.active_compass_idx] += 1;
        }

        if self.compass_travel[self.active_compass_idx] >= MIN_COMPASS_TRAVEL_PER_DIR
            && self.active_compass_idx < 7
        {
            self.active_compass_idx += 1;
            self.trail_pos = (0.0, 0.0);
        }
    }

    pub fn active_direction_index(&self) -> usize {
        self.active_compass_idx.min(7)
    }

    pub fn progress(&self) -> f32 {
        match self.mode {
            CalibrationMode::QuickCircle => {
                let covered_bins = self.bin_counts.iter().filter(|&&c| c >= 3).count();
                let bin_ratio = covered_bins as f32 / BINS as f32;
                let sample_ratio = (self.sample_count as f32 / MIN_CIRCLE_SAMPLES as f32).min(1.0);
                (bin_ratio * 0.55 + sample_ratio * 0.45).clamp(0.0, 1.0)
            }
            CalibrationMode::EightWayCompass => {
                let sum: f64 = self
                    .compass_travel
                    .iter()
                    .map(|&t| (t / MIN_COMPASS_TRAVEL_PER_DIR).min(1.0))
                    .sum();
                (sum as f32 / 8.0).clamp(0.0, 1.0)
            }
            CalibrationMode::BaselineSwipe => {
                (self.baseline_travel_x as f32 / 400.0).clamp(0.0, 1.0)
            }
        }
    }

    pub fn can_finish(&self) -> bool {
        match self.mode {
            CalibrationMode::QuickCircle => {
                let covered = self.bin_counts.iter().filter(|&&c| c >= 2).count();
                self.sample_count >= 40 && covered >= 8
            }
            CalibrationMode::EightWayCompass => {
                self.compass_travel.iter().filter(|&&t| t >= 40.0).count() >= 6
            }
            CalibrationMode::BaselineSwipe => self.baseline_travel_x >= 120.0,
        }
    }

    pub fn measured_baseline_counts(&self) -> f64 {
        self.baseline_travel_x
    }

    pub fn finalize(
        &self,
        name: &str,
        baseline_counts: f64,
        device_kind: DeviceKind,
    ) -> SurfaceProfile {
        match self.mode {
            CalibrationMode::QuickCircle => self.solve_circle(name, baseline_counts, device_kind),
            CalibrationMode::EightWayCompass => {
                self.solve_compass(name, baseline_counts, device_kind)
            }
            CalibrationMode::BaselineSwipe => {
                let mut profile = SurfaceProfile::normal_baseline();
                profile.id = slugify(name);
                profile.name = name.to_string();
                profile.device_kind = device_kind;
                profile.baseline_counts_per_ref = baseline_counts.max(100.0);
                if self.baseline_travel_x > 10.0 {
                    profile.global_gain =
                        (baseline_counts / self.baseline_travel_x).clamp(0.35, 2.8);
                }
                profile
            }
        }
    }

    fn solve_circle(
        &self,
        name: &str,
        baseline_counts: f64,
        device_kind: DeviceKind,
    ) -> SurfaceProfile {
        let mut raw_bins = [1.0; BINS];
        let mut populated = Vec::new();
        for i in 0..BINS {
            if self.bin_counts[i] > 0 {
                let mean = self.bin_dist_sum[i] / self.bin_counts[i] as f64;
                raw_bins[i] = mean;
                populated.push(mean);
            }
        }
        let global_mean = if populated.is_empty() {
            1.0
        } else {
            populated.iter().sum::<f64>() / populated.len() as f64
        }
        .max(0.001);

        // Fill unvisited bins with mean before normalizing, then smooth slightly across neighbors.
        for i in 0..BINS {
            if self.bin_counts[i] == 0 {
                raw_bins[i] = global_mean;
            }
            raw_bins[i] /= global_mean;
        }
        let smoothed_raw = circular_smooth(&raw_bins);
        let mut gains = [1.0; BINS];
        for i in 0..BINS {
            gains[i] = (1.0 / smoothed_raw[i].max(0.25)).clamp(0.35, 2.8);
        }

        let total_samples = self.sample_count.max(1) as f64;
        let jitter_ratio = self.bin_jitter_sum.iter().sum::<f64>() / total_samples;
        let smoothing = (jitter_ratio * 0.5).clamp(0.0, 0.45);

        SurfaceProfile {
            id: slugify(name),
            name: name.to_string(),
            description: "Calibrated via Quick Circle surface trace.".to_string(),
            device_kind,
            global_gain: 1.0,
            rotation_deg: estimate_principal_tilt(&smoothed_raw),
            polar: PolarGainCurve {
                gains,
                angle_offsets_deg: [0.0; BINS],
            },
            smoothing_strength: smoothing,
            spike_clamp: 180.0,
            baseline_counts_per_ref: baseline_counts,
            measured_raw_bins: smoothed_raw,
        }
    }

    fn solve_compass(
        &self,
        name: &str,
        baseline_counts: f64,
        device_kind: DeviceKind,
    ) -> SurfaceProfile {
        let mut dir_speeds = [0.0; 8];
        let mut valid = Vec::new();
        for i in 0..8 {
            if self.compass_samples[i] > 0 {
                let avg_step = self.compass_travel[i] / self.compass_samples[i] as f64;
                dir_speeds[i] = avg_step;
                valid.push(avg_step);
            }
        }
        let mean_speed = if valid.is_empty() {
            1.0
        } else {
            valid.iter().sum::<f64>() / valid.len() as f64
        }
        .max(0.001);

        let mut dir_norm = [1.0; 8];
        let mut dir_drift = [0.0; 8];
        for i in 0..8 {
            dir_norm[i] = if self.compass_samples[i] > 0 {
                (dir_speeds[i] / mean_speed).clamp(0.25, 3.0)
            } else {
                1.0
            };
            if self.compass_samples[i] > 0 {
                dir_drift[i] =
                    (self.compass_drift_sum[i] / self.compass_samples[i] as f64).clamp(-20.0, 20.0);
            }
        }

        // Map 8 compass directions (starting at -90 deg = bin 4, stepping +2 bins = +45 deg each) to 16 bins.
        let mut raw_bins = [1.0; BINS];
        let mut gains = [1.0; BINS];
        let mut offsets = [0.0; BINS];
        for i in 0..8 {
            let b0 = (4 + i * 2) % BINS;
            let b_next = (4 + ((i + 1) % 8) * 2) % BINS;
            let b_mid = (b0 + 1) % BINS;

            raw_bins[b0] = dir_norm[i];
            raw_bins[b_mid] = 0.5 * (dir_norm[i] + dir_norm[(i + 1) % 8]);
            gains[b0] = (1.0 / raw_bins[b0]).clamp(0.35, 2.8);
            gains[b_mid] = (1.0 / raw_bins[b_mid]).clamp(0.35, 2.8);

            offsets[b0] = dir_drift[i];
            offsets[b_mid] = 0.5 * (dir_drift[i] + dir_drift[(i + 1) % 8]);
            let _ = b_next;
        }

        let avg_rotation = dir_drift.iter().sum::<f64>() / 8.0;
        for o in &mut offsets {
            *o = (*o - avg_rotation).clamp(-15.0, 15.0);
        }

        SurfaceProfile {
            id: slugify(name),
            name: name.to_string(),
            description: "Calibrated via 8-Way Compass sweeps.".to_string(),
            device_kind,
            global_gain: 1.0,
            rotation_deg: avg_rotation.clamp(-25.0, 25.0),
            polar: PolarGainCurve {
                gains,
                angle_offsets_deg: offsets,
            },
            smoothing_strength: 0.12,
            spike_clamp: 180.0,
            baseline_counts_per_ref: baseline_counts,
            measured_raw_bins: raw_bins,
        }
    }
}

fn angle_to_bin(angle_rad: f64) -> usize {
    let wrapped = (angle_rad + PI).rem_euclid(TAU);
    ((wrapped / TAU * BINS as f64).floor() as usize) % BINS
}

fn wrap_angle_pi(a: f64) -> f64 {
    (a + PI).rem_euclid(TAU) - PI
}

fn circular_smooth(bins: &[f64; BINS]) -> [f64; BINS] {
    let mut out = [1.0; BINS];
    for i in 0..BINS {
        let prev = bins[(i + BINS - 1) % BINS];
        let next = bins[(i + 1) % BINS];
        out[i] = 0.2 * prev + 0.6 * bins[i] + 0.2 * next;
    }
    out
}

fn estimate_principal_tilt(raw_bins: &[f64; BINS]) -> f64 {
    let mut cos2 = 0.0;
    let mut sin2 = 0.0;
    for (i, &val) in raw_bins.iter().enumerate() {
        let theta = PolarGainCurve::bin_angle_rad(i);
        let weight = val - 1.0;
        cos2 += weight * (2.0 * theta).cos();
        sin2 += weight * (2.0 * theta).sin();
    }
    if cos2.abs() < 1e-4 && sin2.abs() < 1e-4 {
        return 0.0;
    }
    let axis_deg = 0.5 * sin2.atan2(cos2).to_degrees();
    // Keep estimated tilt subtle unless strongly skewed.
    (axis_deg * 0.25).clamp(-15.0, 15.0)
}

fn slugify(name: &str) -> String {
    let mut s: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .collect();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    let trimmed = s.trim_matches('-');
    if trimmed.is_empty() {
        "custom-surface".to_string()
    } else {
        trimmed.to_string()
    }
}
