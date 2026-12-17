use crate::style::Palette;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2,
};
use miyacca_core::{diff_summary, PolarGainCurve, SurfaceProfile, BINS};

/// Renders a scientific, axis-labeled 16-bin Polar Surface Fingerprint + live comparison pad.
pub fn draw_polar_and_pad(
    ui: &mut egui::Ui,
    profile: &SurfaceProfile,
    pal: &Palette,
    raw_trail: &[(f32, f32)],
    cal_trail: &[(f32, f32)],
    show_captions: bool,
) {
    let avail_w = ui.available_width().max(280.0);
    let radar_size = (avail_w * 0.58).clamp(200.0, 290.0);
    let pad_w = (avail_w - radar_size - 12.0).max(120.0);

    ui.horizontal_top(|ui| {
        draw_polar_radar(ui, profile, pal, radar_size);
        ui.add_space(6.0);
        draw_live_comparison_pad(
            ui,
            pal,
            pad_w,
            radar_size,
            raw_trail,
            cal_trail,
            show_captions,
        );
    });

    if show_captions {
        let diff = diff_summary(profile);
        ui.add_space(5.0);
        ui.horizontal_wrapped(|ui| {
            legend_dot(ui, pal.text_muted, "1.0x Normal")
                .on_hover_text("Dashed 1.0x ring: ideal uniform cursor speed in every direction.");
            ui.add_space(6.0);
            legend_dot(ui, pal.accent_warn, "Raw Surface")
                .on_hover_text("Measured physical surface tracking before compensation. Dips inward where the surface drags or drops sensor counts.");
            ui.add_space(6.0);
            legend_dot(ui, pal.accent_main, "Calibrated Output")
                .on_hover_text("Net cursor response after applying Miyacca's directional gain curve—hugs the 1.0x Normal ring.");
            ui.add_space(10.0);
            ui.small(
                egui::RichText::new(format!(
                    "Spread: {:.1}%  |  Zone Consistency: {:.0}%  |  Jitter: {:.0}  |  Speed Comp: {:+.0}%",
                    diff.directional_variance_pct,
                    diff.zone_consistency_pct,
                    diff.jitter_score,
                    diff.speed_comp_pct
                ))
                .color(pal.text_muted),
            )
            .on_hover_text(
                "Spread: max directional speed variance across 360 deg.\nZone Consistency: uniformity across all 3x3 desk regions (100% = completely even surface).\nJitter: resting/low-speed sensor shimmer score.\nSpeed Comp: boost applied during fast flicks to counter sensor drop-off.",
            );
        });
    }
}

/// Renders a crisp miniature surface fingerprint suitable for Preset Cards.
pub fn draw_polar_mini(ui: &mut egui::Ui, profile: &SurfaceProfile, pal: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let norm_r = size * 0.31;

    painter.circle_stroke(center, norm_r * 0.5, Stroke::new(0.6_f32, pal.border));
    draw_dashed_circle(
        &painter,
        center,
        norm_r,
        Stroke::new(0.9_f32, pal.text_muted),
    );

    let mut raw_pts = Vec::with_capacity(BINS);
    let mut cal_pts = Vec::with_capacity(BINS);
    for i in 0..BINS {
        let theta = PolarGainCurve::bin_angle_rad(i) as f32;
        let raw_val = (profile.measured_raw_bins[i] as f32).clamp(0.35, 1.5);
        let cal_val = (raw_val * (profile.polar.gains[i] as f32) * (profile.global_gain as f32))
            .clamp(0.35, 1.5);
        raw_pts.push(Pos2::new(
            center.x + theta.cos() * norm_r * raw_val,
            center.y + theta.sin() * norm_r * raw_val,
        ));
        cal_pts.push(Pos2::new(
            center.x + theta.cos() * norm_r * cal_val,
            center.y + theta.sin() * norm_r * cal_val,
        ));
    }

    paint_radial_fill(
        &painter,
        center,
        &raw_pts,
        pal.accent_warn.gamma_multiply(0.16),
    );
    painter.add(egui::Shape::closed_line(
        raw_pts,
        Stroke::new(1.3_f32, pal.accent_warn),
    ));
    painter.add(egui::Shape::closed_line(
        cal_pts,
        Stroke::new(1.6_f32, pal.accent_main),
    ));
}

