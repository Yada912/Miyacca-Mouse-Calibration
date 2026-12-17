# Architecture & Extensibility

Miyacca is split into three focused crates to keep math pure, Windows integration isolated, and token/maintenance overhead minimal.

## 1. Crate Boundaries

| Crate | Purpose | Key Types |
| :--- | :--- | :--- |
| `miyacca-core` | Pure Rust math, filters, solvers, profiles, RawAccel projection, UI theme schema | `PolarGainCurve`, `MotionProcessor`, `CalibrationSession`, `SurfaceProfile`, `AppRule`, `UiThemePreset` |
| `miyacca-platform` | Windows Raw Input capture, RawAccel driver bridge, fallback hook, app watcher, device discovery | `BackendManager`, `CalibrationBackend`, `RawAccelBackend`, `UserModeHookBackend`, `RawMouseSample` |
| `miyacca-app` | `eframe`/`egui 0.31` window + `tray-icon` menu + animated calibration & live JSON theme editor | `MiyaccaApp`, `Palette`, `draw_polar_and_pad`, `draw_calibration_animation` |
| `assets/` | Project brand & icon resources (dark/light SVG, transparent & badge PNGs, Windows `.ico`/`.rc`) | `miyacca-logo.svg`, `miyacca-logo.png`, `miyacca-icon-badge.png`, `miyacca.ico` |

## 2. Real-Time Math Pipeline

```text
Raw (dx, dy)
  -> SpikeClamp (suppresses single-packet surface skip spikes)
  -> Micro-Deadzone & Angle Snap (removes sensor shimmer & optional axis snap)
  -> PolarGainCurve (global rotation + 16-bin periodic gain & directional drift offset)
  -> Velocity Speed Compensation (restores fast-flick drop-off on poor surfaces)
  -> OneEuroFilter (adaptive low-pass: damps micro-jitter at low speed, zero lag on flicks)
  -> FractionalAccumulator (carries sub-pixel remainders across integer packets)
  -> Output (dx', dy')
```

## 3. Expanding to New Mouse Types & Backends

- **New Mouse Types:** `DeviceKind` in `crates/miyacca-core/src/profile.rs` already models `StandardMouse`, `VerticalMouse`, `Trackball`, `HighPollingWireless`, and `Custom(String)`. Hardware discovery in `crates/miyacca-platform/src/devices.rs` uses `GetRawInputDeviceList` (`RIM_TYPEMOUSE`) and extracts `VID/PID`.
- **New Calibration Backends:** Implement `CalibrationBackend` in `crates/miyacca-platform/src/lib.rs` to add a custom signed KMDF upper-filter driver or a `no_std` RP2040 inline USB HID passthrough dongle running `miyacca-core` directly in hardware.
