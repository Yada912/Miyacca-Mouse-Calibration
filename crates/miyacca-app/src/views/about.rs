use crate::style::{panel_frame, Palette};
use crate::widgets::icons::{paint_icon, IconKind};
use eframe::egui::{self, RichText};
use miyacca_core::UiThemePreset;

/// Comprehensive single-column README-style About page covering architecture, calibration
/// methods, Savitzky-Golay/Kalman kinematics, passive micro-drift, math, citations, and risks.
pub fn render_about(
    ui: &mut egui::Ui,
    logo_tex: &egui::TextureHandle,
    theme: &UiThemePreset,
    pal: &Palette,
) {
    panel_frame(theme, pal).show(ui, |ui| {
        ui.set_width(ui.available_width());

        // Header
        ui.horizontal(|ui| {
            ui.add(
                egui::Image::new(logo_tex)
                    .fit_to_exact_size(egui::vec2(40.0, 40.0))
                    .tint(pal.accent_main),
            );
            ui.add_space(6.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Miyacca Mouse Calibration — v1.0.2")
                        .strong()
                        .heading()
                        .color(pal.accent_main),
                );
                ui.small(
                    RichText::new(
                        "Pure-Rust mouse surface compensator, kinematic analyzer & motion style engine",
                    )
                    .color(pal.text_muted),
                );
            });
        });
        ui.add_space(6.0);
        ui.label(
            "Miyacca keeps cursor speed, directional balance, and stability consistent across rough, \
             grained, slanted, or travel surfaces. All calibration runs 100% locally with zero network \
             telemetry and a global Ctrl+Alt+Esc kill-switch.",
        );
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            ui.small(RichText::new("License: PolyForm Noncommercial 1.0.0").color(pal.accent_warn));
            ui.small(" · ");
            ui.hyperlink_to(
                "GitHub: Yada912/Miyacca-Mouse-Calibration",
                "https://github.com/Yada912/Miyacca-Mouse-Calibration",
            );
        });

        ui.separator();

        // Section 1
        readme_heading(ui, IconKind::Layers, "1. Two-Layer Architecture & OS Backends", pal);
        ui.label(RichText::new("Layer 1 — Surface Calibration (Hardware Compensation)").strong().color(pal.accent_main));
        ui.small(
            "Measures how a desk or pad distorts optical tracking across 16 angles, speed tiers, and 3x3 desk zones, \
             then computes inverse directional gains and desk tilt rotation to restore uniform physical feel.",
        );
        ui.add_space(4.0);
        ui.label(RichText::new("Layer 2 — Motion Styles (Behavioral Layer)").strong().color(pal.accent_main));
        ui.small(
            "Optional ergonomic, accessibility, CAD precision, or velocity modifiers layered cleanly above your calibrated \
             surface without overwriting the surface measurement.",
        );
        ui.add_space(4.0);
        bullet(ui, "Read-Only Telemetry (WM_INPUT): Captures raw HID sensor deltas via RIDEV_INPUTSINK without injecting synthetic pointer events.", pal);
        bullet(ui, "Tier 2 Signed Driver (RawAccel / rawaccel.sys): Applies settings through rate-limited (>=1000 ms) writer.exe updates — kernel-safe with zero synthetic mouse hooks.", pal);
        bullet(ui, "Tier 1 User-Mode Fallback (WH_MOUSE_LL): Runs the full 16-bin polar curve + 1-Euro filter directly in user space, automatically pausing whenever listed anti-cheat processes run.", pal);

        ui.separator();

        // Section 2
        readme_heading(ui, IconKind::Target, "2. User-Paced Calibration & Savitzky-Golay / Kalman Kinematics", pal);
        bullet(ui, "3-2-1 Countdown: Gives you 3 calm seconds to place your cursor near the starting target before samples or idle checks begin.", pal);
        bullet(ui, "Reach-to-Advance with Dwell Lock (Point Snap & 8-Way Star): Discrete waypoints wait patiently until the cursor enters the lock ring and holds (~160 ms default), capturing overshoot, corrective submovements, and cross-track drift.", pal);
        bullet(ui, "Rubber-Band Steering (Orbital Spin, Multi-Zone ∞, Speed Ramp): Continuous paths move at your comfortable pace and pause automatically whenever the cursor falls outside the tether radius.", pal);
        bullet(ui, "7-Point Savitzky-Golay + 2-State Kalman Kinematics: Fits local cubic polynomials across sliding 7-frame windows (with a constant-velocity Kalman filter during warmup) to compute smooth instantaneous velocity, acceleration, and jerk without finite-difference spike amplification — isolating genuine human submovements from surface jitter.", pal);
        bullet(ui, "False-Positive Guard: Buffers incoming frames and auto-pauses if the mouse sits idle or wanders far off-target, discarding corrupted windows.", pal);

        ui.separator();

        // Section 3
        readme_heading(ui, IconKind::Sliders, "3. Passive Continuous Micro-Drift Check (Runtime Only)", pal);
        ui.small(
            "When toggled ON on the Dashboard, Miyacca passively watches natural strokes via read-only WM_INPUT telemetry. \
             After learning your personal baseline over 12 clean strokes, it applies small bounded runtime nudges \
             (Y/X [0.90x, 1.12x], L/R & U/D [0.92x, 1.08x], rotation ±4°) via an ephemeral clone as your surface or grip drifts. \
             It NEVER modifies or overwrites your saved Surface Calibration profiles on disk, and resetting or turning it off restores your exact saved profile immediately.",
        );

        ui.separator();

        // Section 4
        readme_heading(ui, IconKind::Radar, "4. Mathematical Model", pal);
        ui.small("Polar Directional Equalization (16 bins, i = 0..15) & Safety Clamp:");
        math_block(
            ui,
            "theta     = atan2(dy, dx) in [-pi, pi]\n\
             raw_bin   = 0.7 * lag_resp[i] + 0.3 * raw_norm[i]\n\
             gain[i]   = clamp(1.0 / smooth(raw_bin[i]), 0.35, 2.8)\n\
             safe_gain = clamp(global_gain * polar_interp(theta), 0.2, 5.0)",
            pal,
        );
        ui.small("7-Point Cubic Savitzky-Golay Derivatives (step h = mean dt):");
        math_block(
            ui,
            "x_hat = (-2*x[-3] + 3*x[-2] + 6*x[-1] + 7*x[0] + 6*x[1] + 3*x[2] - 2*x[3]) / 21\n\
             dx/dt = (22*x[-3] - 67*x[-2] - 58*x[-1] + 58*x[1] + 67*x[2] - 22*x[3]) / (252*h)\n\
             d2x   = (5*x[-3] - 3*x[-1] - 4*x[0] - 3*x[1] + 5*x[3]) / (42 * h^2)\n\
             d3x   = (-x[-3] + x[-2] + x[-1] - x[1] - x[2] + x[3]) / (6 * h^3)",
            pal,
        );
        ui.small("1-Euro Speed-Adaptive Filter (Casiez et al., CHI '12) & Fractional Accumulator:");
        math_block(
            ui,
            "f_c   = min_cutoff + beta * |dx_hat/dt|\n\
             alpha = (2 * pi * f_c * dt) / (1 + 2 * pi * f_c * dt)\n\
             out_i = round(rem_prev + delta_scaled),   rem_next = (rem_prev + delta_scaled) - out_i",
            pal,
        );

        ui.separator();

        // Section 5
        readme_heading(ui, IconKind::Info, "5. Peer-Reviewed Research & Citations", pal);
        citation_item(
            ui,
            "Savitzky, A., & Golay, M. J. E. (1964) — Analytical Chemistry, 36(8), 1627-1639",
            "Smoothing and Differentiation of Data by Simplified Least Squares Procedures (local polynomial derivative estimation).",
            "DOI: 10.1021/ac60214a047",
            pal,
        );
        citation_item(
            ui,
            "Meyer, D. E., Abrams, R. A., Kornblum, S., Wright, C. E., & Smith, J. E. K. (1988) — Psychological Review, 95(3), 340-370",
            "Optimality in human motor performance: Ideal control of rapid aimed movements (stochastic optimized submovement detection via velocity/acceleration zero-crossings).",
            "DOI: 10.1037/0033-295X.95.3.340",
            pal,
        );
        citation_item(
            ui,
            "Accot, J., & Zhai, S. (1997) — ACM CHI '97, pp. 295-302",
            "Beyond Fitts' Law: Models for Trajectory-Based HCI Tasks (Steering Law basis for user-paced rubber-band tracking).",
            "DOI: 10.1145/258549.258760",
            pal,
        );
        citation_item(
            ui,
            "Casiez, G., Roussel, N., & Vogel, D. (2012) — ACM CHI '12, pp. 2527-2530",
            "1-Euro Filter: A Simple Speed-Based Low-Pass Filter for Noisy Input in Interactive Systems.",
            "DOI: 10.1145/2207676.2208639",
            pal,
        );
        citation_item(
            ui,
            "Casiez, G., Vogel, D., Balakrishnan, R., & Cockburn, A. (2008) — HCI, 23(3), 215-250",
            "The Impact of Control-Display Gain on User Performance in Pointing Tasks ([0.2, 5.0] bounds & ergonomic gain curves).",
            "DOI: 10.1080/07370020802278163",
            pal,
        );
        citation_item(
            ui,
            "MacKenzie, I. S. (1992) & ISO 9241-411:2012",
            "Fitts' law as a research and design tool in HCI & multi-directional pointing evaluation.",
            "DOI: 10.1207/s15327051hci0701_3",
            pal,
        );
        citation_item(
            ui,
            "Wobbrock, J. O., & Gajos, K. Z. (2008) & Feys et al. (2001)",
            "Motor-impairment submovement modeling & intention tremor attenuation (ACM TACCESS 1(1) / JRRD 38(2)).",
            "DOI: 10.1145/1361203.1361207",
            pal,
        );

        ui.separator();

        // Section 6
        readme_heading(ui, IconKind::Shield, "6. What Could Go Wrong & Hardware Limitations", pal);
        bullet(ui, "Specular / Glass Dropouts: If an optical sensor fails to image the desk and emits 0 raw counts, software cannot fabricate lost motion. Use a thin matte card or desk mat if spin-outs occur.", pal);
        bullet(ui, "Global CPI Scale Unobservability: Software-only calibration measures relative directional/speed anisotropy (e.g., Y/X or tilt), not true physical centimeters without a known physical ruler span.", pal);
        bullet(ui, "Grip Angle Confounding: Tilting your wrist while calibrating produces cross-track drift identical to table rotation; hold your mouse with your natural everyday grip.", pal);
        bullet(ui, "Tier 2 Cardinal Projection vs. Tier 1 Polar Bins: Signed rawaccel.sys approximates the 16-bin curve using rotation + Y/X, L/R, U/D multipliers and speed curves; sharp diagonal notches only apply fully in Tier 1.", pal);
        bullet(ui, "Anti-Cheat & Driver Notes: Tier 2 requires RawAccel driver installation + Windows reboot. Tier 1 requires no driver but auto-pauses when anti-cheat processes run.", pal);
        bullet(ui, "Emergency Abort: Press Ctrl+Alt+Esc globally or click Deactivate at any time to immediately revert output to 1.0x Normal.", pal);
    });
}

fn readme_heading(ui: &mut egui::Ui, icon: IconKind, title: &str, pal: &Palette) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let (irec, _) = ui.allocate_exact_size(egui::vec2(17.0, 17.0), egui::Sense::hover());
        paint_icon(ui.painter(), irec.center(), 15.0, icon, pal.accent_main);
        ui.label(RichText::new(title).strong().heading());
    });
    ui.add_space(4.0);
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
