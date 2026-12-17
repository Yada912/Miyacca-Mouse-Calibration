use crate::{BackendStatus, CalibrationBackend};
use miyacca_core::{project_to_rawaccel, SurfaceProfile};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

const RAWACCEL_WRITE_COOLDOWN: Duration = Duration::from_millis(1100);

#[repr(C)]
#[derive(Debug, Clone, Copy)]
struct RawAccelVersion {
    major: i32,
    minor: i32,
    patch: i32,
}

/// Tier 2 kernel-mode backend integrating with the signed RawAccel driver (`\\.\rawaccel`).
///
/// Writes `settings.json` through RawAccel's official `writer.exe` while respecting RawAccel's
/// 1000ms kernel write-rate guard (anti-abuse design).
pub struct RawAccelBackend {
    configured_writer: Option<String>,
    last_write_at: Option<Instant>,
    pending_json: Option<(PathBuf, String)>,
}

impl RawAccelBackend {
    pub fn new(configured_writer: Option<String>) -> Self {
        Self {
            configured_writer,
            last_write_at: None,
            pending_json: None,
        }
    }

    pub fn set_writer_path(&mut self, path: Option<String>) {
        self.configured_writer = path;
    }

    pub fn detected_version(&self) -> Option<String> {
        query_rawaccel_driver_version()
    }

    pub fn find_writer_exe(&self) -> Option<PathBuf> {
        if let Some(custom) = &self.configured_writer {
            let p = PathBuf::from(custom.trim());
            if p.is_file() {
                return Some(p);
            }
        }
        let mut candidates = vec![PathBuf::from(r"C:\Program Files\RawAccel\writer.exe")];
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            candidates.push(PathBuf::from(&local).join("RawAccel").join("writer.exe"));
            candidates.push(
                PathBuf::from(local)
                    .join("RawAccel")
                    .join("RawAccel")
                    .join("writer.exe"),
            );
        }
        if let Ok(exe) = std::env::current_exe() {
            if let Some(dir) = exe.parent() {
                candidates.push(dir.join("writer.exe"));
                candidates.push(dir.join("rawaccel").join("writer.exe"));
            }
        }
        candidates.into_iter().find(|p| p.is_file())
    }

    pub fn flush_pending_if_ready(&mut self) {
        if let Some((writer, payload)) = self.pending_json.clone() {
            if self.can_write_now() && write_via_writer_exe(&writer, &payload).is_ok() {
                self.last_write_at = Some(Instant::now());
                self.pending_json = None;
            }
        }
    }

    fn can_write_now(&self) -> bool {
        self.last_write_at
            .map(|t| t.elapsed() >= RAWACCEL_WRITE_COOLDOWN)
            .unwrap_or(true)
    }
}

impl CalibrationBackend for RawAccelBackend {
    fn name(&self) -> &str {
        "Tier 2: RawAccel Kernel Driver"
    }

    fn status(&self) -> BackendStatus {
        match self.detected_version() {
            Some(version) => {
                if self.find_writer_exe().is_some() {
                    BackendStatus::RawAccelActive { version }
                } else {
                    BackendStatus::RawAccelDetectedNoWriter { version }
                }
            }
            None => BackendStatus::RawAccelNotInstalled,
        }
    }

    fn apply_profile(
        &mut self,
        profile: &SurfaceProfile,
        device_id: Option<&str>,
    ) -> Result<(), String> {
        let version = self
            .detected_version()
            .ok_or_else(|| "RawAccel kernel driver is not loaded".to_string())?;
        let writer = self
            .find_writer_exe()
            .ok_or_else(|| "RawAccel writer.exe not found; set path in Settings".to_string())?;

        let value = project_to_rawaccel(profile, &version, device_id);
        let json = serde_json::to_string_pretty(&value)
            .map_err(|e| format!("Failed to serialize RawAccel JSON: {e}"))?;

        if !self.can_write_now() {
            self.pending_json = Some((writer, json));
            return Ok(());
        }

        write_via_writer_exe(&writer, &json)?;
        self.last_write_at = Some(Instant::now());
        self.pending_json = None;
        Ok(())
    }

    fn disable(&mut self) -> Result<(), String> {
        let neutral = SurfaceProfile::normal_baseline();
        self.apply_profile(&neutral, None)
    }
}

fn active_settings_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("Miyacca");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("rawaccel_active.json");
    }
    PathBuf::from("rawaccel_active.json")
}

fn write_via_writer_exe(writer: &Path, json_payload: &str) -> Result<(), String> {
    let settings_file = active_settings_path();
    std::fs::write(&settings_file, json_payload)
        .map_err(|e| format!("Failed writing {}: {e}", settings_file.display()))?;

    let mut cmd = std::process::Command::new(writer);
    cmd.arg(&settings_file);

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let output = cmd
        .output()
        .map_err(|e| format!("Failed to invoke {}: {e}", writer.display()))?;
    if output.status.success() {
        Ok(())
    } else {
        let err = String::from_utf8_lossy(&output.stderr);
        Err(format!(
            "RawAccel writer.exe exited with {}: {}",
            output.status,
            err.trim()
        ))
    }
}

#[cfg(windows)]
fn query_rawaccel_driver_version() -> Option<String> {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_ATTRIBUTE_NORMAL, OPEN_EXISTING,
    };
    use windows_sys::Win32::System::IO::DeviceIoControl;

    // CTL_CODE(0x8888, 0x88a, METHOD_BUFFERED, FILE_ANY_ACCESS) = 0x88882228
    const IOCTL_GET_VERSION: u32 = (0x8888 << 16) | (0x88a << 2);

    unsafe {
        let path: Vec<u16> = "\\\\.\\rawaccel\0".encode_utf16().collect();
        let handle = CreateFileW(
            path.as_ptr(),
            0,
            0,
            std::ptr::null(),
            OPEN_EXISTING,
            FILE_ATTRIBUTE_NORMAL,
            std::ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            return None;
        }

        let mut ver: RawAccelVersion = zeroed();
        let mut bytes_returned: u32 = 0;
        let ok = DeviceIoControl(
            handle,
            IOCTL_GET_VERSION,
            std::ptr::null(),
            0,
            &mut ver as *mut _ as *mut _,
            size_of::<RawAccelVersion>() as u32,
            &mut bytes_returned,
            std::ptr::null_mut(),
        );
        CloseHandle(handle);

        if ok != 0 && bytes_returned >= size_of::<RawAccelVersion>() as u32 {
            Some(format!("{}.{}.{}", ver.major, ver.minor, ver.patch))
        } else {
            None
        }
    }
}

#[cfg(not(windows))]
fn query_rawaccel_driver_version() -> Option<String> {
    None
}
