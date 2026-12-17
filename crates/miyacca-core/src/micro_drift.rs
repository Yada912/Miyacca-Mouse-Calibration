use crate::profile::SurfaceProfile;
use serde::{Deserialize, Serialize};

/// Bounded ephemeral runtime surface correction computed passively from live usage.
/// Never overwrites saved `SurfaceProfile` entries.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct MicroDriftOffset {
    pub yx_mult: f64,
    pub lr_mult: f64,
    pub ud_mult: f64,
    pub rotation_nudge_deg: f64,
    pub confidence: f32,
    pub strokes_observed: usize,
}

impl Default for MicroDriftOffset {
    fn default() -> Self {
        Self {
            yx_mult: 1.0,
            lr_mult: 1.0,
            ud_mult: 1.0,
            rotation_nudge_deg: 0.0,
            confidence: 0.0,
            strokes_observed: 0,
        }
    }
}

impl MicroDriftOffset {
    pub fn is_neutral(self) -> bool {
        (self.yx_mult - 1.0).abs() < 0.004
            && (self.lr_mult - 1.0).abs() < 0.004
            && (self.ud_mult - 1.0).abs() < 0.004
            && self.rotation_nudge_deg.abs() < 0.15
    }

    pub fn summary(self) -> String {
        if self.strokes_observed < 4 {
            return format!("Sampling ({}/4 strokes)", self.strokes_observed);
        }
        if self.is_neutral() {
            return format!("Settled ({} strokes)", self.strokes_observed);
        }
        format!(
            "Y/X {:+.1}% · L/R {:+.1}% · Rot {:+.1}°",
            (self.yx_mult - 1.0) * 100.0,
            (self.lr_mult - 1.0) * 100.0,
            self.rotation_nudge_deg
        )
    }

    /// Produces a temporary cloned profile with bounded micro-drift trim layered at runtime.
    pub fn apply_ephemeral(self, base: &SurfaceProfile) -> SurfaceProfile {
        if self.is_neutral() {
            return base.clone();
        }
        let mut out = base.clone();
        out.apply_cardinal_trim(self.yx_mult, self.lr_mult, self.ud_mult);
        out.rotation_deg = (out.rotation_deg + self.rotation_nudge_deg).clamp(-25.0, 25.0);
        out.name = format!("{} [Micro-Drift]", base.name);
        out
    }
}

/// Passively segments natural raw-input strokes to spot gradual surface drift
/// (for example switching desks or moving across an uneven wood/cloth region)
/// and nudge runtime gains softly without altering saved disk profiles.
#[derive(Debug, Clone)]
pub struct PassiveMicroDriftTracker {
    stroke_dx: f64,
    stroke_dy: f64,
    stroke_dist: f64,
    last_vec: Option<(f64, f64)>,
    strokes: usize,

    base_x_speed: f64,
    base_y_speed: f64,
    base_l_speed: f64,
    base_r_speed: f64,
    base_u_speed: f64,
    base_d_speed: f64,
    base_x_cnt: usize,
    base_y_cnt: usize,

    roll_x_speed: f64,
    roll_y_speed: f64,
    roll_l_speed: f64,
    roll_r_speed: f64,
    roll_u_speed: f64,
    roll_d_speed: f64,
    roll_rot_bias_deg: f64,

    offset: MicroDriftOffset,
    last_emitted: MicroDriftOffset,
}

impl Default for PassiveMicroDriftTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl PassiveMicroDriftTracker {
    pub fn new() -> Self {
        Self {
            stroke_dx: 0.0,
            stroke_dy: 0.0,
            stroke_dist: 0.0,
            last_vec: None,
            strokes: 0,
            base_x_speed: 0.0,
            base_y_speed: 0.0,
            base_l_speed: 0.0,
            base_r_speed: 0.0,
            base_u_speed: 0.0,
            base_d_speed: 0.0,
            base_x_cnt: 0,
            base_y_cnt: 0,
            roll_x_speed: 0.0,
            roll_y_speed: 0.0,
            roll_l_speed: 0.0,
            roll_r_speed: 0.0,
            roll_u_speed: 0.0,
            roll_d_speed: 0.0,
            roll_rot_bias_deg: 0.0,
            offset: MicroDriftOffset::default(),
            last_emitted: MicroDriftOffset::default(),
        }
    }

