use crate::kinematics::{KinematicEstimator, KinematicSample};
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
    pub fn empty_draft() -> Self {
        Self {
            id: "custom-path".to_string(),
            name: "My Custom Path".to_string(),
            description: "User-defined calibration path.".to_string(),
            snap_mode: false,
            loop_path: true,
            waypoints: Vec::new(),
        }
    }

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
                "5 user-paced stages: Orbital Spin, Point Snap, 8-Way Star, Multi-Zone ∞, and Speed Ramp."
            }
            Self::OrbitalLoop => {
                "User-paced circular glide — slows and waits automatically if you fall behind."
            }
            Self::PointToPointSnap => {
                "Reach-to-advance: move onto each highlighted target and hold briefly to lock it."
            }
            Self::EightWayStar => {
                "Reach-to-advance out and back across all 8 cardinal & diagonal spokes at your pace."
            }
            Self::MultiZoneGrid => {
                "User-paced figure-8 across left, center, and right surface zones."
            }
            Self::SpeedRamp => {
                "Slow precision lap followed by a brisk sweep lap to isolate speed drop-off."
            }
            Self::Custom => "Follow your custom waypoint path at your own pace.",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ArenaSize {
    Partial,
    FullScreen,
}

fn default_dwell_confirm_secs() -> f32 {
    0.16
}

fn default_countdown_secs() -> f32 {
    3.0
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
    #[serde(default = "default_dwell_confirm_secs")]
    pub dwell_confirm_secs: f32,
    #[serde(default = "default_countdown_secs")]
    pub countdown_secs: f32,
    #[serde(default)]
    pub custom_path: Option<CustomCalibrationPath>,
}

