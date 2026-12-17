use crate::style::{panel_frame, Palette};
use crate::widgets::icons::{paint_icon, IconKind};
use eframe::egui::{self, RichText};
use miyacca_core::UiThemePreset;

/// Comprehensive in-app guide covering Miyacca's architecture, calibration methods, math,
/// peer-reviewed citations, failure modes, and licensing.
pub fn render_about(
    ui: &mut egui::Ui,
    logo_tex: &egui::TextureHandle,
    theme: &UiThemePreset,
    pal: &Palette,
) {
    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new(logo_tex)
                    .fit_to_exact_size(egui::vec2(38.0, 38.0))
                    .tint(pal.accent_main),
            );
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Miyacca Mouse Calibration — v1.0.1")
                        .strong()
                        .heading()
                        .color(pal.accent_main),
                );
                ui.small(
                    RichText::new("Pure-Rust mouse surface compensator & ergonomic motion style engine")
                        .color(pal.text_muted),
                );
            });
        });
        ui.add_space(6.0);
        ui.label(
            "Miyacca keeps cursor speed, directional balance, and stability consistent across rough, \
             grained, slanted, or portable desk surfaces. Everything runs locally with zero telemetry \
             and preserves an emergency Ctrl+Alt+Esc kill-switch.",
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.small(RichText::new("License: PolyForm Noncommercial 1.0.0").color(pal.accent_warn));
            ui.small(" · ");
            ui.hyperlink_to(
                "GitHub Repository (Yada912/Miyacca-Mouse-Calibration)",
                "https://github.com/Yada912/Miyacca-Mouse-Calibration",
            );
        });
    });

    ui.add_space(6.0);
    ui.columns(2, |cols| {
        // Left column: Architecture + Calibration Methods + Failure Modes
        section_card(&mut cols[0], IconKind::Layers, "1. Two-Layer Architecture & Backends", theme, pal, |ui| {
            ui.label(RichText::new("Layer 1 — Surface Calibration (Hardware Fix)").strong().color(pal.accent_main));
            ui.small(
                "Measures how a specific surface distorts sensor tracking by angle, speed, and desk zone, \
                 then computes directional inverse gains and tilt rotation to restore uniform 1:1 physical feel.",
            );
            ui.add_space(4.0);
            ui.label(RichText::new("Layer 2 — Motion Styles (Behavioral Layer)").strong().color(pal.accent_main));
            ui.small(
                "Optional ergonomic, accessibility, or workflow modifiers (e.g. tremor smoothing, CAD precision, \
                 velocity acceleration) layered cleanly on top of your calibrated surface.",
            );
            ui.add_space(4.0);
            ui.label(RichText::new("OS Execution Backends").strong());
            bullet(ui, "Read-Only Telemetry: WM_INPUT raw HID deltas via RIDEV_INPUTSINK without injecting events.", pal);
            bullet(ui, "Tier 2 Signed Driver: RawAccel (rawaccel.sys) via rate-limited (>=1000 ms) writer.exe updates — kernel-safe with zero synthetic mouse injection.", pal);
            bullet(ui, "Tier 1 User-Mode Fallback: Low-level WH_MOUSE_LL hook with automatic anti-cheat pause (vgc.exe, EAC, BEService, FACEIT).", pal);
        });

        cols[0].add_space(6.0);

        section_card(&mut cols[0], IconKind::Target, "2. User-Paced Calibration Methods", theme, pal, |ui| {
            bullet(ui, "3-2-1 Countdown: Gives you 3 calm seconds to place your cursor near the starting target before recording or idle guards start.", pal);
            bullet(ui, "Reach-to-Advance (Point Snap & 8-Way Star): Discrete targets wait patiently until your cursor enters the lock ring and holds for dwell confirmation (~160 ms). Captures chord overshoot, undershoot submovements, and cross-track drift.", pal);
            bullet(ui, "Rubber-Band Steering (Orbital, Multi-Zone ∞, Speed Ramp): Continuous paths glide at your pace and pause automatically if the cursor falls outside the tether radius, so the dot never runs away.", pal);
            bullet(ui, "Custom Paths: Record arbitrary corner sweeps or snap grids anywhere on the partial or full-screen arena.", pal);
            bullet(ui, "False-Positive Guard: Discards buffered outlier frames and auto-pauses if the mouse is left stationary or wanders far off-target.", pal);
        });

        cols[0].add_space(6.0);

        section_card(&mut cols[0], IconKind::Shield, "3. What Could Go Wrong & Limitations", theme, pal, |ui| {
            bullet(ui, "Glass / Shiny Spin-Outs: If an optical sensor fails to image the surface and emits 0 counts, software cannot reconstruct unrecorded motion. Keep clamp bounds [0.2x, 5.0x] respected and use a matte insert if spin-outs occur.", pal);
            bullet(ui, "Tier 2 Cardinal Approximation: Signed RawAccel exposes global scale, rotation, Y/X, L/R, U/D ratios, angle snap, and velocity curves rather than 16 independent polar bins (which require Tier 1 or custom firmware).", pal);
            bullet(ui, "Grip vs. Table Slant: Angled mouse grip can look identical to rotated wood grain in software; calibrate with your natural everyday grip.", pal);
            bullet(ui, "Driver Activation: Tier 2 requires RawAccel driver installation + reboot; Tier 1 requires no driver but auto-pauses when anti-cheat processes run.", pal);
            bullet(ui, "Instant Abort: Press Ctrl+Alt+Esc globally or click Deactivate at any time to revert immediately to 1.0x OS output.", pal);
        });

        // Right column: Math Reference + Peer-Reviewed Citations
        section_card(&mut cols[1], IconKind::Radar, "4. Mathematical Model", theme, pal, |ui| {
            ui.small("Polar Directional Equalization (16 angular bins, i = 0..15):");
            math_block(
                ui,
                "theta = atan2(dy, dx) in [-pi, pi]\n\
                 raw_bin[i] = 0.7 * lag_resp[i] + 0.3 * raw_norm[i]\n\
                 gain[i]    = clamp(1.0 / smooth(raw_bin[i]), 0.35, 2.8)\n\
                 safe_gain  = clamp(global_gain * polar_interp(theta), 0.2, 5.0)",
                pal,
            );
            ui.small("Desk Tilt / Rotation Compensation (degrees -> radians):");
            math_block(
                ui,
                "[x']   [ cos(phi)  -sin(phi) ] [x]\n\
                 [y'] = [ sin(phi)   cos(phi) ] [y],   phi = deg2rad(rotation_deg)",
                pal,
            );
            ui.small("1-Euro Speed-Adaptive Filter (Casiez et al., CHI '12):");
            math_block(
                ui,
                "f_c   = min_cutoff + beta * |dx_hat/dt|\n\
                 alpha = 1 / (1 + 1 / (2 * pi * f_c * dt))\n\
                 x_hat = alpha * x + (1 - alpha) * x_hat_prev",
                pal,
            );
            ui.small("Sub-Pixel Fractional Accumulator (zero cumulative quantization loss):");
            math_block(
                ui,
                "sum = carry + scaled_delta\n\
                 out = trunc(sum),   carry_next = sum - out",
                pal,
            );
        });

        cols[1].add_space(6.0);

        section_card(&mut cols[1], IconKind::Info, "5. Peer-Reviewed Research & Citations", theme, pal, |ui| {
            citation_item(
                ui,
                "Accot & Zhai (CHI 1997)",
                "Beyond Fitts' Law: Models for Trajectory-Based HCI Tasks — Steering Law basis for user-paced continuous path tracking.",
                "DOI: 10.1145/258549.258760",
                pal,
            );
            citation_item(
                ui,
                "Casiez, Roussel & Vogel (CHI 2012)",
                "1-Euro Filter: Speed-based low-pass filtering that removes micro-jitter at rest without adding flick lag.",
                "DOI: 10.1145/2207676.2208639",
                pal,
            );
            citation_item(
                ui,
                "Casiez, Vogel, Balakrishnan & Cockburn (HCI 2008)",
                "Impact of Control-Display Gain on pointing performance; justifies [0.2, 5.0] bounds & ergonomic gain curves.",
                "DOI: 10.1080/07370020802278163",
                pal,
            );
            citation_item(
                ui,
                "MacKenzie (HCI 1992) & ISO 9241-411:2012",
                "Multi-directional reciprocal target acquisition and overshoot/submovement profiling for Point Snap & 8-Way Star.",
                "DOI: 10.1207/s15327051hci0701_3",
                pal,
            );
            citation_item(
                ui,
                "Wobbrock & Gajos (TACCESS 2008) & Feys et al. (JRRD 2001)",
                "Motor-impairment submovement modeling & intention tremor attenuation behind deadzone and smoothing presets.",
                "DOI: 10.1145/1361203.1361207",
                pal,
            );
        });
    });
}

