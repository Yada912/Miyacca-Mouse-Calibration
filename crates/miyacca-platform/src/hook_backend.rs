use crate::{BackendStatus, CalibrationBackend};
use miyacca_core::{MotionProcessor, SurfaceProfile};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

struct HookSharedState {
    active: AtomicBool,
    processor: Mutex<MotionProcessor>,
    last_packet: Mutex<Option<Instant>>,
}

static HOOK_STATE: OnceLock<Arc<HookSharedState>> = OnceLock::new();

/// Tier 1 optional user-mode fallback (`WH_MOUSE_LL` + `SendInput`).
///
/// Automatically bypassed when RawAccel is preferred or when an anti-cheat process is detected.
pub struct UserModeHookBackend {
    running: bool,
    thread_started: bool,
}

impl Default for UserModeHookBackend {
    fn default() -> Self {
        Self::new()
    }
}

impl UserModeHookBackend {
    pub fn new() -> Self {
        Self {
            running: false,
            thread_started: false,
        }
    }

    fn shared(&self) -> &Arc<HookSharedState> {
        HOOK_STATE.get_or_init(|| {
            Arc::new(HookSharedState {
                active: AtomicBool::new(false),
                processor: Mutex::new(MotionProcessor::new(SurfaceProfile::normal_baseline())),
                last_packet: Mutex::new(None),
            })
        })
    }

    fn ensure_hook_thread(&mut self) {
        if self.thread_started {
            return;
        }
        self.thread_started = true;
        let _ = self.shared();
        #[cfg(windows)]
        std::thread::Builder::new()
            .name("miyacca-ll-hook".to_string())
            .spawn(run_mouse_hook_loop)
            .ok();
    }
}

impl CalibrationBackend for UserModeHookBackend {
    fn name(&self) -> &str {
        "Tier 1: User-Mode Fallback"
    }

    fn status(&self) -> BackendStatus {
        if self.running && self.shared().active.load(Ordering::Relaxed) {
            BackendStatus::UserModeActive
        } else {
            BackendStatus::Disabled
        }
    }

    fn apply_profile(
        &mut self,
        profile: &SurfaceProfile,
        _device_id: Option<&str>,
    ) -> Result<(), String> {
        self.ensure_hook_thread();
        let state = self.shared();
        if let Ok(mut guard) = state.processor.lock() {
            guard.set_profile(profile.clone());
        }
        state.active.store(true, Ordering::SeqCst);
        self.running = true;
        Ok(())
    }

    fn disable(&mut self) -> Result<(), String> {
        if let Some(state) = HOOK_STATE.get() {
            state.active.store(false, Ordering::SeqCst);
        }
        self.running = false;
        Ok(())
    }
}

/// Hardcoded emergency kill-switch (`Ctrl + Alt + Esc`) so a miscalibrated curve never traps input.
#[cfg(windows)]
pub fn is_kill_switch_pressed() -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_ESCAPE, VK_MENU,
    };
    unsafe {
        let ctrl = (GetAsyncKeyState(VK_CONTROL as i32) as u16 & 0x8000) != 0;
        let alt = (GetAsyncKeyState(VK_MENU as i32) as u16 & 0x8000) != 0;
        let esc = (GetAsyncKeyState(VK_ESCAPE as i32) as u16 & 0x8000) != 0;
        ctrl && alt && esc
    }
}

#[cfg(not(windows))]
pub fn is_kill_switch_pressed() -> bool {
    false
}

#[cfg(windows)]
fn run_mouse_hook_loop() {
    use std::cell::Cell;
    use std::mem::{size_of, zeroed};
    use windows_sys::Win32::Foundation::{LPARAM, LRESULT, POINT, WPARAM};
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        SendInput, INPUT, INPUT_0, INPUT_MOUSE, MOUSEEVENTF_MOVE, MOUSEINPUT,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CallNextHookEx, DispatchMessageW, GetCursorPos, GetMessageW, SetWindowsHookExW,
        TranslateMessage, UnhookWindowsHookEx, LLMHF_INJECTED, MSG, MSLLHOOKSTRUCT, WH_MOUSE_LL,
        WM_MOUSEMOVE,
    };

    const MIYACCA_EXTRA_TAG: usize = 0x4D59_4343;

    thread_local! {
        static LAST_CURSOR: Cell<Option<POINT>> = const { Cell::new(None) };
    }

    unsafe extern "system" fn ll_mouse_proc(
        n_code: i32,
        w_param: WPARAM,
        l_param: LPARAM,
    ) -> LRESULT {
        if n_code >= 0 && w_param as u32 == WM_MOUSEMOVE {
            let info = &*(l_param as *const MSLLHOOKSTRUCT);
            // Pass through synthetic / already-injected events immediately.
            if (info.flags & LLMHF_INJECTED) != 0 || info.dwExtraInfo == MIYACCA_EXTRA_TAG {
                return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
            }

            if is_kill_switch_pressed() {
                if let Some(state) = HOOK_STATE.get() {
                    state.active.store(false, Ordering::SeqCst);
                }
                return CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param);
            }

            if let Some(state) = HOOK_STATE.get() {
                if state.active.load(Ordering::Relaxed) {
                    let mut cur = POINT { x: 0, y: 0 };
                    if GetCursorPos(&mut cur) != 0 {
                        let prev = LAST_CURSOR.with(|c| {
                            let p = c.get();
                            c.set(Some(info.pt));
                            p
                        });
                        if let Some(prev_pt) = prev {
                            let dx = info.pt.x - prev_pt.x;
                            let dy = info.pt.y - prev_pt.y;
                            if dx != 0 || dy != 0 {
                                let dt_ms = state
                                    .last_packet
                                    .try_lock()
                                    .map(|mut ts| {
                                        let now = Instant::now();
                                        let dt = ts
                                            .map(|t| now.duration_since(t).as_secs_f64() * 1000.0)
                                            .unwrap_or(4.0);
                                        *ts = Some(now);
                                        dt
                                    })
                                    .unwrap_or(4.0);

                                // Never block the OS low-level hook; skip if lock is contended.
                                if let Ok(mut proc_guard) = state.processor.try_lock() {
                                    let (out_x, out_y) = proc_guard.process_int(dx, dy, dt_ms);
                                    if out_x != dx || out_y != dy {
                                        let input = INPUT {
                                            r#type: INPUT_MOUSE,
                                            Anonymous: INPUT_0 {
                                                mi: MOUSEINPUT {
                                                    dx: out_x,
                                                    dy: out_y,
                                                    mouseData: 0,
                                                    dwFlags: MOUSEEVENTF_MOVE,
                                                    time: 0,
                                                    dwExtraInfo: MIYACCA_EXTRA_TAG,
                                                },
                                            },
                                        };
                                        SendInput(1, &input, size_of::<INPUT>() as i32);
                                        return 1;
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        CallNextHookEx(std::ptr::null_mut(), n_code, w_param, l_param)
    }

    unsafe {
        let hmod = GetModuleHandleW(std::ptr::null());
        let hook = SetWindowsHookExW(WH_MOUSE_LL, Some(ll_mouse_proc), hmod, 0);
        if hook.is_null() {
            return;
        }
        let mut msg: MSG = zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
        UnhookWindowsHookEx(hook);
    }
}
