use crate::math::{Vec2, MAX_EFFECTIVE_GAIN, MIN_EFFECTIVE_GAIN};
use crate::profile::SurfaceProfile;
use std::f64::consts::{FRAC_PI_2, PI, TAU};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpikeClamp {
    pub max_counts_per_packet: f64,
    pub enabled: bool,
}

impl Default for SpikeClamp {
    fn default() -> Self {
        Self {
            max_counts_per_packet: 180.0,
            enabled: true,
        }
    }
}

impl SpikeClamp {
    pub fn apply(&self, v: Vec2) -> Vec2 {
        if !self.enabled || self.max_counts_per_packet <= 0.0 {
            return v;
        }
        let mag = v.magnitude();
        if mag > self.max_counts_per_packet && mag > 0.0 {
            let scale = self.max_counts_per_packet / mag;
            Vec2::new(v.x * scale, v.y * scale)
        } else {
            v
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct LowPass {
    initialized: bool,
    y_prev: f64,
}

impl LowPass {
    const fn new() -> Self {
        Self {
            initialized: false,
            y_prev: 0.0,
        }
    }

    fn reset(&mut self) {
        self.initialized = false;
        self.y_prev = 0.0;
    }

    fn filter(&mut self, x: f64, alpha: f64) -> f64 {
        if !self.initialized {
            self.initialized = true;
            self.y_prev = x;
            return x;
        }
        let out = alpha * x + (1.0 - alpha) * self.y_prev;
        self.y_prev = out;
        out
    }
}

/// Adaptive 2D One-Euro filter for damping low-speed jitter without adding flick latency.
#[derive(Debug, Clone)]
pub struct OneEuroFilter {
    pub min_cutoff: f64,
    pub beta: f64,
    pub d_cutoff: f64,
    pub enabled: bool,
    x_filter: LowPass,
    y_filter: LowPass,
    dx_filter: LowPass,
    dy_filter: LowPass,
    prev_x: f64,
    prev_y: f64,
    has_prev: bool,
}

impl Default for OneEuroFilter {
    fn default() -> Self {
        Self::from_strength(0.0)
    }
}

impl OneEuroFilter {
    pub fn from_strength(strength: f64) -> Self {
        let s = strength.clamp(0.0, 1.0);
        let min_cutoff = 40.0 - s * 34.0;
        let beta = 0.8 - s * 0.65;
        Self {
            min_cutoff,
            beta,
            d_cutoff: 12.0,
            enabled: s > 0.01,
            x_filter: LowPass::new(),
            y_filter: LowPass::new(),
            dx_filter: LowPass::new(),
            dy_filter: LowPass::new(),
            prev_x: 0.0,
            prev_y: 0.0,
            has_prev: false,
        }
    }

    pub fn reset(&mut self) {
        self.x_filter.reset();
        self.y_filter.reset();
        self.dx_filter.reset();
        self.dy_filter.reset();
        self.prev_x = 0.0;
        self.prev_y = 0.0;
        self.has_prev = false;
    }

    pub fn filter(&mut self, v: Vec2, dt_ms: f64) -> Vec2 {
        if !self.enabled {
            return v;
        }
        let dt_sec = (dt_ms.clamp(0.2, 100.0)) / 1000.0;
        if !self.has_prev {
            self.has_prev = true;
            self.prev_x = v.x;
            self.prev_y = v.y;
            self.x_filter.filter(v.x, 1.0);
            self.y_filter.filter(v.y, 1.0);
            return v;
        }

        let edx = (v.x - self.prev_x) / dt_sec;
        let edy = (v.y - self.prev_y) / dt_sec;
        self.prev_x = v.x;
        self.prev_y = v.y;

        let alpha_d = smoothing_factor(dt_sec, self.d_cutoff);
        let dx_hat = self.dx_filter.filter(edx, alpha_d);
        let dy_hat = self.dy_filter.filter(edy, alpha_d);

        let cutoff_x = self.min_cutoff + self.beta * dx_hat.abs();
        let cutoff_y = self.min_cutoff + self.beta * dy_hat.abs();

        Vec2::new(
            self.x_filter
                .filter(v.x, smoothing_factor(dt_sec, cutoff_x)),
            self.y_filter
                .filter(v.y, smoothing_factor(dt_sec, cutoff_y)),
        )
    }
}

fn smoothing_factor(dt_sec: f64, cutoff: f64) -> f64 {
    let r = TAU * cutoff * dt_sec;
    r / (r + 1.0)
}

/// Preserves sub-pixel fractional remainders across integer OS mouse packets.
#[derive(Debug, Clone, Copy, Default)]
pub struct FractionalAccumulator {
    pub rem_x: f64,
    pub rem_y: f64,
}

impl FractionalAccumulator {
    pub fn reset(&mut self) {
        self.rem_x = 0.0;
        self.rem_y = 0.0;
    }

    pub fn accumulate(&mut self, delta: Vec2) -> (i32, i32) {
        let total_x = delta.x + self.rem_x;
        let total_y = delta.y + self.rem_y;

        let out_x = total_x.round();
        let out_y = total_y.round();

        self.rem_x = total_x - out_x;
        self.rem_y = total_y - out_y;

        (out_x as i32, out_y as i32)
    }
}

/// Complete real-time motion compensation pipeline for previews and user-mode fallback.
#[derive(Debug, Clone)]
pub struct MotionProcessor {
    pub profile: SurfaceProfile,
    pub clamp: SpikeClamp,
    pub filter: OneEuroFilter,
    pub accumulator: FractionalAccumulator,
}

impl MotionProcessor {
    pub fn new(profile: SurfaceProfile) -> Self {
        let clamp = SpikeClamp {
            max_counts_per_packet: profile.spike_clamp,
            enabled: profile.spike_clamp > 0.0,
        };
        let filter = OneEuroFilter::from_strength(profile.smoothing_strength);
        Self {
            profile,
            clamp,
            filter,
            accumulator: FractionalAccumulator::default(),
        }
    }

    pub fn set_profile(&mut self, profile: SurfaceProfile) {
        self.clamp = SpikeClamp {
            max_counts_per_packet: profile.spike_clamp,
            enabled: profile.spike_clamp > 0.0,
        };
        self.filter = OneEuroFilter::from_strength(profile.smoothing_strength);
        self.profile = profile;
        self.accumulator.reset();
    }

    pub fn process_float(&mut self, dx: f64, dy: f64, dt_ms: f64) -> Vec2 {
        let clamped = self.clamp.apply(Vec2::new(dx, dy));
        let mag = clamped.magnitude();
        if mag <= self.profile.micro_deadzone {
            return Vec2::ZERO;
        }

        let snapped = apply_angle_snap(clamped, self.profile.angle_snap_deg);
        let mut transformed = self.profile.polar.transform(
            snapped,
            self.profile.global_gain,
            self.profile.rotation_deg,
        );

        // Velocity-aware compensation for surfaces that drop counts on fast flicks.
        if self.profile.speed_compensation.abs() > 0.005 {
            let speed_cps = mag / dt_ms.max(0.5);
            let vel_norm = (speed_cps / 2.5).clamp(0.0, 4.0);
            let mult = (1.0 + self.profile.speed_compensation * (vel_norm / (vel_norm + 1.0)))
                .clamp(MIN_EFFECTIVE_GAIN, MAX_EFFECTIVE_GAIN);
            transformed = Vec2::new(transformed.x * mult, transformed.y * mult);
        }

        self.filter.filter(transformed, dt_ms)
    }

    pub fn process_int(&mut self, dx: i32, dy: i32, dt_ms: f64) -> (i32, i32) {
        let v = self.process_float(dx as f64, dy as f64, dt_ms);
        self.accumulator.accumulate(v)
    }
}

fn apply_angle_snap(v: Vec2, snap_deg: f64) -> Vec2 {
    let snap_rad = snap_deg.clamp(0.0, 15.0).to_radians();
    if snap_rad <= 1e-4 {
        return v;
    }
    let mag = v.magnitude();
    if mag == 0.0 {
        return v;
    }
    let a = v.angle();
    let targets = [0.0, FRAC_PI_2, PI, -PI, -FRAC_PI_2];
    for target in targets {
        if (a - target).abs() <= snap_rad {
            return Vec2::new(mag * target.cos(), mag * target.sin());
        }
    }
    v
}