    pub fn reset(&mut self) {
        *self = Self::new();
    }

    pub fn offset(&self) -> MicroDriftOffset {
        self.offset
    }

    /// Feeds one read-only raw count delta `(dx, dy, dt_ms)`.
    /// Returns `true` only when the bounded offset changed noticeably enough to push.
    pub fn observe(&mut self, dx: f64, dy: f64, dt_ms: f64) -> bool {
        let mag = (dx * dx + dy * dy).sqrt();
        if mag < 0.5 || mag > 1200.0 {
            if dt_ms > 90.0 {
                return self.finish_stroke();
            }
            return false;
        }

        let mut reversed = false;
        if let Some((px, py)) = self.last_vec {
            let dot = px * dx + py * dy;
            if dot < -0.35 * ((px * px + py * py) * (dx * dx + dy * dy)).sqrt() {
                reversed = true;
            }
        }

        let mut changed = false;
        if dt_ms > 90.0 || reversed {
            changed = self.finish_stroke();
        }

        self.stroke_dx += dx;
        self.stroke_dy += dy;
        self.stroke_dist += mag;
        self.last_vec = Some((dx, dy));
        changed
    }

    fn finish_stroke(&mut self) -> bool {
        let dist = self.stroke_dist;
        let dx = self.stroke_dx;
        let dy = self.stroke_dy;
        self.stroke_dx = 0.0;
        self.stroke_dy = 0.0;
        self.stroke_dist = 0.0;
        self.last_vec = None;

        if !(35.0..=6000.0).contains(&dist) {
            return false;
        }

        self.strokes += 1;
        let ax = dx.abs();
        let ay = dy.abs();
        let is_horiz = ax > ay * 2.2;
        let is_vert = ay > ax * 2.2;
        let roll_alpha = 0.12;

        if is_horiz {
            if self.base_x_cnt < 5 {
                self.base_x_cnt += 1;
                init_ema(&mut self.base_x_speed, dist, 0.35);
                init_ema(&mut self.roll_x_speed, dist, 1.0);
                if dx < 0.0 {
                    init_ema(&mut self.base_l_speed, dist, 0.35);
                    init_ema(&mut self.roll_l_speed, dist, 1.0);
                } else {
                    init_ema(&mut self.base_r_speed, dist, 0.35);
                    init_ema(&mut self.roll_r_speed, dist, 1.0);
                }
            } else {
                init_ema(&mut self.roll_x_speed, dist, roll_alpha);
                if dx < 0.0 {
                    if self.base_l_speed == 0.0 {
                        self.base_l_speed = dist;
                    }
                    init_ema(&mut self.roll_l_speed, dist, roll_alpha);
                } else {
                    if self.base_r_speed == 0.0 {
                        self.base_r_speed = dist;
                    }
                    init_ema(&mut self.roll_r_speed, dist, roll_alpha);
                }
                let skew_deg = (dy / dx.abs().max(1.0)).atan().to_degrees() * dx.signum();
                if skew_deg.abs() <= 14.0 {
                    self.roll_rot_bias_deg = ema(self.roll_rot_bias_deg, -skew_deg, 0.08);
                }
            }
        } else if is_vert {
            if self.base_y_cnt < 5 {
                self.base_y_cnt += 1;
                init_ema(&mut self.base_y_speed, dist, 0.35);
                init_ema(&mut self.roll_y_speed, dist, 1.0);
                if dy < 0.0 {
                    init_ema(&mut self.base_u_speed, dist, 0.35);
                    init_ema(&mut self.roll_u_speed, dist, 1.0);
                } else {
                    init_ema(&mut self.base_d_speed, dist, 0.35);
                    init_ema(&mut self.roll_d_speed, dist, 1.0);
                }
            } else {
                init_ema(&mut self.roll_y_speed, dist, roll_alpha);
                if dy < 0.0 {
                    if self.base_u_speed == 0.0 {
                        self.base_u_speed = dist;
                    }
                    init_ema(&mut self.roll_u_speed, dist, roll_alpha);
                } else {
                    if self.base_d_speed == 0.0 {
                        self.base_d_speed = dist;
                    }
                    init_ema(&mut self.roll_d_speed, dist, roll_alpha);
                }
                let skew_deg = (dx / dy.abs().max(1.0)).atan().to_degrees() * (-dy.signum());
                if skew_deg.abs() <= 14.0 {
                    self.roll_rot_bias_deg = ema(self.roll_rot_bias_deg, skew_deg, 0.08);
                }
            }
        }

        if self.base_x_cnt < 4 || self.base_y_cnt < 4 {
            self.offset.strokes_observed = self.strokes;
            self.offset.confidence = (self.strokes as f32 / 24.0).clamp(0.0, 0.45);
            return false;
        }

        let base_yx = (self.base_y_speed / self.base_x_speed.max(1.0)).clamp(0.5, 2.0);
        let roll_yx = (self.roll_y_speed / self.roll_x_speed.max(1.0)).clamp(0.5, 2.0);
        let yx_raw = 1.0 + (base_yx / roll_yx - 1.0) * 0.35;

        let lr_raw = if self.base_l_speed > 0.0
            && self.base_r_speed > 0.0
            && self.roll_l_speed > 0.0
            && self.roll_r_speed > 0.0
        {
            let base_lr = (self.base_l_speed / self.base_r_speed).clamp(0.5, 2.0);
            let roll_lr = (self.roll_l_speed / self.roll_r_speed).clamp(0.5, 2.0);
            1.0 + (base_lr / roll_lr - 1.0) * 0.30
        } else {
            1.0
        };

        let ud_raw = if self.base_u_speed > 0.0
            && self.base_d_speed > 0.0
            && self.roll_u_speed > 0.0
            && self.roll_d_speed > 0.0
        {
            let base_ud = (self.base_u_speed / self.base_d_speed).clamp(0.5, 2.0);
            let roll_ud = (self.roll_u_speed / self.roll_d_speed).clamp(0.5, 2.0);
            1.0 + (base_ud / roll_ud - 1.0) * 0.30
        } else {
            1.0
        };

        self.offset = MicroDriftOffset {
            yx_mult: yx_raw.clamp(0.90, 1.12),
            lr_mult: lr_raw.clamp(0.92, 1.08),
            ud_mult: ud_raw.clamp(0.92, 1.08),
            rotation_nudge_deg: (self.roll_rot_bias_deg * 0.45).clamp(-4.0, 4.0),
            confidence: (self.strokes as f32 / 28.0).clamp(0.0, 1.0),
            strokes_observed: self.strokes,
        };

        let diff_yx = (self.offset.yx_mult - self.last_emitted.yx_mult).abs();
        let diff_lr = (self.offset.lr_mult - self.last_emitted.lr_mult).abs();
        let diff_ud = (self.offset.ud_mult - self.last_emitted.ud_mult).abs();
        let diff_rot =
            (self.offset.rotation_nudge_deg - self.last_emitted.rotation_nudge_deg).abs();

        if diff_yx >= 0.008 || diff_lr >= 0.008 || diff_ud >= 0.008 || diff_rot >= 0.25 {
            self.last_emitted = self.offset;
            true
        } else {
            false
        }
    }
}

fn init_ema(slot: &mut f64, sample: f64, alpha: f64) {
    if *slot <= 0.0 {
        *slot = sample;
    } else {
        *slot = ema(*slot, sample, alpha);
    }
}

fn ema(prev: f64, sample: f64, alpha: f64) -> f64 {
    prev * (1.0 - alpha) + sample * alpha
}
