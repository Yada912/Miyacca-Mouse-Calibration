# Driver Integration & Anti-Cheat Safety

## Why Tier 2 Uses RawAccel (and Never Interception)

| Approach | Anti-Cheat Status | Why |
| :--- | :--- | :--- |
| **Interception (`interception.sys`)** | **Blocked / Risky** | Widely abused for synthetic input injection; Vanguard, FACEIT, and EAC block it or flag accounts. |
| **RawAccel (`rawaccel.sys`)** | **Whitelisted / Safe** | Digitally signed kernel mouse filter restricted to deterministic mathematical scaling/rotation with a 1000 ms write cooldown. |

## How Miyacca Integrates with RawAccel

1. **Read-Only Telemetry (`WM_INPUT`):** Miyacca listens to raw hardware deltas passively via `RegisterRawInputDevices` (`RIDEV_INPUTSINK`) for live graphs and calibration capture—it does **not** inject inputs in Tier 2 mode.
2. **Driver Detection:** Probes `\\.\rawaccel` using `DeviceIoControl` (`IOCTL_GET_VERSION = 0x88882228`) to confirm the kernel driver is active and read its exact version.
3. **Profile Projection:** `miyacca_core::project_to_rawaccel` translates your surface calibration (`Output DPI`, `Y/X`, `L/R`, `U/D`, `Degrees of rotation`, and output smoothing halflife) into RawAccel's verified `settings.json` schema and invokes RawAccel's official `writer.exe`.
4. **1000 ms Cooldown Protection:** RawAccel enforces a 1-second anti-abuse delay between driver writes. `RawAccelBackend` throttles `writer.exe` invocations to `>= 1100 ms` and coalesces rapid profile switches.

## Tier 1 User-Mode Fallback Safety

If RawAccel is not installed and you choose **Tier 1 Fallback** (`WH_MOUSE_LL` + `SendInput`):
- **Anti-Cheat Auto-Pause:** `BackendManager` checks the running process list against `anti_cheat_watchlist` (`vgc.exe`, `vgtray.exe`, `EasyAntiCheat.exe`, `EasyAntiCheat_EOS.exe`, `BEService.exe`, `FACEITClient.exe`, `VALORANT-Win64-Shipping.exe`) and automatically disables the hook before an anti-cheat game runs.
- **Emergency Kill-Switch:** Holding **`Ctrl + Alt + Esc`** at any time immediately disables calibration and returns to `1.0x Normal`.