fn section_card(
    ui: &mut egui::Ui,
    icon: IconKind,
    title: &str,
    theme: &UiThemePreset,
    pal: &Palette,
    body: impl FnOnce(&mut egui::Ui),
) {
    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            let (irec, _) = ui.allocate_exact_size(egui::vec2(16.0, 16.0), egui::Sense::hover());
            paint_icon(ui.painter(), irec.center(), 15.0, icon, pal.accent_main);
            ui.label(RichText::new(title).strong());
        });
        ui.add_space(4.0);
        body(ui);
    });
}

fn bullet(ui: &mut egui::Ui, text: &str, pal: &Palette) {
    ui.horizontal_top(|ui| {
        ui.label(RichText::new("•").color(pal.accent_main));
        ui.small(text);
    });
}

fn math_block(ui: &mut egui::Ui, expr: &str, pal: &Palette) {
    egui::Frame::new()
        .fill(pal.bg_panel)
        .stroke(egui::Stroke::new(0.8_f32, pal.border))
        .corner_radius(egui::CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(8, 5))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.small(RichText::new(expr).monospace().color(pal.text_primary));
        });
    ui.add_space(4.0);
}

fn citation_item(ui: &mut egui::Ui, authors: &str, desc: &str, doi: &str, pal: &Palette) {
    ui.label(RichText::new(authors).strong().color(pal.accent_main));
    ui.small(desc);
    ui.small(RichText::new(doi).monospace().color(pal.text_muted));
    ui.add_space(4.0);
}