fn draw_polar_radar(ui: &mut egui::Ui, profile: &SurfaceProfile, pal: &Palette, size: f32) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let max_scale = 1.5_f32;
    let outer_r = (size * 0.36).max(48.0);
    let unit_r = outer_r / max_scale;

    // Scale rings: 0.5x, 0.75x, 1.0x (dashed Normal reference), 1.25x, 1.5x.
    for &(scale, dashed) in &[
        (0.5_f32, false),
        (0.75, false),
        (1.0, true),
        (1.25, false),
        (1.5, false),
    ] {
        let r = unit_r * scale;
        if dashed {
            draw_dashed_circle(&painter, center, r, Stroke::new(1.2_f32, pal.text_muted));
        } else {
            painter.circle_stroke(center, r, Stroke::new(0.7_f32, pal.border));
        }
    }

    // Diagonal + cardinal radial spokes.
    for k in 0..4 {
        let a = (k as f32) * std::f32::consts::FRAC_PI_4;
        let dir = EguiVec2::new(a.cos(), a.sin());
        painter.line_segment(
            [center - dir * outer_r, center + dir * outer_r],
            Stroke::new(0.7_f32, pal.border),
        );
    }

    // Scale tick labels along 315° diagonal (-45°).
    let tick_dir = EguiVec2::new(0.707_f32, -0.707_f32);
    for &(scale, lbl) in &[(0.5_f32, "0.5x"), (1.0, "1.0x"), (1.5, "1.5x")] {
        let p = center + tick_dir * (unit_r * scale);
        painter.text(
            p + EguiVec2::new(3.0, -3.0),
            Align2::LEFT_BOTTOM,
            lbl,
            FontId::monospace(9.5),
            pal.text_muted,
        );
    }

    // Axis labels + cardinal gain readouts.
    let diff = diff_summary(profile);
    let label_r = outer_r + 14.0;
    let axis_specs = [
        (
            0.0_f32,
            format!("+X {:.2}x", diff.gain_right),
            Align2::LEFT_CENTER,
        ),
        (
            std::f32::consts::FRAC_PI_2,
            format!("+Y {:.2}x", diff.gain_down),
            Align2::CENTER_TOP,
        ),
        (
            std::f32::consts::PI,
            format!("-X {:.2}x", diff.gain_left),
            Align2::RIGHT_CENTER,
        ),
        (
            -std::f32::consts::FRAC_PI_2,
            format!("-Y {:.2}x", diff.gain_up),
            Align2::CENTER_BOTTOM,
        ),
    ];
    for (ang, text, align) in axis_specs {
        let p = center + EguiVec2::new(ang.cos(), ang.sin()) * label_r;
        painter.text(p, align, text, FontId::monospace(10.0), pal.text_primary);
    }

    // Polygons for Raw Surface and Calibrated Output.
    let mut raw_pts = Vec::with_capacity(BINS);
    let mut cal_pts = Vec::with_capacity(BINS);
    for i in 0..BINS {
        let theta = PolarGainCurve::bin_angle_rad(i) as f32;
        let raw_val = (profile.measured_raw_bins[i] as f32).clamp(0.25, max_scale);
        let cal_val = (raw_val * (profile.polar.gains[i] as f32) * (profile.global_gain as f32))
            .clamp(0.25, max_scale);
        raw_pts.push(Pos2::new(
            center.x + theta.cos() * unit_r * raw_val,
            center.y + theta.sin() * unit_r * raw_val,
        ));
        cal_pts.push(Pos2::new(
            center.x + theta.cos() * unit_r * cal_val,
            center.y + theta.sin() * unit_r * cal_val,
        ));
    }

    paint_radial_fill(
        &painter,
        center,
        &raw_pts,
        pal.accent_warn.gamma_multiply(0.14),
    );
    paint_radial_fill(
        &painter,
        center,
        &cal_pts,
        pal.accent_main.gamma_multiply(0.10),
    );
    painter.add(egui::Shape::closed_line(
        raw_pts.clone(),
        Stroke::new(1.8_f32, pal.accent_warn),
    ));
    painter.add(egui::Shape::closed_line(
        cal_pts.clone(),
        Stroke::new(2.1_f32, pal.accent_main),
    ));

    // Interactive hover bin inspection.
    if let Some(hover_pos) = resp.hover_pos() {
        let v = hover_pos - center;
        if v.length() <= outer_r + 12.0 {
            let theta = v.y.atan2(v.x) as f64;
            let wrapped = (theta + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU);
            let bin = ((wrapped / std::f64::consts::TAU * BINS as f64).round() as usize) % BINS;
            let bin_ang_deg = PolarGainCurve::bin_angle_rad(bin).to_degrees();
            let raw_v = profile.measured_raw_bins[bin];
            let gain_v = profile.polar.gains[bin] * profile.global_gain;
            let drift_v = profile.polar.angle_offsets_deg[bin];

            painter.line_segment(
                [center, cal_pts[bin]],
                Stroke::new(1.3_f32, pal.text_primary),
            );
            painter.circle_filled(raw_pts[bin], 3.5_f32, pal.accent_warn);
            painter.circle_filled(cal_pts[bin], 4.0_f32, pal.accent_main);

            resp.on_hover_text(format!(
                "Angle: {bin_ang_deg:.0}°\nRaw Surface: {raw_v:.2}x\nCompensation: {gain_v:.2}x\nNet Output: {:.2}x\nAxis Drift: {drift_v:+.1}°",
                raw_v * gain_v
            ));
        }
    }
}

