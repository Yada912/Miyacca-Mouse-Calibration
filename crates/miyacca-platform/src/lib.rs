pub mod active_app;
pub mod devices;
pub mod hook_backend;
pub mod raw_input;
pub mod rawaccel_backend;

use miyacca_core::{BackendPreference, SurfaceProfile};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RawMouseSample {
    pub dx: i32,
    pub dy: i32,
    pub dt_ms: f64,
    pub device_handle: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BackendStatus {
    RawAccelActive { version: String },
    RawAccelDetectedNoWriter { version: String },
    RawAccelNotInstalled,
    UserModeActive,
    UserModePausedAntiCheat { process: String },
    ObserveOnly,
    Disabled,
}

impl BackendStatus {
    pub fn summary(&self) -> String {
        match self {
            Self::RawAccelActive { version } => {
                format!("Tier 2: RawAccel Kernel Driver (v{version}) — Anti-Cheat Safe")
            }
            Self::RawAccelDetectedNoWriter { version } => {
                format!("RawAccel v{version} detected — locate writer.exe to apply")
            }
            Self::RawAccelNotInstalled => {
                "RawAccel not detected — install RawAccel or use User-Mode Fallback".to_string()
            }
            Self::UserModeActive => {
                "Tier 1: User-Mode Fallback Active (LL Hook + SendInput)".to_string()
            }
            Self::UserModePausedAntiCheat { process } => {
                format!("User-Mode Paused (Anti-Cheat detected: {process})")
            }
            Self::ObserveOnly => "Observe Only (Telemetry & Calibration)".to_string(),
            Self::Disabled => "Calibration Bypassed (1.0x Normal)".to_string(),
        }
    }

    pub fn is_warning(&self) -> bool {
        matches!(
            self,
            Self::RawAccelDetectedNoWriter { .. }
                | Self::RawAccelNotInstalled
                | Self::UserModePausedAntiCheat { .. }
        )
    }
}

/// Extensible backend contract for surface compensation (RawAccel, LL hook, or future KMDF/dongle).
pub trait CalibrationBackend {
    fn name(&self) -> &str;
    fn status(&self) -> BackendStatus;
    fn apply_profile(
        &mut self,
        profile: &SurfaceProfile,
        device_id: Option<&str>,
    ) -> Result<(), String>;
    fn disable(&mut self) -> Result<(), String>;
}

/// Coordinates Tier 2 RawAccel primary backend with anti-cheat-safe Tier 1 user-mode fallback.
pub struct BackendManager {
    pub rawaccel: rawaccel_backend::RawAccelBackend,
    pub hook: hook_backend::UserModeHookBackend,
    pub preference: BackendPreference,
    pub enabled: bool,
    pub anti_cheat_watchlist: Vec<String>,
    paused_by_anticheat: Option<String>,
}

impl BackendManager {
    pub fn new(
        preference: BackendPreference,
        writer_path: Option<String>,
        watchlist: Vec<String>,
    ) -> Self {
        Self {
            rawaccel: rawaccel_backend::RawAccelBackend::new(writer_path),
            hook: hook_backend::UserModeHookBackend::new(),
            preference,
            enabled: true,
            anti_cheat_watchlist: watchlist,
            paused_by_anticheat: None,
        }
    }

    pub fn set_writer_path(&mut self, path: Option<String>) {
        self.rawaccel.set_writer_path(path);
    }

    pub fn refresh_safety(&mut self) {
        self.paused_by_anticheat = active_app::find_running_process(&self.anti_cheat_watchlist);
        if self.paused_by_anticheat.is_some() {
            let _ = self.hook.disable();
        }
    }

    pub fn status(&self) -> BackendStatus {
        if !self.enabled {
            return BackendStatus::Disabled;
        }
        match self.preference {
            BackendPreference::ObserveOnly => BackendStatus::ObserveOnly,
            BackendPreference::RawAccelPreferred => self.rawaccel.status(),
            BackendPreference::UserModeFallback => {
                if let Some(proc_name) = &self.paused_by_anticheat {
                    BackendStatus::UserModePausedAntiCheat {
                        process: proc_name.clone(),
                    }
                } else {
                    self.hook.status()
                }
            }
        }
    }

    pub fn apply(
        &mut self,
        profile: &SurfaceProfile,
        device_id: Option<&str>,
    ) -> Result<(), String> {
        if !self.enabled {
            return self.disable();
        }
        self.refresh_safety();
        match self.preference {
            BackendPreference::ObserveOnly => {
                let _ = self.hook.disable();
                Ok(())
            }
            BackendPreference::RawAccelPreferred => {
                let _ = self.hook.disable();
                self.rawaccel.apply_profile(profile, device_id)
            }
            BackendPreference::UserModeFallback => {
                if let Some(proc_name) = &self.paused_by_anticheat {
                    let _ = self.hook.disable();
                    Err(format!(
                        "User-mode hook paused automatically while {proc_name} is running"
                    ))
                } else {
                    self.hook.apply_profile(profile, device_id)
                }
            }
        }
    }

    pub fn disable(&mut self) -> Result<(), String> {
        let _ = self.hook.disable();
        if matches!(self.preference, BackendPreference::RawAccelPreferred)
            && matches!(self.rawaccel.status(), BackendStatus::RawAccelActive { .. })
        {
            return self.rawaccel.disable();
        }
        Ok(())
    }

    pub fn tick(&mut self) {
        self.rawaccel.flush_pending_if_ready();
    }
}
