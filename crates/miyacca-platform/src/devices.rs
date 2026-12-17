use miyacca_core::{DeviceKind, MouseDeviceSpec};

#[cfg(windows)]
pub fn enumerate_mice() -> Vec<MouseDeviceSpec> {
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::UI::Input::{
        GetRawInputDeviceInfoW, GetRawInputDeviceList, RAWINPUTDEVICELIST, RIDI_DEVICENAME,
        RIM_TYPEMOUSE,
    };

    unsafe {
        let mut count: u32 = 0;
        let elem_size = size_of::<RAWINPUTDEVICELIST>() as u32;
        if GetRawInputDeviceList(std::ptr::null_mut(), &mut count, elem_size) != 0 || count == 0 {
            return Vec::new();
        }

        let mut list = vec![zeroed::<RAWINPUTDEVICELIST>(); count as usize];
        let written = GetRawInputDeviceList(list.as_mut_ptr(), &mut count, elem_size);
        if written == u32::MAX {
            return Vec::new();
        }

        let mut out = Vec::new();
        for (idx, item) in list.iter().take(written as usize).enumerate() {
            if item.dwType != RIM_TYPEMOUSE {
                continue;
            }
            let mut name_len: u32 = 0;
            GetRawInputDeviceInfoW(
                item.hDevice,
                RIDI_DEVICENAME,
                std::ptr::null_mut(),
                &mut name_len,
            );
            let device_id = if name_len > 0 {
                let mut buf = vec![0u16; name_len as usize];
                let got = GetRawInputDeviceInfoW(
                    item.hDevice,
                    RIDI_DEVICENAME,
                    buf.as_mut_ptr() as *mut _,
                    &mut name_len,
                );
                if got != u32::MAX {
                    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
                    String::from_utf16_lossy(&buf[..end])
                } else {
                    format!("mouse-{idx}")
                }
            } else {
                format!("mouse-{idx}")
            };

            let vid_pid = extract_vid_pid(&device_id);
            let kind = infer_device_kind(&device_id);
            let friendly = if vid_pid.is_empty() {
                format!("Mouse #{}", out.len() + 1)
            } else {
                format!("{} ({vid_pid})", kind.label())
            };

            out.push(MouseDeviceSpec {
                id: device_id,
                name: friendly,
                vid_pid,
                kind,
                dpi_hint: 800,
                polling_hz_hint: 1000,
            });
        }
        out
    }
}

#[cfg(not(windows))]
pub fn enumerate_mice() -> Vec<MouseDeviceSpec> {
    Vec::new()
}

pub fn extract_vid_pid(raw_id: &str) -> String {
    let upper = raw_id.to_ascii_uppercase();
    let vid = upper
        .find("VID_")
        .and_then(|i| upper.get(i..i + 8))
        .unwrap_or("");
    let pid = upper
        .find("PID_")
        .and_then(|i| upper.get(i..i + 8))
        .unwrap_or("");
    match (vid.is_empty(), pid.is_empty()) {
        (false, false) => format!("{vid}&{pid}"),
        (false, true) => vid.to_string(),
        _ => String::new(),
    }
}

fn infer_device_kind(raw_id: &str) -> DeviceKind {
    let upper = raw_id.to_ascii_uppercase();
    if upper.contains("TRACKBALL") {
        DeviceKind::Trackball
    } else if upper.contains("VERTICAL") {
        DeviceKind::VerticalMouse
    } else {
        DeviceKind::StandardMouse
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_vid_and_pid_from_windows_raw_input_id() {
        let id = r"\\?\HID#VID_046D&PID_C08B&MI_00#7&123456&0&0000#{378de44c-56ef-11d1-bc8c-00a0c91405dd}";
        assert_eq!(extract_vid_pid(id), "VID_046D&PID_C08B");
        assert_eq!(extract_vid_pid("unknown"), "");
    }
}
