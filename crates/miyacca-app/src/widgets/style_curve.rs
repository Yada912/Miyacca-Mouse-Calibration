use crate::style::Palette;
use eframe::egui::{self, Align2, CornerRadius, FontId, Pos2, Rect, Sense, Stroke};
use miyacca_core::MotionStyle;

/// Miniature speed-to-multiplier curve for Motion Style cards.
pub fn draw_style_curve_mini(
    ui: &mut egui::Ui,
    style: &MotionStyle,
    pal: &Palette,
    w: f32,
    h: f32,
) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), Sense::hover());
    let painter = ui.painter_at(rect);
    painter.rect(
        rect,
        CornerRadius::same(5),
        pal.bg_panel,
        Stroke::new(0.8_f32, pal.border),
        egui::StrokeKind::Inside,
    );

    let y_1x = map_y(1.0, rect);
    painter.line_segment(
        [
            Pos2::new(rect.left() + 4.0, y_1x),
            Pos2::new(rect.right() - 4.0, y_1x),
        ],
        Stroke::new(0.7_f32, pal.text_muted.gamma_multiply(0.5)),
    );

    let steps = 24;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let speed = (i as f64 / steps as f64) * 18.0;
            let mult = style.eval_speed_multiplier(speed);
            Pos2::new(map_x(speed, rect), map_y(mult, rect))
        })
        .collect();
    painter.add(egui::Shape::line(
        pts,
        Stroke::new(1.7_f32, pal.accent_main),
    ));
}

/// Interactive velocity transfer curve graph with labeled axes and hover explanations.
pub fn draw_style_curve_full(
    ui: &mut egui::Ui,
    style: &MotionStyle,
    pal: &Palette,
    size: egui::Vec2,
) {
    let (rect, resp) = ui.allocate_exact_size(size, Sense::hover());
    let painter = ui.painter_at(rect);

    painter.rect(
        rect,
        CornerRadius::same(8),
        pal.bg_panel,
        Stroke::new(1.0_f32, pal.border),
        egui::StrokeKind::Inside,
    );

    let plot = rect.shrink2(egui::vec2(34.0, 22.0));
    if plot.width() <= 20.0 || plot.height() <= 20.0 {
        return;
    }

    // Horizontal multiplier guides (0.5x, 1.0x, 1.5x, 2.0x).
    for &m in &[0.5_f64, 1.0, 1.5, 2.0] {
        let y = map_y(m, plot);
        let is_one = (m - 1.0).abs() < 0.01;
        painter.line_segment(
            [Pos2::new(plot.left(), y), Pos2::new(plot.right(), y)],
            Stroke::new(
                if is_one { 1.1_f32 } else { 0.6_f32 },
                if is_one { pal.text_muted } else { pal.border },
            ),
        );
        painter.text(
            Pos2::new(plot.left() - 4.0, y),
            Align2::RIGHT_CENTER,
            format!("{m:.1}x"),
            FontId::monospace(9.5),
            pal.text_muted,
        );
    }

    // Vertical speed guides (0, 6, 12, 18 cnt/ms).
    for &s in &[0.0_f64, 6.0, 12.0, 18.0] {
        let x = map_x(s, plot);
        painter.line_segment(
            [Pos2::new(x, plot.top()), Pos2::new(x, plot.bottom())],
            Stroke::new(0.6_f32, pal.border),
        );
        painter.text(
            Pos2::new(x, plot.bottom() + 4.0),
            Align2::CENTER_TOP,
            format!("{s:.0}"),
            FontId::monospace(9.5),
            pal.text_muted,
        );
    }

    painter.text(
        Pos2::new(plot.center().x, rect.bottom() - 2.0),
        Align2::CENTER_BOTTOM,
        "Mouse Speed (counts / ms)",
        FontId::proportional(10.0),
        pal.text_muted,
    );

    let steps = 48;
    let pts: Vec<Pos2> = (0..=steps)
        .map(|i| {
            let speed = (i as f64 / steps as f64) * 18.0;
            let mult = style.eval_speed_multiplier(speed);
            Pos2::new(map_x(speed, plot), map_y(mult, plot))
        })
        .collect();
    painter.add(egui::Shape::line(
        pts,
        Stroke::new(2.1_f32, pal.accent_main),
    ));

    if let Some(hp) = resp.hover_pos() {
        if plot.contains(hp) {
            let speed = (((hp.x - plot.left()) / plot.width()) as f64 * 18.0).clamp(0.0, 18.0);
            let mult = style.eval_speed_multiplier(speed);
            let dot_pos = Pos2::new(map_x(speed, plot), map_y(mult, plot));
            painter.line_segment(
                [
                    Pos2::new(dot_pos.x, plot.top()),
                    Pos2::new(dot_pos.x, plot.bottom()),
                ],
                Stroke::new(1.0_f32, pal.text_muted),
            );
            painter.circle_filled(dot_pos, 4.5_f32, pal.accent_main);

            let feel = if speed < 3.5 {
                "Slow micro-aim / detail control zone."
            } else if speed < 10.0 {
                "Normal desktop & medium tracking speed."
            } else {
                "Fast flick / multi-monitor sweep speed."
            };
            resp.on_hover_text(format!(
                "Input Speed: {speed:.1} cnt/ms\nOutput Multiplier: {mult:.2}x\nSmoothing Added: +{:.0}% | Deadzone Added: +{:.2}\n\n{feel}",
                style.smoothing_add * 100.0,
                style.deadzone_add
            ));
        }
    }
}

fn map_x(speed: f64, rect: Rect) -> f32 {
    let t = (speed / 18.0).clamp(0.0, 1.0) as f32;
    rect.left() + t * rect.width()
}

fn map_y(mult: f64, rect: Rect) -> f32 {
    let t = ((mult - 0.4) / 1.8).clamp(0.0, 1.0) as f32;
    rect.bottom() - t * rect.height()
}
