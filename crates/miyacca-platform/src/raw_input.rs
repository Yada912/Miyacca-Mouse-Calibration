use crate::RawMouseSample;
use std::sync::mpsc::{self, Receiver, SyncSender};

/// Spawns a read-only Windows Raw Input (`WM_INPUT`) listener on a background message-only window.
/// This never injects or blocks input and is completely safe under kernel anti-cheats.
pub fn spawn_raw_input_listener() -> Receiver<RawMouseSample> {
    let (tx, rx) = mpsc::sync_channel(512);
    #[cfg(windows)]
    std::thread::Builder::new()
        .name("miyacca-raw-input".to_string())
        .spawn(move || run_raw_input_loop(tx))
        .ok();
    #[cfg(not(windows))]
    let _ = tx;
    rx
}

#[cfg(windows)]
fn run_raw_input_loop(tx: SyncSender<RawMouseSample>) {
    use std::cell::RefCell;
    use std::mem::{size_of, zeroed};
    use std::time::Instant;
    use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::{
        GetRawInputData, RegisterRawInputDevices, HRAWINPUT, RAWINPUT, RAWINPUTDEVICE,
        RAWINPUTHEADER, RIDEV_INPUTSINK, RID_INPUT, RIM_TYPEMOUSE,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DefWindowProcW, DispatchMessageW, GetMessageW, RegisterClassExW,
        TranslateMessage, HWND_MESSAGE, MSG, WM_INPUT, WNDCLASSEXW,
    };

    thread_local! {
        static SAMPLE_TX: RefCell<Option<SyncSender<RawMouseSample>>> = const { RefCell::new(None) };
        static LAST_TS: RefCell<Option<Instant>> = const { RefCell::new(None) };
    }

    unsafe extern "system" fn wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_INPUT {
            let mut size: u32 = 0;
            let header_size = size_of::<RAWINPUTHEADER>() as u32;
            GetRawInputData(
                lparam as HRAWINPUT,
                RID_INPUT,
                std::ptr::null_mut(),
                &mut size,
                header_size,
            );
            if size > 0 && (size as usize) <= 512 {
                let mut buf = [0u8; 512];
                let copied = GetRawInputData(
                    lparam as HRAWINPUT,
                    RID_INPUT,
                    buf.as_mut_ptr() as *mut _,
                    &mut size,
                    header_size,
                );
                if copied != u32::MAX && copied >= header_size {
                    let raw = &*(buf.as_ptr() as *const RAWINPUT);
                    if raw.header.dwType == RIM_TYPEMOUSE {
                        let mouse = raw.data.mouse;
                        // Ignore absolute-coordinate touch/tablet packets; process relative deltas.
                        if (mouse.usFlags & 0x01) == 0 && (mouse.lLastX != 0 || mouse.lLastY != 0) {
                            let now = Instant::now();
                            let dt_ms = LAST_TS.with(|cell| {
                                let prev = cell.replace(Some(now));
                                prev.map(|p| now.duration_since(p).as_secs_f64() * 1000.0)
                                    .unwrap_or(1.0)
                                    .clamp(0.125, 100.0)
                            });
                            let sample = RawMouseSample {
                                dx: mouse.lLastX,
                                dy: mouse.lLastY,
                                dt_ms,
                                device_handle: raw.header.hDevice as usize,
                            };
                            SAMPLE_TX.with(|cell| {
                                if let Some(sender) = cell.borrow().as_ref() {
                                    let _ = sender.try_send(sample);
                                }
                            });
                        }
                    }
                }
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    SAMPLE_TX.with(|cell| *cell.borrow_mut() = Some(tx));

    unsafe {
        let hinstance = GetModuleHandleW(std::ptr::null());
        let class_name: Vec<u16> = "MiyaccaRawInputMsg\0".encode_utf16().collect();
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(wnd_proc),
            hInstance: hinstance,
            lpszClassName: class_name.as_ptr(),
            ..zeroed()
        };
        RegisterClassExW(&wc);

        let hwnd = CreateWindowExW(
            0,
            class_name.as_ptr(),
            class_name.as_ptr(),
            0,
            0,
            0,
            0,
            0,
            HWND_MESSAGE,
            std::ptr::null_mut(),
            hinstance,
            std::ptr::null(),
        );
        if hwnd.is_null() {
            return;
        }

        let rid = RAWINPUTDEVICE {
            usUsagePage: 0x01, // Generic Desktop
            usUsage: 0x02,     // Mouse
            dwFlags: RIDEV_INPUTSINK,
            hwndTarget: hwnd,
        };
        if RegisterRawInputDevices(&rid, 1, size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            return;
        }

        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
}
