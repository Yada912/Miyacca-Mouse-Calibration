use serde::{Deserialize, Serialize};
use std::f64::consts::{PI, TAU};

pub const BINS: usize = 16;
pub const MIN_EFFECTIVE_GAIN: f64 = 0.2;
pub const MAX_EFFECTIVE_GAIN: f64 = 5.0;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Vec2 {
    pub x: f64,
    pub y: f64,
}

impl Vec2 {
    pub const ZERO: Self = Self { x: 0.0, y: 0.0 };

    pub fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    pub fn magnitude(self) -> f64 {
        (self.x * self.x + self.y * self.y).sqrt()
    }

    pub fn angle(self) -> f64 {
        self.y.atan2(self.x)
    }

    pub fn rotate(self, radians: f64) -> Self {
        let (s, c) = radians.sin_cos();
        Self {
            x: self.x * c - self.y * s,
            y: self.x * s + self.y * c,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CardinalMetrics {
    pub avg_gain: f64,
    pub yx_ratio: f64,
    pub lr_ratio: f64,
    pub ud_ratio: f64,
    pub anisotropy_pct: f64,
    pub max_deviation_pct: f64,
}

/// Periodic 16-bin directional gain and angle-drift compensation curve over [-pi, pi).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PolarGainCurve {
    pub gains: [f64; BINS],
    pub angle_offsets_deg: [f64; BINS],
}

impl Default for PolarGainCurve {
    fn default() -> Self {
        Self {
            gains: [1.0; BINS],
            angle_offsets_deg: [0.0; BINS],
        }
    }
}

impl PolarGainCurve {
    pub fn bin_angle_rad(bin: usize) -> f64 {
        -PI + (bin as f64) * (TAU / BINS as f64)
    }

    pub fn sample_gain(&self, angle_rad: f64) -> f64 {
        sample_periodic(&self.gains, angle_rad).clamp(MIN_EFFECTIVE_GAIN, MAX_EFFECTIVE_GAIN)
    }

    pub fn sample_offset_rad(&self, angle_rad: f64) -> f64 {
        sample_periodic(&self.angle_offsets_deg, angle_rad)
            .clamp(-25.0, 25.0)
            .to_radians()
    }

    /// Applies global rotation, directional angle drift correction, and polar gain.
    pub fn transform(&self, raw: Vec2, global_scale: f64, rotation_deg: f64) -> Vec2 {
        if raw.x == 0.0 && raw.y == 0.0 {
            return Vec2::ZERO;
        }
        let rot_rad = rotation_deg.clamp(-45.0, 45.0).to_radians();
        let rotated = raw.rotate(rot_rad);
        let theta = rotated.angle();
        let drift_rad = self.sample_offset_rad(theta);
        let effective_gain =
            (global_scale * self.sample_gain(theta)).clamp(MIN_EFFECTIVE_GAIN, MAX_EFFECTIVE_GAIN);

        let aligned = rotated.rotate(drift_rad);
        Vec2::new(aligned.x * effective_gain, aligned.y * effective_gain)
    }

    /// Summarizes cardinal ratios and directional spread for dashboards and RawAccel projection.
    ///
    /// Bin mapping for [-pi, pi) with 16 bins (step = 22.5 deg):
    /// 0: -180 (Left), 4: -90 (Up in screen coords), 8: 0 (Right), 12: +90 (Down in screen coords).
    pub fn cardinal_metrics(&self) -> CardinalMetrics {
        let left = avg_bins(&self.gains, &[15, 0, 1]).max(0.01);
        let right = avg_bins(&self.gains, &[7, 8, 9]).max(0.01);
        let up = avg_bins(&self.gains, &[3, 4, 5]).max(0.01);
        let down = avg_bins(&self.gains, &[11, 12, 13]).max(0.01);

        let avg_x = (left + right) * 0.5;
        let avg_y = (up + down) * 0.5;
        let avg_gain = (self.gains.iter().sum::<f64>() / BINS as f64).max(0.01);

        let mut min_g = f64::INFINITY;
        let mut max_g = f64::NEG_INFINITY;
        let mut max_dev = 0.0_f64;
        for &g in &self.gains {
            min_g = min_g.min(g);
            max_g = max_g.max(g);
            max_dev = max_dev.max((g - 1.0).abs());
        }

        CardinalMetrics {
            avg_gain,
            yx_ratio: (avg_y / avg_x).clamp(0.2, 5.0),
            lr_ratio: (left / right).clamp(0.2, 5.0),
            ud_ratio: (up / down).clamp(0.2, 5.0),
            anisotropy_pct: ((max_g - min_g) / avg_gain) * 100.0,
            max_deviation_pct: max_dev * 100.0,
        }
    }
}

fn avg_bins(arr: &[f64; BINS], indices: &[usize]) -> f64 {
    let sum: f64 = indices.iter().map(|&i| arr[i]).sum();
    sum / indices.len() as f64
}

fn sample_periodic(values: &[f64; BINS], angle_rad: f64) -> f64 {
    let wrapped = (angle_rad + PI).rem_euclid(TAU);
    let pos = wrapped / TAU * (BINS as f64);
    let idx0 = (pos.floor() as usize) % BINS;
    let idx1 = (idx0 + 1) % BINS;
    let t = pos - pos.floor();
    values[idx0] * (1.0 - t) + values[idx1] * t
}
