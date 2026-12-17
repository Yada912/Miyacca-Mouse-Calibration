# Miyacca Mouse Calibration

A lightweight Windows mouse surface-calibration tool written in Rust. Built for working on uneven, textured, glossy, or angled surfaces without losing consistent cursor feel.

> **License:** Source-available under the **PolyForm Noncommercial License 1.0.0** ([LICENSE](LICENSE)) — free for personal, educational, and non-commercial use; commercial use is prohibited.

---

## Why Miyacca?

When you move away from a normal mousepad onto a wooden table, couch fabric, glass, or a slanted tray, optical sensors suffer from:
1. **Directional speed variance (anisotropy)** — moving along grain vs. across it (or left vs. right) yields different counts/mm.
2. **Axis tilt / skew** — uneven grip or sensor angle shifts horizontal/vertical lines.
3. **Micro-jitter & skip spikes** — surface imperfections cause tiny slow-speed jitter or single-packet jumps.

Miyacca measures your surface with a **quick animated gesture** and applies compensation so the cursor feels consistent with your normal mousepad.

---

## Core Features

- **Tier 2 Kernel Integration (Anti-Cheat Safe):** Integrates with the officially signed **RawAccel** kernel driver (`\\.\rawaccel` + `writer.exe`), applying calibration below Windows pointer acceleration without triggering Vanguard, EAC, or FACEIT. Never uses the blacklisted `Interception` driver.
- **Tier 1 User-Mode Fallback + Auto-Guard:** Optional `WH_MOUSE_LL` fallback when RawAccel isn't installed—automatically pauses itself whenever an anti-cheat process is detected, and includes a hardcoded **`Ctrl + Alt + Esc`** emergency kill-switch.
- **Minimal-Text Animated Calibration:**
  - **Quick Circle** (freehand 3–5 circles, zero tools required)
  - **8-Way Compass** (guided directional sweeps for left/right & up/down asymmetry)
  - **Baseline Span** (calibrate overall CPI against a reference width)
- **Live Raw vs. Calibrated Dashboard:** Side-by-side comparison table, 16-bin polar surface fingerprint radar, and a live raw-vs-calibrated trail pad.
- **Per-App Auto-Switch Rules:** Automatically switch surface profiles (and optional UI themes) when specific apps (`blender.exe`, browsers, editors, etc.) are focused.
- **Full JSON-Configurable UI:** Monochrome **Dark**, **Light**, and **Transparent** modes with 2 accents (`Main` + `Warning`), plus live JSON import/export for colors, alpha, fonts, padding, corner radius, `Columns`/`Rows` layout, column splits, and panel ordering.
- **Extensible Hardware & Backend Architecture:** Designed around `DeviceKind` (`StandardMouse`, `VerticalMouse`, `Trackball`, `HighPollingWireless`, `Custom`) and the `CalibrationBackend` trait.

---

## Architecture Overview

```mermaid
flowchart LR
    WM["WM_INPUT Raw Mouse Listener"] --> Core["miyacca-core (Polar Gain, 1-Euro Filter, Accumulator)"]
    AppWatch["Foreground App Watcher"] --> Core
    Core --> UI["miyacca-app (egui + System Tray)"]
    Core -->|"Primary Tier 2"| RA["RawAccel Driver (\\.\rawaccel)"]
    Core -->|"Fallback Tier 1 (Auto-Paused on Anti-Cheat)"| Hook["WH_MOUSE_LL + Ctrl+Alt+Esc Kill-Switch"]
```

- **Knowledge Graph:** Explore the auto-generated AST knowledge graph in [graphify-out/GRAPH_REPORT.md](graphify-out/GRAPH_REPORT.md) or open `graphify-out/graph.html` in a browser.
- **Deep-dive Docs:**
  - [Architecture & Hardware Extensibility](docs/ARCHITECTURE.md)
  - [Driver Integration & Anti-Cheat Safety](docs/DRIVER_AND_ANTICHEAT.md)
  - [UI Style & Layout JSON Schema](docs/THEME_JSON_SCHEMA.md)
  - [Contributor & Low-Token AI Guide](AGENTS.md)

---

## Quick Start

### Option A: Download a Release
1. Download `miyacca-vX.Y.Z-windows-x86_64.zip` from **GitHub Releases**.
2. Extract and run `miyacca.exe`.
3. *(Recommended for games / UAC / 3D apps)* Install the official signed [RawAccel driver](https://github.com/RawAccelOfficial/rawaccel/releases) so Miyacca automatically runs in **Tier 2 Kernel Mode**.

### Option B: Build from Source (Windows 10/11)
```powershell
cargo test --workspace
cargo build --release --bin miyacca
# Binary output: target\release\miyacca.exe
```

### Creating a GitHub Release
Tagging a version pushes automatically through [`.github/workflows/release.yml`](.github/workflows/release.yml):
```powershell
git tag v0.1.0
git push origin v0.1.0
```
