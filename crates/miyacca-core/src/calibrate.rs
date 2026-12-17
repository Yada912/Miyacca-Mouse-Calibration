use crate::math::{PolarGainCurve, BINS};
use crate::profile::{DeviceKind, SurfaceProfile};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationPath {
    OrbitalLoop,
    EightWayStar,
    MultiZoneGrid,
    SpeedRamp,
}

impl CalibrationPath {
    pub const ALL: [Self; 4] = [
        Self::OrbitalLoop,
        Self::EightWayStar,
        Self::MultiZoneGrid,
        Self::SpeedRamp,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::OrbitalLoop => "Orbital Loop",
            Self::EightWayStar => "8-Way Star",
            Self::MultiZoneGrid => "Multi-Zone ∞",
            Self::SpeedRamp => "Speed Ramp",
        }
    }

    pub fn cue(self) -> &'static str {
        match self {
            Self::OrbitalLoop => "Follow the moving dot smoothly around the circular loop.",
            Self::EightWayStar => "Track the dot out and back along each of the 8 compass spokes.",
            Self::MultiZoneGrid => "Follow the figure-8 path across every corner and center zone.",
            Self::SpeedRamp => "Follow the dot as it alternates slow precision and fast sweeps.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArenaSize {
    Partial,
    FullScreen,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationParams {
    pub path: CalibrationPath,
    pub arena_size: ArenaSize,
    pub target_speed: f32,
    pub laps: u8,
    pub lock_radius_norm: f32,
    pub outlier_reject_sigma: f64,
    pub curve_smooth_passes: u8,
    pub enable_drift_correction: bool,
    pub enable_speed_comp: bool,
}

impl Default for CalibrationParams {
    fn default() -> Self {
        Self {
            path: CalibrationPath::MultiZoneGrid,
            arena_size: ArenaSize::Partial,
            target_speed: 1.0,
            laps: 2,
            lock_radius_norm: 0.18,
            outlier_reject_sigma: 2.5,
            curve_smooth_passes: 1,
            enable_drift_correction: true,
            enable_speed_comp: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetPoint {
    pub pos: (f32, f32),
    pub vel: (f32, f32),
    pub speed_tier: f32,
}

/// Prompted 8-way compass angles in screen space (0 = Right, 90 = Down, -90 = Up).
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

const MAX_TRAIL_POINTS: usize = 140;

#[derive(Debug, Clone)]
pub struct CalibrationSession {
    pub params: CalibrationParams,
    progress_val: f32,
    pub sample_count: usize,
    pub total_frames: usize,
    pub locked_frames: usize,
    pub is_locked: bool,
    pub target_trail: Vec<(f32, f32)>,
    pub cursor_trail: Vec<(f32, f32)>,
    bin_lag_sum: [f64; BINS],
    bin_drift_sum: [f64; BINS],
    bin_frame_counts: [usize; BINS],
    bin_raw_mag_sum: [f64; BINS],
    bin_raw_counts: [usize; BINS],
    slow_lag_sum: f64,
    slow_lag_count: usize,
    fast_lag_sum: f64,
    fast_lag_count: usize,
    micro_jitter_frames: usize,
    zone_err_sum: [f64; 9],
    zone_counts: [usize; 9],
}

impl CalibrationSession {
    pub fn new(params: CalibrationParams) -> Self {
        Self {
            params,
            progress_val: 0.0,
            sample_count: 0,
            total_frames: 0,
            locked_frames: 0,
            is_locked: false,
            target_trail: Vec::with_capacity(MAX_TRAIL_POINTS),
            cursor_trail: Vec::with_capacity(MAX_TRAIL_POINTS),
            bin_lag_sum: [0.0; BINS],
            bin_drift_sum: [0.0; BINS],
            bin_frame_counts: [0; BINS],
            bin_raw_mag_sum: [0.0; BINS],
            bin_raw_counts: [0; BINS],
            slow_lag_sum: 0.0,
            slow_lag_count: 0,
            fast_lag_sum: 0.0,
            fast_lag_count: 0,
            micro_jitter_frames: 0,
            zone_err_sum: [0.0; 9],
            zone_counts: [0; 9],
        }
    }

    pub fn progress(&self) -> f32 {
        self.progress_val.clamp(0.0, 1.0)
    }

    pub fn current_target(&self) -> TargetPoint {
        self.target_at(self.progress_val)
    }

    pub fn is_complete(&self) -> bool {
        self.progress_val >= 0.999
    }

    pub fn can_finish(&self) -> bool {
        let covered = self.bin_frame_counts.iter().filter(|&&c| c >= 2).count()
            + self.bin_raw_counts.iter().filter(|&&c| c >= 2).count();
        self.total_frames >= 25 || (self.sample_count >= 25 && covered >= 4)
    }

    pub fn lock_accuracy_pct(&self) -> f32 {
        if self.total_frames == 0 {
            100.0
        } else {
            (self.locked_frames as f32 / self.total_frames as f32) * 100.0
        }
    }

    pub fn zone_sample_counts(&self) -> [usize; 9] {
        self.zone_counts
    }

    pub fn target_at(&self, progress: f32) -> TargetPoint {
        let laps = self.params.laps.max(1) as f32;
        let lap_u = (progress.clamp(0.0, 1.0) * laps).fract();
        let pos = eval_path_pos(self.params.path, lap_u);
        let eps = 0.002_f32;
        let next = eval_path_pos(self.params.path, (lap_u + eps).fract());
        let vx = (next.0 - pos.0) / eps;
        let vy = (next.1 - pos.1) / eps;
        let speed_mag = (vx * vx + vy * vy).sqrt();

        let speed_tier = if self.params.path == CalibrationPath::SpeedRamp {
            if (lap_u * 4.0) % 2.0 < 1.0 {
                0.65
            } else {
                1.45
            }
        } else {
            (speed_mag / 4.2).clamp(0.5, 1.6)
        };

        TargetPoint {
            pos,
            vel: (vx, vy),
            speed_tier,
        }
    }

    pub fn sample_preview_path(&self, steps: usize) -> Vec<(f32, f32)> {
        let count = steps.max(16);
        (0..=count)
            .map(|i| {
                let u = i as f32 / count as f32;
                eval_path_pos(self.params.path, u)
            })
            .collect()
    }

    /// Advances the target dot and records pointer tracking error + raw sensor deltas.
    pub fn step_tracking(
        &mut self,
        dt_sec: f32,
        cursor_norm: Option<(f32, f32)>,
        raw_dx: f64,
        raw_dy: f64,
    ) {
        let base_lap_secs = match self.params.path {
            CalibrationPath::OrbitalLoop => 4.2,
            CalibrationPath::EightWayStar => 7.0,
            CalibrationPath::MultiZoneGrid => 5.5,
            CalibrationPath::SpeedRamp => 5.0,
        };
        let total_secs = (self.params.laps.max(1) as f32 * base_lap_secs)
            / self.params.target_speed.clamp(0.35, 2.5);

        self.progress_val = (self.progress_val + dt_sec.max(0.0) / total_secs).min(1.0);

        let target = self.current_target();
        push_ring(&mut self.target_trail, target.pos);

        let raw_mag = (raw_dx * raw_dx + raw_dy * raw_dy).sqrt();
        if raw_mag >= 1.2 {
            self.sample_count += 1;
            let raw_bin = angle_to_bin(raw_dy.atan2(raw_dx));
            self.bin_raw_mag_sum[raw_bin] += raw_mag;
            self.bin_raw_counts[raw_bin] += 1;
            if raw_mag < 3.0 {
                self.micro_jitter_frames += 1;
            }
        }

        if let Some((cx, cy)) = cursor_norm {
            push_ring(&mut self.cursor_trail, (cx, cy));
            let err_x = (target.pos.0 - cx) as f64;
            let err_y = (target.pos.1 - cy) as f64;
            let dist = (err_x * err_x + err_y * err_y).sqrt();

            self.total_frames += 1;
            self.is_locked = dist <= self.params.lock_radius_norm as f64;
            if self.is_locked {
                self.locked_frames += 1;
            }

            let max_err = self.params.outlier_reject_sigma.clamp(1.2, 5.0)
                * self.params.lock_radius_norm as f64;
            if dist <= max_err {
                let zone = pos_to_zone(target.pos);
                self.zone_err_sum[zone] += dist;
                self.zone_counts[zone] += 1;

                let v_mag =
                    ((target.vel.0 * target.vel.0 + target.vel.1 * target.vel.1) as f64).sqrt();
                if v_mag > 1e-4 {
                    let tx = target.vel.0 as f64 / v_mag;
                    let ty = target.vel.1 as f64 / v_mag;
                    let nx = -ty;
                    let ny = tx;

                    // Positive lag_along: cursor is behind target along path -> surface slower here.
                    let lag_along = err_x * tx + err_y * ty;
                    let perp_drift = err_x * nx + err_y * ny;

                    let bin = angle_to_bin(ty.atan2(tx));
                    self.bin_lag_sum[bin] += lag_along;
                    self.bin_drift_sum[bin] += perp_drift;
                    self.bin_frame_counts[bin] += 1;

                    if target.speed_tier < 0.9 {
                        self.slow_lag_sum += lag_along;
                        self.slow_lag_count += 1;
                    } else if target.speed_tier >= 1.1 {
                        self.fast_lag_sum += lag_along;
                        self.fast_lag_count += 1;
                    }
                }
            }
        }
    }

    pub fn finalize(
        &self,
        name: &str,
        description: &str,
        baseline_counts: f64,
        device_kind: DeviceKind,
    ) -> SurfaceProfile {
        let mut raw_bins = [1.0; BINS];
        let lock_r = (self.params.lock_radius_norm as f64).max(0.05);

        let raw_global_mean = {
            let mut sum = 0.0;
            let mut cnt = 0usize;
            for i in 0..BINS {
                if self.bin_raw_counts[i] > 0 {
                    sum += self.bin_raw_mag_sum[i];
                    cnt += self.bin_raw_counts[i];
                }
            }
            if cnt > 0 {
                (sum / cnt as f64).max(0.001)
            } else {
                1.0
            }
        };

        let mut drift_deg = [0.0; BINS];
        for i in 0..BINS {
            let has_lag = self.bin_frame_counts[i] > 0;
            let has_raw = self.bin_raw_counts[i] > 0;

            let lag_resp = if has_lag {
                let mean_lag = self.bin_lag_sum[i] / self.bin_frame_counts[i] as f64;
                // Positive lag means the surface felt slower -> raw response < 1.0.
                (1.0 - (mean_lag / lock_r) * 0.85).clamp(0.45, 1.65)
            } else {
                1.0
            };

            let raw_resp = if has_raw {
                ((self.bin_raw_mag_sum[i] / self.bin_raw_counts[i] as f64) / raw_global_mean)
                    .clamp(0.45, 1.65)
            } else {
                1.0
            };

            raw_bins[i] = match (has_lag, has_raw) {
                (true, true) => 0.7 * lag_resp + 0.3 * raw_resp,
                (true, false) => lag_resp,
                (false, true) => raw_resp,
                (false, false) => 1.0,
            };

            if has_lag && self.params.enable_drift_correction {
                let mean_perp = self.bin_drift_sum[i] / self.bin_frame_counts[i] as f64;
                drift_deg[i] = ((mean_perp / lock_r) * 14.0).clamp(-15.0, 15.0);
            }
        }

        let mut smoothed_raw = raw_bins;
        for _ in 0..self.params.curve_smooth_passes.min(4) {
            smoothed_raw = circular_smooth(&smoothed_raw);
        }

        let mut gains = [1.0; BINS];
        for i in 0..BINS {
            gains[i] = (1.0 / smoothed_raw[i].max(0.25)).clamp(0.35, 2.8);
        }

        let avg_rotation = if self.params.enable_drift_correction {
            (drift_deg.iter().sum::<f64>() / BINS as f64).clamp(-20.0, 20.0)
        } else {
            0.0
        };
        for d in &mut drift_deg {
            *d = (*d - avg_rotation).clamp(-15.0, 15.0);
        }

        let speed_comp = if self.params.enable_speed_comp
            && self.slow_lag_count > 3
            && self.fast_lag_count > 3
        {
            let slow_avg = self.slow_lag_sum / self.slow_lag_count as f64;
            let fast_avg = self.fast_lag_sum / self.fast_lag_count as f64;
            ((fast_avg - slow_avg) / lock_r * 0.45).clamp(-0.35, 0.75)
        } else {
            0.0
        };

        let jitter_ratio = self.micro_jitter_frames as f64 / self.sample_count.max(1) as f64;
        let jitter_score = (jitter_ratio * 100.0).clamp(0.0, 100.0);
        let smoothing = (jitter_ratio * 0.45).clamp(0.0, 0.45);
        let micro_deadzone = if jitter_score > 18.0 {
            ((jitter_score - 18.0) * 0.012).clamp(0.0, 1.2)
        } else {
            0.0
        };

        let mut zone_errors = [0.0; 9];
        let mut active_zones = Vec::new();
        for z in 0..9 {
            if self.zone_counts[z] > 0 {
                let err_pct = ((self.zone_err_sum[z] / self.zone_counts[z] as f64) / lock_r * 25.0)
                    .clamp(0.0, 100.0);
                zone_errors[z] = err_pct;
                active_zones.push(err_pct);
            }
        }
        let zone_consistency_pct = if active_zones.is_empty() {
            100.0
        } else {
            let mean_z = active_zones.iter().sum::<f64>() / active_zones.len() as f64;
            (100.0 - mean_z).clamp(0.0, 100.0)
        };

        let desc = if description.trim().is_empty() {
            format!(
                "Follow-the-dot ({}, {:.0}% lock, {:.0}% zone consistency).",
                self.params.path.label(),
                self.lock_accuracy_pct(),
                zone_consistency_pct
            )
        } else {
            description.trim().to_string()
        };

        SurfaceProfile {
            id: slugify(name),
            name: name.to_string(),
            description: desc,
            device_kind,
            global_gain: 1.0,
            rotation_deg: avg_rotation,
            polar: PolarGainCurve {
                gains,
                angle_offsets_deg: if self.params.enable_drift_correction {
                    drift_deg
                } else {
                    [0.0; BINS]
                },
            },
            smoothing_strength: smoothing,
            spike_clamp: 180.0,
            baseline_counts_per_ref: baseline_counts.max(100.0),
            measured_raw_bins: smoothed_raw,
            angle_snap_deg: 0.0,
            speed_compensation: speed_comp,
            micro_deadzone,
            zone_consistency_pct,
            jitter_score,
            zone_errors,
        }
    }
}

fn eval_path_pos(path: CalibrationPath, u: f32) -> (f32, f32) {
    let u = u.rem_euclid(1.0);
    let tau = std::f32::consts::TAU;
    match path {
        CalibrationPath::OrbitalLoop => {
            let a = u * tau - std::f32::consts::FRAC_PI_2;
            (0.64 * a.cos(), 0.64 * a.sin())
        }
        CalibrationPath::SpeedRamp => {
            let mod_u = u + 0.055 * (u * 4.0 * tau).sin() / tau;
            let a = mod_u * tau - std::f32::consts::FRAC_PI_2;
            (0.66 * a.cos(), 0.66 * a.sin())
        }
        CalibrationPath::MultiZoneGrid => {
            let x = 0.78 * (u * tau).sin();
            let y = 0.72 * (u * 2.0 * tau).sin();
            (x, y)
        }
        CalibrationPath::EightWayStar => {
            let seg = u * 8.0;
            let idx = (seg.floor() as usize).min(7);
            let local = seg.fract();
            let tri = if local < 0.5 {
                local * 2.0
            } else {
                (1.0 - local) * 2.0
            };
            let ang = (COMPASS_ANGLES_DEG[idx] as f32).to_radians();
            (0.76 * tri * ang.cos(), 0.76 * tri * ang.sin())
        }
    }
}

fn pos_to_zone(pos: (f32, f32)) -> usize {
    let zx = (((pos.0 + 0.85) / 1.7) * 3.0).floor().clamp(0.0, 2.0) as usize;
    let zy = (((pos.1 + 0.85) / 1.7) * 3.0).floor().clamp(0.0, 2.0) as usize;
    zy * 3 + zx
}

fn push_ring(trail: &mut Vec<(f32, f32)>, pt: (f32, f32)) {
    if trail.len() >= MAX_TRAIL_POINTS {
        trail.remove(0);
    }
    trail.push(pt);
}

fn angle_to_bin(angle_rad: f64) -> usize {
    let wrapped = (angle_rad + PI).rem_euclid(TAU);
    ((wrapped / TAU * BINS as f64).floor() as usize) % BINS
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
