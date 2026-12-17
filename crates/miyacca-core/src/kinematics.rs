use std::collections::VecDeque;

const SG_WINDOW: usize = 7;

/// Instantaneous kinematic state estimated from 7-point Savitzky-Golay polynomials
/// with 2-state Kalman fallback during window warmup (`len < 7`).
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct KinematicSample {
    pub pos: (f64, f64),
    pub vel: (f64, f64),
    pub speed: f64,
    pub accel: (f64, f64),
    pub accel_mag: f64,
    pub jerk_mag: f64,
    pub is_submovement_peak: bool,
}

/// 2-state constant-velocity Kalman filter `[position, velocity]` for one axis.
#[derive(Debug, Clone, Copy)]
pub struct KalmanAxis {
    x: f64,
    v: f64,
    p00: f64,
    p01: f64,
    p11: f64,
    q_accel: f64,
    r_meas: f64,
    initialized: bool,
}

impl Default for KalmanAxis {
    fn default() -> Self {
        Self::new(35.0, 0.0004)
    }
}

impl KalmanAxis {
    pub fn new(q_accel: f64, r_meas: f64) -> Self {
        Self {
            x: 0.0,
            v: 0.0,
            p00: 1.0,
            p01: 0.0,
            p11: 10.0,
            q_accel,
            r_meas,
            initialized: false,
        }
    }

    pub fn reset(&mut self) {
        self.x = 0.0;
        self.v = 0.0;
        self.p00 = 1.0;
        self.p01 = 0.0;
        self.p11 = 10.0;
        self.initialized = false;
    }

    pub fn step(&mut self, z: f64, dt: f64) -> (f64, f64) {
        let dt = dt.clamp(0.001, 0.25);
        if !self.initialized {
            self.x = z;
            self.v = 0.0;
            self.initialized = true;
            return (self.x, self.v);
        }

        // Predict: x_k = x_{k-1} + v_{k-1} * dt
        let x_pred = self.x + self.v * dt;
        let v_pred = self.v;

        let dt2 = dt * dt;
        let dt3 = dt2 * dt;
        let dt4 = dt2 * dt2;
        let p00_p = self.p00 + 2.0 * dt * self.p01 + dt2 * self.p11 + 0.25 * dt4 * self.q_accel;
        let p01_p = self.p01 + dt * self.p11 + 0.5 * dt3 * self.q_accel;
        let p11_p = self.p11 + dt2 * self.q_accel;

        // Update with scalar measurement z
        let s = (p00_p + self.r_meas).max(1e-9);
        let k0 = p00_p / s;
        let k1 = p01_p / s;
        let innov = z - x_pred;

        self.x = x_pred + k0 * innov;
        self.v = v_pred + k1 * innov;
        self.p00 = (1.0 - k0) * p00_p;
        self.p01 = (1.0 - k0) * p01_p;
        self.p11 = (p11_p - k1 * p01_p).max(1e-9);

        (self.x, self.v)
    }
}

/// Real-time Savitzky-Golay + Kalman kinematic estimator for cursor motion.
#[derive(Debug, Clone)]
pub struct KinematicEstimator {
    window: VecDeque<(f64, f64, f64)>,
    kx: KalmanAxis,
    ky: KalmanAxis,
    prev_long_accel: f64,
    prev_speed: f64,
    submovement_cooldown: usize,
}

impl Default for KinematicEstimator {
    fn default() -> Self {
        Self::new()
    }
}

impl KinematicEstimator {
    pub fn new() -> Self {
        Self {
            window: VecDeque::with_capacity(SG_WINDOW + 1),
            kx: KalmanAxis::default(),
            ky: KalmanAxis::default(),
            prev_long_accel: 0.0,
            prev_speed: 0.0,
            submovement_cooldown: 0,
        }
    }

    pub fn reset(&mut self) {
        self.window.clear();
        self.kx.reset();
        self.ky.reset();
        self.prev_long_accel = 0.0;
        self.prev_speed = 0.0;
        self.submovement_cooldown = 0;
    }