impl Default for CalibrationParams {
    fn default() -> Self {
        Self {
            path: CalibrationPath::FullSuite,
            arena_size: ArenaSize::Partial,
            target_speed: 1.0,
            laps: 1,
            min_duration_secs: 15.0,
            target_lock_threshold_pct: 70.0,
            lock_radius_norm: 0.20,
            idle_pause_secs: 3.0,
            outlier_reject_sigma: 2.5,
            curve_smooth_passes: 1,
            enable_drift_correction: true,
            enable_speed_comp: true,
            dwell_confirm_secs: default_dwell_confirm_secs(),
            countdown_secs: default_countdown_secs(),
            custom_path: None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalibrationPhase {
    Idle,
    Countdown,
    Recording,
    PausedFalsePositive,
    Completed,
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
    Countdown,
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
    pub phase: CalibrationPhase,
    pub countdown_remaining_secs: f32,
    stage_idx: usize,
    stage_u: f32,
    lap_idx: u8,
    waypoint_idx: usize,
    dwell_accum_secs: f32,
    pub dwell_progress: f32,
    pub waiting_for_cursor: bool,
    chord_start_pos: Option<(f32, f32)>,
    chord_raw_dx: f64,
    chord_raw_dy: f64,
    chord_perp_sum: f64,
    chord_perp_cnt: usize,
    chord_max_overshoot: f64,
    chord_had_correction: bool,
    stage_grace_secs: f32,
    kinematics: KinematicEstimator,
    pub last_kinematics: KinematicSample,
    pub submovement_count: usize,
    pub peak_jerk: f64,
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
            phase: CalibrationPhase::Idle,
            countdown_remaining_secs: 0.0,
            stage_idx: 0,
            stage_u: 0.0,
            lap_idx: 0,
            waypoint_idx: 0,
            dwell_accum_secs: 0.0,
            dwell_progress: 0.0,
            waiting_for_cursor: false,
            chord_start_pos: None,
            chord_raw_dx: 0.0,
            chord_raw_dy: 0.0,
            chord_perp_sum: 0.0,
            chord_perp_cnt: 0,
            chord_max_overshoot: 0.0,
            chord_had_correction: false,
            stage_grace_secs: 0.0,
            kinematics: KinematicEstimator::new(),
            last_kinematics: KinematicSample::default(),
            submovement_count: 0,
            peak_jerk: 0.0,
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

    /// Starts or resumes calibration after the configured 3-2-1 countdown.
    pub fn start_with_countdown(&mut self) {
        self.clear_warning();
        self.waiting_for_cursor = false;
        self.kinematics.reset();
        let cd = self.params.countdown_secs.clamp(0.0, 5.0);
        if cd > 0.05 {
            self.phase = CalibrationPhase::Countdown;
            self.countdown_remaining_secs = cd;
        } else {
            self.countdown_remaining_secs = 0.0;
            self.phase = CalibrationPhase::Recording;
            self.stage_grace_secs = 0.35;
            if self.chord_start_pos.is_none() {
                self.chord_start_pos = Some(self.current_target().pos);
            }
        }
    }

    pub fn pause(&mut self) {
        self.phase = CalibrationPhase::Idle;
        self.countdown_remaining_secs = 0.0;
        self.waiting_for_cursor = false;
    }

    pub fn is_active(&self) -> bool {
        matches!(
            self.phase,
            CalibrationPhase::Countdown | CalibrationPhase::Recording
        )
    }

    fn total_stages(&self) -> usize {
        if self.params.path == CalibrationPath::FullSuite {
            5
        } else {
            1
        }
    }

    pub fn active_sub_path(&self) -> CalibrationPath {
        if self.params.path == CalibrationPath::FullSuite {
            match self.stage_idx.min(4) {
                0 => CalibrationPath::OrbitalLoop,
                1 => CalibrationPath::PointToPointSnap,
                2 => CalibrationPath::EightWayStar,
                3 => CalibrationPath::MultiZoneGrid,
                _ => CalibrationPath::SpeedRamp,
            }
        } else {
            self.params.path
        }
    }

    pub fn is_discrete_stage(&self) -> bool {
        is_path_discrete(self.active_sub_path(), self.params.custom_path.as_ref())
    }

    pub fn discrete_target_progress(&self) -> Option<(usize, usize)> {
        if !self.is_discrete_stage() {
            return None;
        }
        let wps = stage_waypoints(self.active_sub_path(), self.params.custom_path.as_ref());
        Some(((self.waypoint_idx + 1).min(wps.len()), wps.len().max(1)))
    }

    /// True geometric completion across all stages & laps (`0.0..=1.0`).
    pub fn progress(&self) -> f32 {
        if self.phase == CalibrationPhase::Completed {
            return 1.0;
        }
        let laps = self.params.laps.max(1) as f32;
        let stages = self.total_stages() as f32;
        let stage_prog = if self.is_discrete_stage() {
            let wps = stage_waypoints(self.active_sub_path(), self.params.custom_path.as_ref());
            (self.waypoint_idx as f32 + self.dwell_progress * 0.5) / wps.len().max(1) as f32
        } else {
            self.stage_u.clamp(0.0, 1.0)
        };
        let lap_prog = (self.stage_idx as f32 + stage_prog) / stages;
        ((self.lap_idx as f32 + lap_prog) / laps).clamp(0.0, 1.0)
    }

    pub fn time_progress(&self) -> f32 {
        self.progress()
    }

    pub fn lock_threshold_met(&self) -> bool {
        self.total_frames >= 12 && self.lock_accuracy_pct() >= self.params.target_lock_threshold_pct
    }

    pub fn is_complete(&self) -> bool {
        self.phase == CalibrationPhase::Completed
    }

    pub fn can_finish(&self) -> bool {
        let covered = self.bin_frame_counts.iter().filter(|&&c| c >= 1).count()
            + self.bin_raw_counts.iter().filter(|&&c| c >= 1).count();
        self.is_complete() || self.total_frames >= 25 || (self.sample_count >= 25 && covered >= 4)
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
            let i = self.stage_idx.min(4);
            match i {
                0 => (
                    "Orbital Spin",
                    "Glide smoothly with the dot (it waits if you fall behind).",
                    1,
                    5,
                ),
                1 => (
                    "Point-to-Point Snap",
                    "Reach each target dot & hold briefly to advance.",
                    2,
                    5,
                ),
                2 => (
                    "8-Way Star",
                    "Snap & dwell out and back across all 8 directions.",
                    3,
                    5,
                ),
                3 => (
                    "Multi-Zone ∞",
                    "Trace the figure-8 across left, center & right desk zones.",
                    4,
                    5,
                ),
                _ => (
                    "Speed Ramp",
                    "Calm precision lap, then brisk sweep lap (waits on you).",
                    5,
                    5,
                ),
            }
        } else {
            (self.params.path.label(), self.params.path.cue(), 1, 1)
        }
    }

    pub fn current_target(&self) -> TargetPoint {
        let sub_path = self.active_sub_path();
        let custom = self.params.custom_path.as_ref();

        if is_path_discrete(sub_path, custom) {
            let wps = stage_waypoints(sub_path, custom);
            let idx = self.waypoint_idx.min(wps.len().saturating_sub(1));
            let pos = wps[idx];
            let prev =
                self.chord_start_pos
                    .unwrap_or_else(|| if idx > 0 { wps[idx - 1] } else { pos });
            return TargetPoint {
                pos,
                vel: ((pos.0 - prev.0) * 2.5, (pos.1 - prev.1) * 2.5),
                speed_tier: 1.35,
                is_snap_target: true,
            };
        }

        eval_continuous_target(sub_path, self.stage_u, custom)
    }

    pub fn target_at(&self, progress: f32) -> TargetPoint {
        let laps = self.params.laps.max(1) as f32;
        let lap_u = (progress * laps).rem_euclid(1.0);
        let (sub_path, sub_u) = if self.params.path == CalibrationPath::FullSuite {
            let scaled = lap_u * 5.0;
            let stage = (scaled.floor() as usize).min(4);
            let sp = match stage {
                0 => CalibrationPath::OrbitalLoop,
                1 => CalibrationPath::PointToPointSnap,
                2 => CalibrationPath::EightWayStar,
                3 => CalibrationPath::MultiZoneGrid,
                _ => CalibrationPath::SpeedRamp,
            };
            (sp, scaled.fract())
        } else {
            (self.params.path, lap_u)
        };

        let custom = self.params.custom_path.as_ref();
        if is_path_discrete(sub_path, custom) {
            let wps = stage_waypoints(sub_path, custom);
            let idx = ((sub_u * wps.len() as f32).floor() as usize).min(wps.len() - 1);
            let prev = wps[idx.saturating_sub(1)];
            let pos = wps[idx];
            return TargetPoint {
                pos,
                vel: ((pos.0 - prev.0) * 2.5, (pos.1 - prev.1) * 2.5),
                speed_tier: 1.35,
                is_snap_target: true,
            };
        }
        eval_continuous_target(sub_path, sub_u, custom)
    }

    pub fn sample_preview_path(&self, steps: usize) -> Vec<(f32, f32)> {
        let count = steps.max(16);
        let active_sub = self.active_sub_path();
        let custom = self.params.custom_path.as_ref();
        if is_path_discrete(active_sub, custom) {
            return stage_waypoints(active_sub, custom);
        }
        (0..=count)
            .map(|i| eval_continuous_pos(active_sub, i as f32 / count as f32, custom))
            .collect()
    }

    /// Advances user-paced calibration while guarding against false positives.
    pub fn step_tracking(
        &mut self,
        dt_sec: f32,
        cursor_norm: Option<(f32, f32)>,
        raw_dx: f64,
        raw_dy: f64,
    ) -> TrackingStepOutcome {
        let dt = dt_sec.clamp(0.0, 0.1);

        if self.phase == CalibrationPhase::Idle {
            self.start_with_countdown();
        }
        if self.phase == CalibrationPhase::Completed {
            return TrackingStepOutcome::Completed;
        }
        if self.phase == CalibrationPhase::PausedFalsePositive {
            return TrackingStepOutcome::PausedFalsePositive;
        }

        let raw_mag = (raw_dx * raw_dx + raw_dy * raw_dy).sqrt();
        let cursor_move = match (cursor_norm, self.last_cursor) {
            (Some(c), Some(prev)) => ((c.0 - prev.0).powi(2) + (c.1 - prev.1).powi(2)).sqrt(),
            _ => 0.0,
        };
        self.last_cursor = cursor_norm;

        // Calm 3-2-1 countdown before collecting any data or tripping false-positive guards.
        if self.phase == CalibrationPhase::Countdown {
            self.countdown_remaining_secs = (self.countdown_remaining_secs - dt).max(0.0);
            if self.countdown_remaining_secs <= 0.0 {
                self.phase = CalibrationPhase::Recording;
                self.stage_grace_secs = 0.35;
                self.chord_start_pos = Some(self.current_target().pos);
                self.idle_accum_secs = 0.0;
                self.offtrack_accum_secs = 0.0;
            } else {
                return TrackingStepOutcome::Countdown;
            }
        }

        if self.stage_grace_secs > 0.0 {
            self.stage_grace_secs = (self.stage_grace_secs - dt).max(0.0);
        }

        // False-positive guard #1: stationary mouse while recording.
        if raw_mag < 0.5 && cursor_move < 0.0012 && self.stage_grace_secs <= 0.0 {
            self.idle_accum_secs += dt;
            if self.idle_accum_secs >= self.params.idle_pause_secs.clamp(0.8, 8.0) {
                self.discarded_false_positives += self.pending_window.len().max(1);
                self.pending_window.clear();
                self.phase = CalibrationPhase::PausedFalsePositive;
                self.waiting_for_cursor = false;
                self.false_positive_warning = Some(
                    "Paused (False Positive Guard): Mouse appears stationary — idle window discarded. Press [Space] when ready."
                        .to_string(),
                );
                return TrackingStepOutcome::PausedFalsePositive;
            }
        } else {
            self.idle_accum_secs = 0.0;
        }

        if raw_mag >= 1.2 {
            self.sample_count += 1;
            let raw_bin = angle_to_bin(raw_dy.atan2(raw_dx));
            self.bin_raw_mag_sum[raw_bin] += raw_mag;
            self.bin_raw_counts[raw_bin] += 1;
            // Distinguish resting/low-speed sensor chatter from smooth intentional slow motion.
            if raw_mag < 3.0 && self.last_kinematics.speed < 0.12 {
                self.micro_jitter_frames += 1;
            }
        }

        if self.is_discrete_stage() {
            self.step_discrete_target(dt, cursor_norm, raw_dx, raw_dy);
        } else {
            let outcome = self.step_continuous_rubber_band(dt, cursor_norm, raw_mag);
            if let Some(pause_outcome) = outcome {
                return pause_outcome;
            }
        }

        if self.phase == CalibrationPhase::Completed {
            self.flush_pending();
            TrackingStepOutcome::Completed
        } else {
            TrackingStepOutcome::Running
        }
    }

    fn step_discrete_target(
        &mut self,
        dt: f32,
        cursor_norm: Option<(f32, f32)>,
        raw_dx: f64,
        raw_dy: f64,
    ) {
        self.waiting_for_cursor = false;
        let target = self.current_target();
        push_ring(&mut self.target_trail, target.pos);

        let Some((cx, cy)) = cursor_norm else {
            self.is_locked = false;
            return;
        };
        push_ring(&mut self.cursor_trail, (cx, cy));
        let kin = self.kinematics.push(cx as f64, cy as f64, dt as f64);
        self.last_kinematics = kin;
        self.peak_jerk = self.peak_jerk.max(kin.jerk_mag);
        if kin.is_submovement_peak && self.stage_grace_secs <= 0.0 {
            self.submovement_count += 1;
            self.chord_had_correction = true;
        }

        let err_x = (target.pos.0 - cx) as f64;
        let err_y = (target.pos.1 - cy) as f64;
        let dist = (err_x * err_x + err_y * err_y).sqrt();
        let lock_r = (self.params.lock_radius_norm as f64).max(0.06);

        self.chord_raw_dx += raw_dx;
        self.chord_raw_dy += raw_dy;

        if let Some(start) = self.chord_start_pos {
            let dx = (target.pos.0 - start.0) as f64;
            let dy = (target.pos.1 - start.1) as f64;
            let chord_len = (dx * dx + dy * dy).sqrt();
            if chord_len > 0.08 {
                let tx = dx / chord_len;
                let ty = dy / chord_len;
                let nx = -ty;
                let ny = tx;
                let rel_x = cx as f64 - start.0 as f64;
                let rel_y = cy as f64 - start.1 as f64;
                let along = rel_x * tx + rel_y * ty;
                let perp = rel_x * nx + rel_y * ny;
                self.chord_perp_sum += perp;
                self.chord_perp_cnt += 1;
                let over = (along - chord_len).max(0.0);
                if over > 0.03 {
                    self.chord_max_overshoot = self.chord_max_overshoot.max(over);
                }
                if along > chord_len - lock_r && dist > lock_r {
                    self.chord_had_correction = true;
                }
            }
        }

        self.elapsed_valid_secs += dt;
        self.total_frames += 1;
        self.is_locked = dist <= lock_r;
        if self.is_locked {
            self.locked_frames += 1;
            self.dwell_accum_secs += dt;
        } else {
            self.dwell_accum_secs = (self.dwell_accum_secs - dt * 1.5).max(0.0);
        }

        let dwell_req = self.params.dwell_confirm_secs.clamp(0.04, 0.6);
        self.dwell_progress = (self.dwell_accum_secs / dwell_req).clamp(0.0, 1.0);

        if self.dwell_accum_secs >= dwell_req {
            self.commit_discrete_chord(target.pos, lock_r);
            self.dwell_accum_secs = 0.0;
            self.dwell_progress = 0.0;
            self.chord_start_pos = Some(target.pos);
            self.chord_raw_dx = 0.0;
            self.chord_raw_dy = 0.0;
            self.chord_perp_sum = 0.0;
            self.chord_perp_cnt = 0;
            self.chord_max_overshoot = 0.0;
            self.chord_had_correction = false;
            self.stage_grace_secs = 0.25;

            let wps = stage_waypoints(self.active_sub_path(), self.params.custom_path.as_ref());
            self.waypoint_idx += 1;
            if self.waypoint_idx >= wps.len() {
                self.advance_stage_or_lap();
            }
        }
    }

    fn commit_discrete_chord(&mut self, end_pos: (f32, f32), lock_r: f64) {
        let Some(start) = self.chord_start_pos else {
            return;
        };
        let dx = (end_pos.0 - start.0) as f64;
        let dy = (end_pos.1 - start.1) as f64;
        let chord_len = (dx * dx + dy * dy).sqrt();
        if chord_len <= 0.08 {
            return;
        }
        let bin = angle_to_bin(dy.atan2(dx));
        let mean_perp = if self.chord_perp_cnt > 0 {
            self.chord_perp_sum / self.chord_perp_cnt as f64
        } else {
            0.0
        };
        // Negative lag indicates overshoot (surface felt too fast/slick); slight positive lag
        // indicates sluggishness if multiple corrective undershoots occurred without overshoot.
        let lag = if self.chord_max_overshoot > 0.02 {
            -self.chord_max_overshoot.min(lock_r * 1.4)
        } else if self.chord_had_correction {
            lock_r * 0.28
        } else {
            0.0
        };
        let drift = if self.params.enable_drift_correction {
            -mean_perp
        } else {
            0.0
        };
        let zone = pos_to_zone(end_pos);
        self.commit_frame(PendingFrame {
            bin,
            lag,
            drift,
            zone,
            dist: (self.chord_max_overshoot + mean_perp.abs()).min(lock_r * 2.0),
            speed_tier: 1.35,
        });
    }

    fn step_continuous_rubber_band(
        &mut self,
        dt: f32,
        cursor_norm: Option<(f32, f32)>,
        raw_mag: f64,
    ) -> Option<TrackingStepOutcome> {
        let sub_path = self.active_sub_path();
        let custom = self.params.custom_path.as_ref();
        let target = eval_continuous_target(sub_path, self.stage_u, custom);
        push_ring(&mut self.target_trail, target.pos);

        let lock_r = (self.params.lock_radius_norm as f64).max(0.08);
        let tether_r = lock_r * 1.45;
        let max_err = self.params.outlier_reject_sigma.clamp(1.2, 5.0) * lock_r;

        let mut pace_factor = 0.0_f32;
        if let Some((cx, cy)) = cursor_norm {
            push_ring(&mut self.cursor_trail, (cx, cy));
            let kin = self.kinematics.push(cx as f64, cy as f64, dt as f64);
            self.last_kinematics = kin;
            self.peak_jerk = self.peak_jerk.max(kin.jerk_mag);
            if kin.is_submovement_peak && self.stage_grace_secs <= 0.0 {
                self.submovement_count += 1;
            }
            let err_x = (target.pos.0 - cx) as f64;
            let err_y = (target.pos.1 - cy) as f64;
            let dist = (err_x * err_x + err_y * err_y).sqrt();

            // False-positive guard #2: user is actively moving far off-target for an extended time.
            if dist > max_err && raw_mag >= 1.0 && self.stage_grace_secs <= 0.0 {
                self.is_locked = false;
                self.waiting_for_cursor = true;
                self.offtrack_accum_secs += dt;
                self.discarded_false_positives += 1;
                if self.offtrack_accum_secs >= 3.5 {
                    self.pending_window.clear();
                    self.phase = CalibrationPhase::PausedFalsePositive;
                    self.waiting_for_cursor = false;
                    self.false_positive_warning = Some(
                        "Paused (False Positive Guard): Cursor stayed far off-target — outlier samples discarded. Move onto the dot and press [Space]."
                            .to_string(),
                    );
                    return Some(TrackingStepOutcome::PausedFalsePositive);
                }
                return None;
            }

            self.offtrack_accum_secs = 0.0;

            let v_mag = ((target.vel.0 * target.vel.0 + target.vel.1 * target.vel.1) as f64).sqrt();
            let (tx, ty) = if v_mag > 1e-4 {
                (target.vel.0 as f64 / v_mag, target.vel.1 as f64 / v_mag)
            } else {
                (1.0, 0.0)
            };
            let lead_along = -(err_x * tx + err_y * ty);

            if dist >= tether_r {
                self.waiting_for_cursor = true;
                pace_factor = 0.0;
            } else {
                self.waiting_for_cursor = false;
                if dist <= lock_r * 0.65 {
                    let lead_boost = (lead_along / lock_r).clamp(0.0, 0.45) as f32;
                    pace_factor = 1.12 + lead_boost;
                } else {
                    let span = (tether_r - lock_r * 0.65).max(0.01);
                    let frac = ((dist - lock_r * 0.65) / span).clamp(0.0, 1.0) as f32;
                    pace_factor = 1.0 - frac * 0.88;
                }
            }

            self.is_locked = dist <= lock_r;
            if pace_factor > 0.1 || self.is_locked {
                self.elapsed_valid_secs += dt;
                self.total_frames += 1;
                if self.is_locked {
                    self.locked_frames += 1;
                }
            }

            if pace_factor > 0.1 && self.stage_grace_secs <= 0.0 && v_mag > 1e-4 {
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
        } else {
            self.is_locked = false;
            self.waiting_for_cursor = true;
        }

        let stage_mult = match sub_path {
            CalibrationPath::SpeedRamp => {
                if self.stage_u < 0.5 {
                    0.68
                } else {
                    1.38
                }
            }
            CalibrationPath::MultiZoneGrid => 1.05,
            _ => 1.0,
        };
        let speed_scale = self.params.target_speed.clamp(0.35, 2.0);
        let base_screen_speed = 0.44 * speed_scale * stage_mult;
        let path_v = ((target.vel.0 * target.vel.0 + target.vel.1 * target.vel.1).sqrt()).max(0.35);

        self.stage_u += (base_screen_speed * pace_factor * dt) / path_v;
        if self.stage_u >= 1.0 {
            self.advance_stage_or_lap();
        }
        None
    }

    fn advance_stage_or_lap(&mut self) {
        self.stage_u = 0.0;
        self.kinematics.reset();
        self.waypoint_idx = 0;
        self.dwell_accum_secs = 0.0;
        self.dwell_progress = 0.0;
        self.waiting_for_cursor = false;
        self.stage_grace_secs = 0.35;

        let stages = self.total_stages();
        if self.stage_idx + 1 < stages {
            self.stage_idx += 1;
            self.chord_start_pos = Some(self.current_target().pos);
            return;
        }

        self.stage_idx = 0;
        self.lap_idx += 1;
        if self.lap_idx >= self.params.laps.max(1) {
            self.phase = CalibrationPhase::Completed;
            self.flush_pending();
        } else {
            self.chord_start_pos = Some(self.current_target().pos);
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

fn is_path_discrete(path: CalibrationPath, custom: Option<&CustomCalibrationPath>) -> bool {
    match path {
        CalibrationPath::PointToPointSnap | CalibrationPath::EightWayStar => true,
        CalibrationPath::Custom => custom
            .filter(|c| c.waypoints.len() >= 2)
            .map(|c| c.snap_mode)
            .unwrap_or(false),
        _ => false,
    }
}

fn stage_waypoints(
    path: CalibrationPath,
    custom: Option<&CustomCalibrationPath>,
) -> Vec<(f32, f32)> {
    match path {
        CalibrationPath::PointToPointSnap => SNAP_POINTS.to_vec(),
        CalibrationPath::EightWayStar => {
            let mut pts = Vec::with_capacity(17);
            for ang_deg in COMPASS_ANGLES_DEG {
                let ang = (ang_deg as f32).to_radians();
                pts.push((0.0, 0.0));
                pts.push((0.74 * ang.cos(), 0.74 * ang.sin()));
            }
            pts.push((0.0, 0.0));
            pts
        }
        CalibrationPath::Custom => {
            if let Some(cp) = custom.filter(|c| c.waypoints.len() >= 2) {
                cp.waypoints
                    .iter()
                    .map(|p| (p[0].clamp(-0.85, 0.85), p[1].clamp(-0.85, 0.85)))
                    .collect()
            } else {
                SNAP_POINTS.to_vec()
            }
        }
        _ => SNAP_POINTS.to_vec(),
    }
}

fn eval_continuous_target(
    sub_path: CalibrationPath,
    sub_u: f32,
    custom: Option<&CustomCalibrationPath>,
) -> TargetPoint {
    let pos = eval_continuous_pos(sub_path, sub_u, custom);
    let eps = 0.002_f32;
    let next = eval_continuous_pos(sub_path, (sub_u + eps).rem_euclid(1.0), custom);
    let vx = (next.0 - pos.0) / eps;
    let vy = (next.1 - pos.1) / eps;
    let speed_mag = (vx * vx + vy * vy).sqrt();

    let speed_tier = if sub_path == CalibrationPath::SpeedRamp {
        if sub_u.rem_euclid(1.0) < 0.5 {
            0.65
        } else {
            1.40
        }
    } else {
        (speed_mag / 4.2).clamp(0.5, 1.5)
    };

    TargetPoint {
        pos,
        vel: (vx, vy),
        speed_tier,
        is_snap_target: false,
    }
}

fn eval_continuous_pos(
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
        CalibrationPath::SpeedRamp => {
            let a = u * 2.0 * tau - std::f32::consts::FRAC_PI_2;
            (0.64 * a.cos(), 0.64 * a.sin())
        }
        CalibrationPath::MultiZoneGrid => {
            let x = 0.78 * (u * tau).sin();
            let y = 0.72 * (u * 2.0 * tau).sin();
            (x, y)
        }
        CalibrationPath::Custom => {
            if let Some(cp) = custom.filter(|c| c.waypoints.len() >= 2) {
                let n = cp.waypoints.len();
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
        CalibrationPath::PointToPointSnap | CalibrationPath::EightWayStar => {
            let wps = stage_waypoints(path, custom);
            let n = wps.len().max(1);
            let idx = ((u * n as f32).floor() as usize).min(n - 1);
            wps[idx]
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