fn paint_radial_fill(painter: &PainterLike, center: Pos2, pts: &[Pos2], fill: Color32) {
    if pts.len() < 3 {
        return;
    }
    for i in 0..pts.len() {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % pts.len()];
        painter.add(egui::Shape::convex_polygon(
            vec![center, p0, p1],
            fill,
            Stroke::NONE,
        ));
    }
}

type PainterLike = egui::Painter;

fn draw_live_comparison_pad(
    ui: &mut egui::Ui,
    pal: &Palette,
    w: f32,
    h: f32,
    raw_trail: &[(f32, f32)],
    cal_trail: &[(f32, f32)],
    show_captions: bool,
) {
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(w, h), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        CornerRadius::same(6),
        pal.bg_panel,
        Stroke::new(1.0_f32, pal.border),
        egui::StrokeKind::Inside,
    );

    let mid_y = rect.center().y;
    painter.line_segment(
        [
            Pos2::new(rect.left() + 8.0, mid_y),
            Pos2::new(rect.right() - 8.0, mid_y),
        ],
        Stroke::new(0.8_f32, pal.border),
    );

    let top_rect = Rect::from_min_max(rect.min, Pos2::new(rect.right(), mid_y));
    let bot_rect = Rect::from_min_max(Pos2::new(rect.left(), mid_y), rect.max);

    draw_trail_in_box(&painter, top_rect, raw_trail, pal.accent_warn);
    draw_trail_in_box(&painter, bot_rect, cal_trail, pal.accent_main);

    if show_captions {
        painter.text(
            Pos2::new(top_rect.left() + 8.0, top_rect.top() + 6.0),
            Align2::LEFT_TOP,
            "RAW DELTA",
            FontId::monospace(10.0),
            pal.accent_warn,
        );
        painter.text(
            Pos2::new(bot_rect.left() + 8.0, bot_rect.top() + 6.0),
            Align2::LEFT_TOP,
            "CALIBRATED",
            FontId::monospace(10.0),
            pal.accent_main,
        );
    }

    resp.on_hover_text(
        "Live Comparison Pad:\nTop (amber): Raw hardware sensor deltas directly from WM_INPUT.\nBottom (accent): Compensated movement after Surface Calibration + Motion Style.",
    );
}

fn draw_trail_in_box(
    painter: &egui::Painter,
    box_rect: Rect,
    trail: &[(f32, f32)],
    color: Color32,
) {
    if trail.len() < 2 {
        return;
    }
    let c = box_rect.center();
    let rx = (box_rect.width() * 0.42).max(12.0);
    let ry = (box_rect.height() * 0.38).max(10.0);
    let pts: Vec<Pos2> = trail
        .iter()
        .map(|&(x, y)| Pos2::new(c.x + x * rx, c.y + y * ry))
        .collect();
    painter.add(egui::Shape::line(pts, Stroke::new(1.8_f32, color)));
}

fn draw_dashed_circle(painter: &egui::Painter, center: Pos2, radius: f32, stroke: Stroke) {
    let segs = 36;
    for i in (0..segs).step_by(2) {
        let a0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
        let a1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
        let p0 = center + EguiVec2::new(a0.cos(), a0.sin()) * radius;
        let p1 = center + EguiVec2::new(a1.cos(), a1.sin()) * radius;
        painter.line_segment([p0, p1], stroke);
    }
}

fn legend_dot(ui: &mut egui::Ui, color: Color32, text: &str) -> egui::Response {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0_f32, color);
        ui.small(text);
    })
    .response
}