    pub fn push(&mut self, x: f64, y: f64, dt_sec: f64) -> KinematicSample {
        let dt = dt_sec.clamp(0.001, 0.25);
        let (kx_pos, kx_vel) = self.kx.step(x, dt);
        let (ky_pos, ky_vel) = self.ky.step(y, dt);

        if self.window.len() >= SG_WINDOW {
            self.window.pop_front();
        }
        self.window.push_back((x, y, dt));

        if self.submovement_cooldown > 0 {
            self.submovement_cooldown -= 1;
        }

        if let Some(mut sg) = self.eval_sg() {
            // Detect corrective submovement re-acceleration transitions (Meyer et al. 1988).
            if sg.speed > 1e-4 {
                let ux = sg.vel.0 / sg.speed;
                let uy = sg.vel.1 / sg.speed;
                let long_accel = sg.accel.0 * ux + sg.accel.1 * uy;
                let crossed_up = self.prev_long_accel < -0.15 && long_accel > 0.15;
                let local_dip = self.prev_speed > sg.speed + 0.05 && long_accel > 0.25;
                if (crossed_up || local_dip) && self.submovement_cooldown == 0 {
                    sg.is_submovement_peak = true;
                    self.submovement_cooldown = 4;
                }
                self.prev_long_accel = long_accel;
            } else {
                self.prev_long_accel = 0.0;
            }
            self.prev_speed = sg.speed;
            return sg;
        }

        let speed = (kx_vel * kx_vel + ky_vel * ky_vel).sqrt();
        self.prev_speed = speed;
        KinematicSample {
            pos: (kx_pos, ky_pos),
            vel: (kx_vel, ky_vel),
            speed,
            accel: (0.0, 0.0),
            accel_mag: 0.0,
            jerk_mag: 0.0,
            is_submovement_peak: false,
        }
    }

    /// Evaluates exact 7-point cubic Savitzky-Golay position and 1st/2nd/3rd derivatives
    /// centered at index 3 of the buffer.
    fn eval_sg(&self) -> Option<KinematicSample> {
        if self.window.len() < SG_WINDOW {
            return None;
        }

        // Mean step across the 6 intervals spanned by the 7 samples.
        let mut dt_sum = 0.0;
        for (_, _, dt) in self.window.iter().skip(1) {
            dt_sum += *dt;
        }
        let h = (dt_sum / 6.0).clamp(0.001, 0.25);

        const POS_W: [f64; 7] = [-2.0, 3.0, 6.0, 7.0, 6.0, 3.0, -2.0];
        const VEL_W: [f64; 7] = [22.0, -67.0, -58.0, 0.0, 58.0, 67.0, -22.0];
        const ACC_W: [f64; 7] = [5.0, 0.0, -3.0, -4.0, -3.0, 0.0, 5.0];
        const JRK_W: [f64; 7] = [-1.0, 1.0, 1.0, 0.0, -1.0, -1.0, 1.0];

        let (mut px, mut py) = (0.0, 0.0);
        let (mut vx, mut vy) = (0.0, 0.0);
        let (mut ax, mut ay) = (0.0, 0.0);
        let (mut jx, mut jy) = (0.0, 0.0);

        for (i, &(x, y, _)) in self.window.iter().enumerate() {
            px += POS_W[i] * x;
            py += POS_W[i] * y;
            vx += VEL_W[i] * x;
            vy += VEL_W[i] * y;
            ax += ACC_W[i] * x;
            ay += ACC_W[i] * y;
            jx += JRK_W[i] * x;
            jy += JRK_W[i] * y;
        }

        px /= 21.0;
        py /= 21.0;
        vx /= 252.0 * h;
        vy /= 252.0 * h;
        let h2 = h * h;
        ax /= 42.0 * h2;
        ay /= 42.0 * h2;
        let h3 = h2 * h;
        jx /= 6.0 * h3;
        jy /= 6.0 * h3;

        Some(KinematicSample {
            pos: (px, py),
            vel: (vx, vy),
            speed: (vx * vx + vy * vy).sqrt(),
            accel: (ax, ay),
            accel_mag: (ax * ax + ay * ay).sqrt(),
            jerk_mag: (jx * jx + jy * jy).sqrt(),
            is_submovement_peak: false,
        })
    }
}
