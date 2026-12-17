<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="assets/miyacca-logo.svg" />
    <source media="(prefers-color-scheme: light)" srcset="assets/miyacca-logo-light.svg" />
    <img src="assets/miyacca-logo-light.svg" alt="Miyacca Mouse Calibration logo" width="88" />
  </picture>
</p>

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
- **Interactive Follow-the-Dot Calibration (Partial, Full-Screen & False-Positive Guard):**
  - **Full Suite** runs 5 stages under one calibration session (**Orbital Spin → Point-to-Point Snap → 8-Way Star → Multi-Zone ∞ → Speed Ramp**), or pick any stage individually plus **Custom Waypoint Paths** (click in the arena to author your own snap or smooth path).
  - **False-Positive Guard:** Automatically detects an idle/stationary mouse or persistent off-track cursor, discards the tainted window, shows a warning banner, and pauses capture until you resume.
  - **Dual Completion Thresholds:** Requires both minimum valid tracking duration and your custom lock accuracy threshold (`%`).
  - **Hands-Free Keybinds:** **`Space`** Start/Pause, **`R`** Restart, **`F`** Partial/Full-Screen, **`1–7`** Switch Mode, **`Enter`** Save & Activate, **`Esc`** Exit Full-Screen.
- **Two-Layer Surface Calibration ↔ Motion Styles Bridge:**
  - **Layer 1 (Surface Calibrations):** Fixes uneven desk/surface physics (wood grain, couch fabric, tilt, speed drop-off) with tactile **Preset Cards** and a live **Deactivate** control.
  - **Layer 2 (Motion Styles):** Research-backed behavioral modifiers layered on top (**CAD & Pixel Precision**, **Tremor & Steady-Hand Assist**, **Ergonomic Wrist Saver**, **FPS Velocity Flow**, **Illustration & Ink Flow**, or build your own in the **Style Pipeline Builder**).
  - Side-by-side Dashboard cards show the live **Bezier link graph** between your active Calibration and active Style, with independent **Disable / Enable** and global **Deactivate All** buttons.
- **Scientific Surface Fingerprint & Hover Explanations:** Labeled polar graph (`0.5x / 1.0x / 1.5x` rings, `+X / +Y / -X / -Y` readouts, interactive bin inspection) with hover explanations on every metric, table row, and curve.
- **App Styling (Full JSON, Custom Fonts & Background Image):** Dedicated **App Styling** panel for **Dark**, **Light**, and **Transparent** monochrome + 2-accent themes, custom **Primary & Secondary `.ttf`/`.otf` system fonts**, **Background Image** with opacity/transparency blending, `Columns`/`Rows` layout, and JSON import/export.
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
  - [Research & HCI Citations](docs/RESEARCH_AND_CITATIONS.md)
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
