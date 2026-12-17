use crate::math::{PolarGainCurve, BINS};
use crate::profile::{DeviceKind, SurfaceProfile};
use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

/// User-authored calibration path (smooth interpolated waypoints or point-to-point snaps).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CustomCalibrationPath {
    pub id: String,
    pub name: String,
    pub description: String,
    pub snap_mode: bool,
    pub loop_path: bool,
    pub waypoints: Vec<[f32; 2]>,
}

impl CustomCalibrationPath {
    pub fn example_zigzag() -> Self {
        Self {
            id: "custom-diagonal-zigzag".to_string(),
            name: "Diagonal Corner Sweep".to_string(),
            description:
                "Sweeps across top-left, bottom-right, top-right, and bottom-left corners."
                    .to_string(),
            snap_mode: false,
            loop_path: true,
            waypoints: vec![
                [-0.72, -0.68],
                [0.72, 0.68],
                [0.72, -0.68],
                [-0.72, 0.68],
                [0.0, 0.0],
            ],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalibrationPath {
    FullSuite,
    OrbitalLoop,
    PointToPointSnap,
    EightWayStar,
    MultiZoneGrid,
    SpeedRamp,
    Custom,
}

impl CalibrationPath {
    pub const ALL: [Self; 7] = [
        Self::FullSuite,
        Self::OrbitalLoop,
        Self::PointToPointSnap,
        Self::EightWayStar,
        Self::MultiZoneGrid,
        Self::SpeedRamp,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::FullSuite => "Full Suite (All)",
            Self::OrbitalLoop => "Orbital Spin",
            Self::PointToPointSnap => "Point Snap",
            Self::EightWayStar => "8-Way Star",
            Self::MultiZoneGrid => "Multi-Zone ∞",
            Self::SpeedRamp => "Speed Ramp",
            Self::Custom => "Custom Path",
        }
    }

    pub fn cue(self) -> &'static str {
        match self {
            Self::FullSuite => {
                "Comprehensive 5-stage suite: Spin, Point Snap, 8-Way Star, Multi-Zone ∞, and Speed Ramp."
            }
            Self::OrbitalLoop => "Spin smoothly around the circle to capture 360° directional gain.",
            Self::PointToPointSnap => {
                "Snap quickly onto each appearing target point (ISO 9241-411 reciprocal flicks)."
            }
            Self::EightWayStar => "Track out and back along all 8 cardinal & diagonal spokes.",
            Self::MultiZoneGrid => "Trace the figure-8 across every corner and center surface zone.",
            Self::SpeedRamp => "Track slow precision & fast sweep phases to measure speed drop-off.",
            Self::Custom => "Follow your custom waypoint path.",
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
    pub min_duration_secs: f32,
    pub target_lock_threshold_pct: f32,
    pub lock_radius_norm: f32,
    pub idle_pause_secs: f32,
    pub outlier_reject_sigma: f64,
    pub curve_smooth_passes: u8,
    pub enable_drift_correction: bool,
    pub enable_speed_comp: bool,
    #[serde(default)]
    pub custom_path: Option<CustomCalibrationPath>,
}

impl Default for CalibrationParams {
    fn default() -> Self {
        Self {
            path: CalibrationPath::FullSuite,
            arena_size: ArenaSize::Partial,
            target_speed: 1.0,
            laps: 2,
            min_duration_secs: 15.0,
            target_lock_threshold_pct: 70.0,
            lock_radius_norm: 0.19,
            idle_pause_secs: 1.4,
            outlier_reject_sigma: 2.5,
            curve_smooth_passes: 1,
            enable_drift_correction: true,
            enable_speed_comp: true,
            custom_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetPoint {
    pub pos: (f32, f32),
    pub vel: (f32, f32),
    pub speed_tier: f32,
    pub is_snap_target: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrackingStepOutcome {
    Running,
    PausedFalsePositive,
    Completed,
}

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

const SNAP_POINTS: [(f32, f32); 9] = [
    (0.0, 0.0),
    (-0.70, -0.62),
    (0.70, 0.62),
    (0.70, -0.62),
    (-0.70, 0.62),
    (0.0, -0.72),
    (0.0, 0.72),
    (-0.76, 0.0),
    (0.76, 0.0),
];

const MAX_TRAIL_POINTS: usize = 140;

#[derive(Debug, Clone, Copy)]
struct PendingFrame {
    bin: usize,
    lag: f64,
    drift: f64,
    zone: usize,
    dist: f64,
    speed_tier: f32,
}

#[derive(Debug, Clone)]
pub struct CalibrationSession {
    pub params: CalibrationParams,
    progress_val: f32,
    pub elapsed_valid_secs: f32,
    pub sample_count: usize,
    pub total_frames: usize,
    pub locked_frames: usize,
    pub is_locked: bool,
    pub discarded_false_positives: usize,
    pub false_positive_warning: Option<String>,
    pub target_trail: Vec<(f32, f32)>,
    pub cursor_trail: Vec<(f32, f32)>,
    last_cursor: Option<(f32, f32)>,
    idle_accum_secs: f32,
    offtrack_accum_secs: f32,
    pending_window: Vec<PendingFrame>,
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
            elapsed_valid_secs: 0.0,
            sample_count: 0,
            total_frames: 0,
            locked_frames: 0,
            is_locked: false,
            discarded_false_positives: 0,
            false_positive_warning: None,
            target_trail: Vec::with_capacity(MAX_TRAIL_POINTS),
            cursor_trail: Vec::with_capacity(MAX_TRAIL_POINTS),
            last_cursor: None,
            idle_accum_secs: 0.0,
            offtrack_accum_secs: 0.0,
            pending_window: Vec::with_capacity(64),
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

    pub fn clear_warning(&mut self) {
        self.false_positive_warning = None;
        self.idle_accum_secs = 0.0;
        self.offtrack_accum_secs = 0.0;
    }

    pub fn progress(&self) -> f32 {
        let time_prog = (self.elapsed_valid_secs / self.params.min_duration_secs.max(3.0)).min(1.0);
        let lock_prog =
            (self.lock_accuracy_pct() / self.params.target_lock_threshold_pct.max(10.0)).min(1.0);
        (0.65 * time_prog + 0.35 * lock_prog).clamp(0.0, 1.0)
    }

    pub fn time_progress(&self) -> f32 {
        (self.elapsed_valid_secs / self.params.min_duration_secs.max(3.0)).clamp(0.0, 1.0)
    }

    pub fn lock_threshold_met(&self) -> bool {
        self.total_frames >= 20 && self.lock_accuracy_pct() >= self.params.target_lock_threshold_pct
    }

    pub fn is_complete(&self) -> bool {
        self.elapsed_valid_secs >= self.params.min_duration_secs.max(3.0)
            && self.lock_threshold_met()
            && self.can_finish()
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

    /// Returns `(stage_title, stage_explanation, stage_index_1based, total_stages)`.
    pub fn stage_info(&self) -> (&'static str, &'static str, usize, usize) {
        if self.params.path == CalibrationPath::FullSuite {
            let u = self.progress_val.rem_euclid(1.0);
            let idx = ((u * 5.0).floor() as usize).min(4);
            match idx {
                0 => (
                    "Orbital Spin",
                    "Measuring 360° circular polar gain & directional grain.",
                    1,
                    5,
                ),
                1 => (
                    "Point-to-Point Snap",
                    "Measuring ballistic corner snaps & directional overshoot.",
                    2,
                    5,
                ),
                2 => (
                    "8-Way Star",
                    "Isolating exact X/Y, L/R, U/D ratios & sensor tilt.",
                    3,
                    5,
                ),
                3 => (
                    "Multi-Zone ∞",
                    "Testing left, center & right desk zones for uneven patches.",
                    4,
                    5,
                ),
                _ => (
                    "Speed Ramp",
                    "Comparing slow precision vs fast sweeps for velocity drop-off.",
                    5,
                    5,
                ),
            }
        } else {
            (self.params.path.label(), self.params.path.cue(), 1, 1)
        }
    }

    pub fn current_target(&self) -> TargetPoint {
        self.target_at(self.progress_val)
    }

    pub fn target_at(&self, progress: f32) -> TargetPoint {
        let laps = self.params.laps.max(1) as f32;
        let lap_u = (progress * laps).rem_euclid(1.0);

        let (sub_path, sub_u) = if self.params.path == CalibrationPath::FullSuite {
            let scaled = lap_u * 5.0;
            let stage = (scaled.floor() as usize).min(4);
            let local_u = scaled.fract();
            let sp = match stage {
                0 => CalibrationPath::OrbitalLoop,
                1 => CalibrationPath::PointToPointSnap,
                2 => CalibrationPath::EightWayStar,
                3 => CalibrationPath::MultiZoneGrid,
                _ => CalibrationPath::SpeedRamp,
            };
            (sp, local_u)
        } else {
            (self.params.path, lap_u)
        };

        let custom = self.params.custom_path.as_ref();
        let pos = eval_path_pos(sub_path, sub_u, custom);
        let is_snap = sub_path == CalibrationPath::PointToPointSnap
            || (sub_path == CalibrationPath::Custom
                && custom.map(|c| c.snap_mode).unwrap_or(false));

        let (vx, vy) = if is_snap {
            let prev_u = (sub_u - 0.12).rem_euclid(1.0);
            let prev = eval_path_pos(sub_path, prev_u, custom);
            ((pos.0 - prev.0) * 6.0, (pos.1 - prev.1) * 6.0)
        } else {
            let eps = 0.002_f32;
            let next = eval_path_pos(sub_path, (sub_u + eps).rem_euclid(1.0), custom);
            ((next.0 - pos.0) / eps, (next.1 - pos.1) / eps)
        };

        let speed_mag = (vx * vx + vy * vy).sqrt();
        let speed_tier = if sub_path == CalibrationPath::SpeedRamp {
            if (sub_u * 4.0) % 2.0 < 1.0 {
                0.65
            } else {
                1.45
            }
        } else if is_snap {
            1.35
        } else {
            (speed_mag / 4.2).clamp(0.5, 1.6)
        };

        TargetPoint {
            pos,
            vel: (vx, vy),
            speed_tier,
            is_snap_target: is_snap,
        }
    }

    pub fn sample_preview_path(&self, steps: usize) -> Vec<(f32, f32)> {
        let count = steps.max(16);
        let active_sub = if self.params.path == CalibrationPath::FullSuite {
            let u = (self.progress_val * self.params.laps.max(1) as f32).rem_euclid(1.0);
            match ((u * 5.0).floor() as usize).min(4) {
                0 => CalibrationPath::OrbitalLoop,
                1 => CalibrationPath::PointToPointSnap,
                2 => CalibrationPath::EightWayStar,
                3 => CalibrationPath::MultiZoneGrid,
                _ => CalibrationPath::SpeedRamp,
            }
        } else {
            self.params.path
        };
        let custom = self.params.custom_path.as_ref();
        (0..=count)
            .map(|i| eval_path_pos(active_sub, i as f32 / count as f32, custom))
            .collect()
    }

    /// Advances calibration while guarding against false positives (idle mouse or off-track jumps).
    pub fn step_tracking(
        &mut self,
        dt_sec: f32,
        cursor_norm: Option<(f32, f32)>,
        raw_dx: f64,
        raw_dy: f64,
    ) -> TrackingStepOutcome {
        let dt = dt_sec.clamp(0.0, 0.1);
        let base_cycle_secs = self.params.min_duration_secs.max(5.0);
        let speed_scale = self.params.target_speed.clamp(0.35, 2.5);

        let raw_mag = (raw_dx * raw_dx + raw_dy * raw_dy).sqrt();
        let cursor_move = match (cursor_norm, self.last_cursor) {
            (Some(c), Some(prev)) => ((c.0 - prev.0).powi(2) + (c.1 - prev.1).powi(2)).sqrt(),
            _ => 0.0,
        };
        self.last_cursor = cursor_norm;

        // False-positive guard #1: stationary mouse while calibrator is running.
        if raw_mag < 0.5 && cursor_move < 0.0015 {
            self.idle_accum_secs += dt;
            if self.idle_accum_secs >= self.params.idle_pause_secs.clamp(0.5, 5.0) {
                self.discarded_false_positives += self.pending_window.len().max(1);
                self.pending_window.clear();
                self.false_positive_warning = Some(
                    "Paused (False Positive Guard): Mouse appears stationary — idle window discarded so bad data is excluded. Press [Space] when ready."
                        .to_string(),
                );
                return TrackingStepOutcome::PausedFalsePositive;
            }
        } else {
            self.idle_accum_secs = 0.0;
        }

        self.progress_val += (dt * speed_scale) / base_cycle_secs;
        let target = self.current_target();
        push_ring(&mut self.target_trail, target.pos);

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

            let max_err = self.params.outlier_reject_sigma.clamp(1.2, 5.0)
                * self.params.lock_radius_norm as f64;

            // False-positive guard #2: cursor stayed far off-target persistently.
            if dist > max_err {
                self.is_locked = false;
                self.offtrack_accum_secs += dt;
                self.discarded_false_positives += 1;
                if self.offtrack_accum_secs >= 2.2 {
                    self.pending_window.clear();
                    self.false_positive_warning = Some(
                        "Paused (False Positive Guard): Cursor stayed far off-target — outlier samples discarded. Move onto the dot and press [Space]."
                            .to_string(),
                    );
                    return TrackingStepOutcome::PausedFalsePositive;
                }
                return TrackingStepOutcome::Running;
            }

            self.offtrack_accum_secs = 0.0;
            self.elapsed_valid_secs += dt;
            self.total_frames += 1;
            self.is_locked = dist <= self.params.lock_radius_norm as f64;
            if self.is_locked {
                self.locked_frames += 1;
            }

            let v_mag = ((target.vel.0 * target.vel.0 + target.vel.1 * target.vel.1) as f64).sqrt();
            if v_mag > 1e-4 {
                let tx = target.vel.0 as f64 / v_mag;
                let ty = target.vel.1 as f64 / v_mag;
                let nx = -ty;
                let ny = tx;

                let lag_along = err_x * tx + err_y * ty;
                let perp_drift = err_x * nx + err_y * ny;
                let bin = angle_to_bin(ty.atan2(tx));
                let zone = pos_to_zone(target.pos);

                self.pending_window.push(PendingFrame {
                    bin,
                    lag: lag_along,
                    drift: perp_drift,
                    zone,
                    dist,
                    speed_tier: target.speed_tier,
                });

                if self.pending_window.len() > 10 {
                    let committed = self.pending_window.remove(0);
                    self.commit_frame(committed);
                }
            }
        }

        if self.is_complete() {
            self.flush_pending();
            TrackingStepOutcome::Completed
        } else {
            TrackingStepOutcome::Running
        }
    }

    fn commit_frame(&mut self, f: PendingFrame) {
        self.bin_lag_sum[f.bin] += f.lag;
        self.bin_drift_sum[f.bin] += f.drift;
        self.bin_frame_counts[f.bin] += 1;
        self.zone_err_sum[f.zone] += f.dist;
        self.zone_counts[f.zone] += 1;
        if f.speed_tier < 0.9 {
            self.slow_lag_sum += f.lag;
            self.slow_lag_count += 1;
        } else if f.speed_tier >= 1.1 {
            self.fast_lag_sum += f.lag;
            self.fast_lag_count += 1;
        }
    }

    fn flush_pending(&mut self) {
        let frames = std::mem::take(&mut self.pending_window);
        for f in frames {
            self.commit_frame(f);
        }
    }

    pub fn finalize(
        &mut self,
        name: &str,
        description: &str,
        baseline_counts: f64,
        device_kind: DeviceKind,
    ) -> SurfaceProfile {
        self.flush_pending();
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
                "{} ({:.0}% lock, {:.0}% zone consistency, {:.1}s valid).",
                self.params.path.label(),
                self.lock_accuracy_pct(),
                zone_consistency_pct,
                self.elapsed_valid_secs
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

fn eval_path_pos(
    path: CalibrationPath,
    u: f32,
    custom: Option<&CustomCalibrationPath>,
) -> (f32, f32) {
    let u = u.rem_euclid(1.0);
    let tau = std::f32::consts::TAU;
    match path {
        CalibrationPath::FullSuite | CalibrationPath::OrbitalLoop => {
            let a = u * tau - std::f32::consts::FRAC_PI_2;
            (0.64 * a.cos(), 0.64 * a.sin())
        }
        CalibrationPath::PointToPointSnap => {
            let idx = ((u * SNAP_POINTS.len() as f32).floor() as usize).min(SNAP_POINTS.len() - 1);
            SNAP_POINTS[idx]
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
        CalibrationPath::Custom => {
            if let Some(cp) = custom.filter(|c| c.waypoints.len() >= 2) {
                let n = cp.waypoints.len();
                if cp.snap_mode {
                    let idx = ((u * n as f32).floor() as usize).min(n - 1);
                    let p = cp.waypoints[idx];
                    return (p[0].clamp(-0.85, 0.85), p[1].clamp(-0.85, 0.85));
                }
                let segs = if cp.loop_path { n } else { n - 1 };
                let scaled = u * segs as f32;
                let idx0 = (scaled.floor() as usize) % n;
                let idx1 = if cp.loop_path {
                    (idx0 + 1) % n
                } else {
                    (idx0 + 1).min(n - 1)
                };
                let t = scaled.fract();
                let a = cp.waypoints[idx0];
                let b = cp.waypoints[idx1];
                (
                    (a[0] + (b[0] - a[0]) * t).clamp(-0.85, 0.85),
                    (a[1] + (b[1] - a[1]) * t).clamp(-0.85, 0.85),
                )
            } else {
                let a = u * tau;
                (0.62 * a.cos(), 0.62 * a.sin())
            }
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
