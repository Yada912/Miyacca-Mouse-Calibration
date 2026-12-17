use crate::style::Palette;
use eframe::egui::{self, Color32, CornerRadius, Pos2, Rect, Sense, Stroke, Vec2 as EguiVec2};
use miyacca_core::{PolarGainCurve, SurfaceProfile, BINS};

/// Draws a 16-bin polar surface fingerprint comparing Raw Surface vs Calibrated Output vs 1.0x Normal,
/// plus a live side-by-side raw vs calibrated trail pad.
pub fn draw_polar_and_pad(
    ui: &mut egui::Ui,
    profile: &SurfaceProfile,
    pal: &Palette,
    raw_trail: &[(f32, f32)],
    cal_trail: &[(f32, f32)],
    show_captions: bool,
) {
    let avail_w = ui.available_width().max(260.0);
    let radar_size = (avail_w * 0.56).clamp(160.0, 250.0);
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
        ui.add_space(4.0);
        ui.horizontal_wrapped(|ui| {
            legend_dot(ui, pal.text_muted, "1.0x Normal Ring");
            ui.add_space(8.0);
            legend_dot(ui, pal.accent_warn, "Raw Surface");
            ui.add_space(8.0);
            legend_dot(ui, pal.accent_main, "Calibrated Output");
        });
    }
}

fn draw_polar_radar(ui: &mut egui::Ui, profile: &SurfaceProfile, pal: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    let painter = ui.painter_at(rect);
    let center = rect.center();
    let max_r = (size * 0.42).max(40.0);
    let norm_r = max_r * 0.68;

    // Subtle concentric rings (0.5x, 1.0x normal, 1.4x).
    painter.circle_stroke(center, norm_r * 0.5, Stroke::new(0.7_f32, pal.border));
    draw_dashed_circle(
        &painter,
        center,
        norm_r,
        Stroke::new(1.2_f32, pal.text_muted),
    );
    painter.circle_stroke(center, max_r, Stroke::new(0.7_f32, pal.border));

    // Crosshairs for N/S/E/W.
    painter.line_segment(
        [
            Pos2::new(center.x - max_r, center.y),
            Pos2::new(center.x + max_r, center.y),
        ],
        Stroke::new(0.7_f32, pal.border),
    );
    painter.line_segment(
        [
            Pos2::new(center.x, center.y - max_r),
            Pos2::new(center.x, center.y + max_r),
        ],
        Stroke::new(0.7_f32, pal.border),
    );

    // Raw surface response polygon (warning tint).
    let mut raw_pts = Vec::with_capacity(BINS);
    let mut cal_pts = Vec::with_capacity(BINS);
    for i in 0..BINS {
        let theta = PolarGainCurve::bin_angle_rad(i) as f32;
        let raw_val = (profile.measured_raw_bins[i] as f32).clamp(0.25, 1.6);
        let cal_val = (raw_val * (profile.polar.gains[i] as f32) * (profile.global_gain as f32))
            .clamp(0.25, 1.6);

        raw_pts.push(Pos2::new(
            center.x + theta.cos() * norm_r * raw_val,
            center.y + theta.sin() * norm_r * raw_val,
        ));
        cal_pts.push(Pos2::new(
            center.x + theta.cos() * norm_r * cal_val,
            center.y + theta.sin() * norm_r * cal_val,
        ));
    }

    painter.add(egui::Shape::closed_line(
        raw_pts,
        Stroke::new(1.8_f32, pal.accent_warn),
    ));
    painter.add(egui::Shape::closed_line(
        cal_pts,
        Stroke::new(2.2_f32, pal.accent_main),
    ));
}

fn draw_live_comparison_pad(
    ui: &mut egui::Ui,
    pal: &Palette,
    w: f32,
    h: f32,
    raw_trail: &[(f32, f32)],
    cal_trail: &[(f32, f32)],
    show_captions: bool,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), Sense::hover());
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
            egui::Align2::LEFT_TOP,
            "RAW",
            egui::FontId::proportional(10.5),
            pal.accent_warn,
        );
        painter.text(
            Pos2::new(bot_rect.left() + 8.0, bot_rect.top() + 6.0),
            egui::Align2::LEFT_TOP,
            "CALIBRATED",
            egui::FontId::proportional(10.5),
            pal.accent_main,
        );
    }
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

fn legend_dot(ui: &mut egui::Ui, color: Color32, text: &str) {
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(10.0, 10.0), Sense::hover());
        ui.painter().circle_filled(rect.center(), 4.0, color);
        ui.small(text);
    });
}
