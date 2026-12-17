use crate::branding;
use crate::style::{
    apply_theme_to_ctx, discover_system_fonts, paint_background_image, root_frame, BgImageCache,
    FontManager, Palette,
};
use crate::views::about::render_about;
use crate::views::calibrate::{finalize_named, render_calibrate, CalibrateAction, CalibrateState};
use crate::views::dashboard::{render_dashboard, DashboardAction, DashboardContext};
use crate::views::profiles::{render_profiles, ProfilesAction, ProfilesSubTab, ProfilesViewState};
use crate::views::theme_editor::{render_theme_editor, ThemeEditorState};
use crate::widgets::icons::{icon_pill_button, paint_icon, IconKind, PillStyle};
use eframe::egui::{self, Key, RichText, ViewportCommand};
use miyacca_core::{
    AppConfig, ArenaSize, CalibrationPath, MicroDriftOffset, MotionProcessor, MouseDeviceSpec,
    PassiveMicroDriftTracker, SurfaceProfile, ThemeMode, TrackingStepOutcome, UiThemePreset,
};
use miyacca_platform::{
    active_app::current_foreground_app, devices::enumerate_mice,
    hook_backend::is_kill_switch_pressed, raw_input::spawn_raw_input_listener, BackendManager,
    RawMouseSample,
};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Calibrate,
    ProfilesAndStyles,
    AppStyling,
    About,
}

struct TrayHandles {
    _tray: TrayIcon,
    show_id: MenuId,
    deactivate_id: MenuId,
    calibrate_id: MenuId,
    quit_id: MenuId,
}

pub struct MiyaccaApp {
    config: AppConfig,
    backend: BackendManager,
    devices: Vec<MouseDeviceSpec>,
    raw_rx: Receiver<RawMouseSample>,
    preview_processor: MotionProcessor,
    raw_trail: Vec<(f32, f32)>,
    cal_trail: Vec<(f32, f32)>,
    raw_pos: (f32, f32),
    cal_pos: (f32, f32),
    raw_speed_cps: f64,
    active_tab: Tab,
    cal_state: CalibrateState,
    profiles_state: ProfilesViewState,
    theme_state: ThemeEditorState,
    last_app_poll: Instant,
    active_app_label: String,
    last_matched_rule_id: Option<String>,
    recent_apps: Vec<String>,
    tray: Option<TrayHandles>,
    window_visible: bool,
    last_error: Option<String>,
    was_cal_recording: bool,
    last_frame_instant: Instant,
    frame_raw_dx: f64,
    frame_raw_dy: f64,
    applied_fullscreen: bool,
    logo_tex: egui::TextureHandle,
    system_fonts: Vec<(String, PathBuf)>,
    font_mgr: FontManager,
    bg_cache: BgImageCache,
    micro_drift: PassiveMicroDriftTracker,
    last_drift_push: Instant,
}

impl MiyaccaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = load_config();
        if let Some(cp) = config.custom_paths.first().cloned() {
            let _ = &cp;
        }
        let effective = config.effective_profile();
        let mut backend = BackendManager::new(
            config.backend_preference,
            config.rawaccel_writer_path.clone(),
            config.anti_cheat_watchlist.clone(),
        );
        backend.enabled = config.any_compensation_active();
        if backend.enabled {
            let _ = backend.apply(&effective, config.selected_device_id.as_deref());
        } else {
            let _ = backend.disable();
        }

        let devices = enumerate_mice();
        let raw_rx = spawn_raw_input_listener();
        let preview_processor = MotionProcessor::new(effective);

        let system_fonts = discover_system_fonts();
        let mut font_mgr = FontManager::default();
        font_mgr.sync(&cc.egui_ctx, &config.active_theme, &system_fonts);
        apply_theme_to_ctx(&config.active_theme, &cc.egui_ctx);

        let mut bg_cache = BgImageCache::default();
        bg_cache.sync(
            &cc.egui_ctx,
            config.active_theme.colors.background_image_path.as_deref(),
        );

        let logo_tex = branding::load_logo_texture(&cc.egui_ctx);
        let tray = build_tray().ok();

        let mut cal_state = CalibrateState::default();
        if let Some(cp) = config.custom_paths.first().cloned() {
            cal_state.draft_custom = cp.clone();
            cal_state.params.custom_path = Some(cp);
            cal_state.session = miyacca_core::CalibrationSession::new(cal_state.params.clone());
        }

        Self {
            config,
            backend,
            devices,
            raw_rx,
            preview_processor,
            raw_trail: Vec::with_capacity(96),
            cal_trail: Vec::with_capacity(96),
            raw_pos: (0.0, 0.0),
            cal_pos: (0.0, 0.0),
            raw_speed_cps: 0.0,
            active_tab: Tab::Dashboard,
            cal_state,
            profiles_state: ProfilesViewState::default(),
            theme_state: ThemeEditorState::default(),
            last_app_poll: Instant::now() - Duration::from_secs(2),
            active_app_label: String::new(),
            last_matched_rule_id: None,
            recent_apps: Vec::new(),
            tray,
            window_visible: true,
            last_error: None,
            was_cal_recording: false,
            last_frame_instant: Instant::now(),
            frame_raw_dx: 0.0,
            frame_raw_dy: 0.0,
            applied_fullscreen: false,
            logo_tex,
            system_fonts,
            font_mgr,
            bg_cache,
            micro_drift: PassiveMicroDriftTracker::new(),
            last_drift_push: Instant::now() - Duration::from_secs(2),
        }
    }

    fn runtime_effective_profile(&self) -> SurfaceProfile {
        let base = self.config.effective_profile();
        if self.config.passive_micro_drift_enabled
            && !self.cal_state.recording
            && self.config.any_compensation_active()
        {
            self.micro_drift.offset().apply_ephemeral(&base)
        } else {
            base
        }
    }

    fn apply_runtime_profile(&mut self, persist_config: bool) {
        let effective = self.runtime_effective_profile();
        let active_any = self.config.any_compensation_active() && !self.cal_state.recording;
        self.preview_processor.set_profile(if active_any {
            effective.clone()
        } else {
            SurfaceProfile::normal_baseline()
        });
        self.backend.enabled = active_any;
        self.backend.preference = self.config.backend_preference;
        let res = if active_any {
            self.backend
                .apply(&effective, self.config.selected_device_id.as_deref())
        } else {
            self.backend.disable()
        };
        if let Err(e) = res {
            self.last_error = Some(e);
        } else {
            self.last_error = None;
        }
        if persist_config {
            save_config(&self.config);
        }
    }

    fn apply_active_profile(&mut self) {
        self.apply_runtime_profile(true);
    }

    fn deactivate_all(&mut self) {
        self.config.enabled = false;
        self.config.style_enabled = false;
        self.cal_state.recording = false;
        self.micro_drift.reset();
        self.apply_active_profile();
    }

    fn poll_raw_input(&mut self) {
        let mut got_any = false;
        let mut drift_changed = false;
        self.frame_raw_dx = 0.0;
        self.frame_raw_dy = 0.0;
        let observe_drift = self.config.passive_micro_drift_enabled
            && !self.cal_state.recording
            && self.config.any_compensation_active();

        while let Ok(sample) = self.raw_rx.try_recv() {
            got_any = true;
            self.frame_raw_dx += sample.dx as f64;
            self.frame_raw_dy += sample.dy as f64;

            if observe_drift
                && self
                    .micro_drift
                    .observe(sample.dx as f64, sample.dy as f64, sample.dt_ms)
            {
                drift_changed = true;
            }

            let mag = ((sample.dx * sample.dx + sample.dy * sample.dy) as f64).sqrt();
            let inst_cps = mag / (sample.dt_ms.max(0.5) / 1000.0);
            self.raw_speed_cps = self.raw_speed_cps * 0.7 + inst_cps * 0.3;

            self.raw_pos.0 = (self.raw_pos.0 + sample.dx as f32 * 0.004).clamp(-0.95, 0.95);
            self.raw_pos.1 = (self.raw_pos.1 + sample.dy as f32 * 0.004).clamp(-0.95, 0.95);
            push_trail(&mut self.raw_trail, self.raw_pos);

            let cal_v = self.preview_processor.process_float(
                sample.dx as f64,
                sample.dy as f64,
                sample.dt_ms,
            );
            self.cal_pos.0 = (self.cal_pos.0 + cal_v.x as f32 * 0.004).clamp(-0.95, 0.95);
            self.cal_pos.1 = (self.cal_pos.1 + cal_v.y as f32 * 0.004).clamp(-0.95, 0.95);
            push_trail(&mut self.cal_trail, self.cal_pos);
        }
        if !got_any {
            self.raw_speed_cps *= 0.92;
        }
        if drift_changed && self.last_drift_push.elapsed() >= Duration::from_millis(1200) {
            self.last_drift_push = Instant::now();
            self.apply_runtime_profile(false);
        }
    }

    fn handle_calibration_shortcuts(&mut self, ctx: &egui::Context) {
        if self.active_tab != Tab::Calibrate || ctx.wants_keyboard_input() {
            return;
        }
        let (space, r_key, f_key, esc, enter, k1, k2, k3, k4, k5, k6, k7) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space),
                i.key_pressed(Key::R),
                i.key_pressed(Key::F),
                i.key_pressed(Key::Escape),
                i.key_pressed(Key::Enter),
                i.key_pressed(Key::Num1),
                i.key_pressed(Key::Num2),
                i.key_pressed(Key::Num3),
                i.key_pressed(Key::Num4),
                i.key_pressed(Key::Num5),
                i.key_pressed(Key::Num6),
                i.key_pressed(Key::Num7),
            )
        });

        if space {
            if self.cal_state.session.is_complete() {
                self.cal_state.reset_session();
                self.cal_state.session.start_with_countdown();
                self.cal_state.recording = true;
            } else if self.cal_state.recording {
                self.cal_state.session.pause();
                self.cal_state.recording = false;
            } else {
                self.cal_state.editing_custom_path = false;
                self.cal_state.session.start_with_countdown();
                self.cal_state.recording = true;
            }
        }
        if r_key {
            self.cal_state.reset_session();
        }
        if f_key {
            self.cal_state.editing_custom_path = false;
            self.cal_state.fullscreen_active = !self.cal_state.fullscreen_active;
            self.cal_state.params.arena_size = if self.cal_state.fullscreen_active {
                ArenaSize::FullScreen
            } else {
                ArenaSize::Partial
            };
        }
        if esc && self.cal_state.fullscreen_active {
            self.cal_state.fullscreen_active = false;
            self.cal_state.params.arena_size = ArenaSize::Partial;
        }
        for (pressed, path) in [
            (k1, CalibrationPath::FullSuite),
            (k2, CalibrationPath::OrbitalLoop),
            (k3, CalibrationPath::PointToPointSnap),
            (k4, CalibrationPath::EightWayStar),
            (k5, CalibrationPath::MultiZoneGrid),
            (k6, CalibrationPath::SpeedRamp),
            (k7, CalibrationPath::Custom),
        ] {
            if pressed {
                self.cal_state.set_path(path);
            }
        }
        if enter && self.cal_state.session.can_finish() {
            let baseline = self.config.baseline_counts_per_ref;
            self.cal_state.compute_preview(baseline);
            if let Some(prof) = self.cal_state.preview_profile.clone() {
                let saved = finalize_named(
                    &prof,
                    &self.cal_state.profile_name,
                    &self.cal_state.profile_desc,
                );
                self.save_and_activate_profile(saved);
            }
        }
    }

    fn save_and_activate_profile(&mut self, prof: SurfaceProfile) {
        let id = prof.id.clone();
        if let Some(existing) = self.config.profiles.iter_mut().find(|p| p.id == id) {
            *existing = prof;
        } else {
            self.config.profiles.push(prof);
        }
        self.config.active_profile_id = id;
        self.config.enabled = true;
        self.cal_state.recording = false;
        self.cal_state.fullscreen_active = false;
        self.cal_state.params.arena_size = ArenaSize::Partial;
        self.active_tab = Tab::Dashboard;
        self.apply_active_profile();
    }

    fn poll_foreground_app(&mut self) {
        if self.last_app_poll.elapsed() < Duration::from_millis(350) {
            return;
        }
        self.last_app_poll = Instant::now();
        self.backend.refresh_safety();

        if let Some(info) = current_foreground_app() {
            self.active_app_label = info.process_name.clone();
            if !self
                .recent_apps
                .iter()
                .any(|p| p.eq_ignore_ascii_case(&info.process_name))
            {
                self.recent_apps.insert(0, info.process_name.clone());
                self.recent_apps.truncate(8);
            }

            if let Some(rule) = self
                .config
                .match_app_rule(&info.process_name, &info.window_title)
                .cloned()
            {
                if self.last_matched_rule_id.as_deref() != Some(rule.id.as_str()) {
                    self.last_matched_rule_id = Some(rule.id.clone());
                    if self.config.profiles.iter().any(|p| p.id == rule.profile_id)
                        && self.config.active_profile_id != rule.profile_id
                    {
                        self.config.active_profile_id = rule.profile_id.clone();
                        self.apply_active_profile();
                    }
                    if let Some(theme_name) = &rule.theme_preset_name {
                        match theme_name.to_ascii_lowercase().as_str() {
                            "dark" => self.config.active_theme = UiThemePreset::dark(),
                            "light" => self.config.active_theme = UiThemePreset::light(),
                            "transparent" => {
                                self.config.active_theme = UiThemePreset::transparent()
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
    }

    fn poll_tray(&mut self, ctx: &egui::Context) {
        if let Ok(TrayIconEvent::DoubleClick { .. }) = TrayIconEvent::receiver().try_recv() {
            self.window_visible = true;
            ctx.send_viewport_cmd(ViewportCommand::Visible(true));
            ctx.send_viewport_cmd(ViewportCommand::Focus);
        }

        let Some((show_id, deactivate_id, calibrate_id, quit_id)) = self.tray.as_ref().map(|t| {
            (
                t.show_id.clone(),
                t.deactivate_id.clone(),
                t.calibrate_id.clone(),
                t.quit_id.clone(),
            )
        }) else {
            return;
        };

        while let Ok(ev) = MenuEvent::receiver().try_recv() {
            if ev.id == show_id {
                self.window_visible = !self.window_visible;
                ctx.send_viewport_cmd(ViewportCommand::Visible(self.window_visible));
                if self.window_visible {
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
            } else if ev.id == deactivate_id {
                self.deactivate_all();
            } else if ev.id == calibrate_id {
                self.window_visible = true;
                self.active_tab = Tab::Calibrate;
                ctx.send_viewport_cmd(ViewportCommand::Visible(true));
                ctx.send_viewport_cmd(ViewportCommand::Focus);
            } else if ev.id == quit_id {
                let _ = self.backend.disable();
                save_config(&self.config);
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
    }
}

impl eframe::App for MiyaccaApp {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        match self.config.active_theme.mode {
            ThemeMode::Transparent => [0.0, 0.0, 0.0, 0.0],
            ThemeMode::Dark | ThemeMode::Light => {
                let p = Palette::from_theme(&self.config.active_theme);
                [
                    p.bg_primary.r() as f32 / 255.0,
                    p.bg_primary.g() as f32 / 255.0,
                    p.bg_primary.b() as f32 / 255.0,
                    1.0,
                ]
            }
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = Instant::now();
        let dt_sec = now
            .duration_since(self.last_frame_instant)
            .as_secs_f32()
            .clamp(0.001, 0.1);
        self.last_frame_instant = now;

        if is_kill_switch_pressed() && self.config.any_compensation_active() {
            self.deactivate_all();
        }

        self.poll_raw_input();
        self.handle_calibration_shortcuts(ctx);
        self.poll_foreground_app();
        self.poll_tray(ctx);
        self.backend.tick();

        if self.active_tab == Tab::Calibrate && self.cal_state.recording {
            match self.cal_state.session.step_tracking(
                dt_sec,
                self.cal_state.cursor_norm,
                self.frame_raw_dx,
                self.frame_raw_dy,
            ) {
                TrackingStepOutcome::Countdown | TrackingStepOutcome::Running => {}
                TrackingStepOutcome::PausedFalsePositive => {
                    self.cal_state.recording = false;
                }
                TrackingStepOutcome::Completed => {
                    let baseline = self.config.baseline_counts_per_ref;
                    self.cal_state.compute_preview(baseline);
                }
            }
        }

        if self.was_cal_recording != self.cal_state.recording {
            self.was_cal_recording = self.cal_state.recording;
            self.apply_active_profile();
        }

        let want_fullscreen = self.active_tab == Tab::Calibrate && self.cal_state.fullscreen_active;
        if want_fullscreen != self.applied_fullscreen {
            self.applied_fullscreen = want_fullscreen;
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(want_fullscreen));
        }

        ctx.request_repaint_after(Duration::from_millis(if self.cal_state.recording {
            16
        } else {
            33
        }));

        self.font_mgr
            .sync(ctx, &self.config.active_theme, &self.system_fonts);
        self.bg_cache.sync(
            ctx,
            self.config
                .active_theme
                .colors
                .background_image_path
                .as_deref(),
        );
        let pal = apply_theme_to_ctx(&self.config.active_theme, ctx);
        ctx.send_viewport_cmd(ViewportCommand::Decorations(
            !want_fullscreen && self.config.active_theme.geometry.window_decorations,
        ));

        let has_bg_img = self.bg_cache.texture.is_some();
        if let Some(bg_tex) = &self.bg_cache.texture {
            let screen_rect = ctx.screen_rect();
            let bg_painter = ctx.layer_painter(egui::LayerId::background());
            paint_background_image(
                &bg_painter,
                screen_rect,
                bg_tex,
                self.config.active_theme.colors.background_image_opacity,
                self.config.active_theme.colors.window_alpha,
                self.config.active_theme.mode,
            );
        }

        if !want_fullscreen {
            egui::TopBottomPanel::bottom("miyacca_footer")
                .frame(
                    egui::Frame::new()
                        .fill(pal.bg_panel)
                        .stroke(egui::Stroke::new(0.8_f32, pal.border))
                        .inner_margin(egui::Margin::symmetric(12, 5)),
                )
                .show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        let app_txt = if self.active_app_label.is_empty() {
                            "App: —".to_string()
                        } else {
                            format!("App: {}", self.active_app_label)
                        };
                        ui.small(RichText::new(app_txt).color(pal.accent_main))
                            .on_hover_text("Currently focused Windows application (used by Per-App Auto-Switch rules).");
                        ui.small(
                            RichText::new(format!("·  Raw: {:.0} cps", self.raw_speed_cps))
                                .color(pal.text_muted),
                        )
                        .on_hover_text("Live hardware sensor velocity read passively from Windows Raw Input (counts/sec).");
                        if self.config.passive_micro_drift_enabled {
                            let drift_off: MicroDriftOffset = self.micro_drift.offset();
                            ui.small(
                                RichText::new(format!("·  Drift: {}", drift_off.summary()))
                                    .color(pal.accent_main),
                            )
                            .on_hover_text("Passive Continuous Micro-Drift Check: subtle runtime-only nudges applied live without changing saved profiles.");
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.small(RichText::new("v1.0.2").color(pal.text_muted))
                                .on_hover_text("Miyacca Mouse Calibration release build.");
                            ui.small(RichText::new("·").color(pal.text_muted));
                            ui.small(
                                RichText::new("Kill-Switch: Ctrl+Alt+Esc").color(pal.text_primary),
                            )
                            .on_hover_text(
                                "Press Ctrl+Alt+Esc globally at any moment to disable all mouse adjustments immediately.",
                            );
                        });
                    });
                });
        }

        egui::CentralPanel::default()
            .frame(root_frame(&self.config.active_theme, &pal, has_bg_img))
            .show(ctx, |ui| {
                if !want_fullscreen {
                    let nav_res = ui.horizontal(|ui| {
                        ui.add(
                            egui::Image::new(&self.logo_tex)
                                .fit_to_exact_size(egui::vec2(20.0, 20.0))
                                .tint(pal.accent_main),
                        );
                        ui.label(
                            RichText::new("MIYACCA")
                                .strong()
                                .color(pal.accent_main)
                                .heading(),
                        );
                        ui.add_space(10.0);
                        for (tab, icon, label, tip) in [
                            (Tab::Dashboard, IconKind::Radar, "Dashboard", "Overview of surface fingerprint, active profile, Motion Style link, and backend controls."),
                            (Tab::Calibrate, IconKind::Target, "Calibrate", "User-paced Follow-the-Dot calibration arena with 3-2-1 countdown & Savitzky-Golay kinematics."),
                            (
                                Tab::ProfilesAndStyles,
                                IconKind::Layers,
                                "Profiles & Styles",
                                "Manage saved Surface Calibrations, Per-App Auto-Switch Rules, and Layer 2 Motion Styles.",
                            ),
                            (Tab::AppStyling, IconKind::Sliders, "App Styling", "Customize colors, transparency, background image, custom fonts, and panel layout."),
                            (Tab::About, IconKind::Info, "About", "Full README covering methods, Savitzky-Golay/Kalman math, peer-reviewed research, and limitations."),
                        ] {
                            let is_sel = self.active_tab == tab;
                            let fg = if is_sel {
                                pal.accent_main
                            } else {
                                pal.text_primary
                            };
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 4.0;
                                let (irec, _) = ui.allocate_exact_size(
                                    egui::vec2(14.0, 14.0),
                                    egui::Sense::hover(),
                                );
                                paint_icon(ui.painter(), irec.center(), 14.0, icon, fg);
                                if ui
                                    .selectable_label(is_sel, RichText::new(label).color(fg))
                                    .on_hover_text(tip)
                                    .clicked()
                                {
                                    self.active_tab = tab;
                                    if tab != Tab::Calibrate {
                                        self.cal_state.fullscreen_active = false;
                                        self.cal_state.recording = false;
                                    }
                                }
                            });
                            ui.add_space(4.0);
                        }

                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui
                                .small_button("Hide to Tray")
                                .on_hover_text("Minimize Miyacca to the Windows system tray while keeping calibration active.")
                                .clicked()
                            {
                                self.window_visible = false;
                                ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                            }
                            let any_on = self.config.any_compensation_active();
                            let a_fg = if any_on {
                                pal.accent_warn
                            } else {
                                pal.accent_main
                            };
                            let a_lbl = if any_on { "Deactivate" } else { "Activate" };
                            let a_tip = if any_on {
                                "Immediately turn off all Surface Calibration, Motion Style & runtime Micro-Drift (returns to 1.0x Normal)."
                            } else {
                                "Enable your selected Surface Calibration (or open Calibrate if none is saved yet)."
                            };
                            if icon_pill_button(
                                ui,
                                IconKind::Power,
                                a_lbl,
                                PillStyle {
                                    active: any_on,
                                    fg: a_fg,
                                    fill: pal.bg_panel,
                                    border: a_fg,
                                    rounding: self.config.active_theme.geometry.corner_radius,
                                },
                            )
                            .on_hover_text(a_tip)
                            .clicked()
                            {
                                if any_on {
                                    self.deactivate_all();
                                } else if self.config.active_profile().is_some() {
                                    self.config.enabled = true;
                                    self.apply_active_profile();
                                } else {
                                    self.active_tab = Tab::Calibrate;
                                }
                            }
                        });
                    });
                    if !self.config.active_theme.geometry.window_decorations
                        && nav_res.response.interact(egui::Sense::drag()).dragged()
                    {
                        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                    }
                    ui.add_space(6.0);
                }

                if let Some(err) = self
                    .last_error
                    .as_ref()
                    .or(self.bg_cache.last_error.as_ref())
                {
                    ui.small(RichText::new(err).color(pal.accent_warn));
                }

                let mut render_body = |ui: &mut egui::Ui| match self.active_tab {
                    Tab::Dashboard => {
                        let status = self.backend.status();
                        let runtime_eff = self.runtime_effective_profile();
                        let drift_offset = self.micro_drift.offset();
                        let d_ctx = DashboardContext {
                            config: &self.config,
                            runtime_effective: &runtime_eff,
                            drift_offset,
                            backend_status: &status,
                            devices: &self.devices,
                            raw_speed_cps: self.raw_speed_cps,
                            raw_trail: &self.raw_trail,
                            cal_trail: &self.cal_trail,
                        };
                        match render_dashboard(ui, &d_ctx, &pal) {
                            DashboardAction::None => {}
                            DashboardAction::DeactivateAll => self.deactivate_all(),
                            DashboardAction::ToggleCalibration => {
                                self.config.enabled = !self.config.enabled;
                                self.apply_active_profile();
                            }
                            DashboardAction::DeactivateCalibration => {
                                self.config.enabled = false;
                                self.apply_active_profile();
                            }
                            DashboardAction::ToggleStyle => {
                                self.config.style_enabled = !self.config.style_enabled;
                                self.apply_active_profile();
                            }
                            DashboardAction::DeactivateStyle => {
                                self.config.style_enabled = false;
                                self.apply_active_profile();
                            }
                            DashboardAction::ToggleMicroDrift => {
                                self.config.passive_micro_drift_enabled =
                                    !self.config.passive_micro_drift_enabled;
                                if !self.config.passive_micro_drift_enabled {
                                    self.micro_drift.reset();
                                }
                                self.apply_active_profile();
                            }
                            DashboardAction::ResetMicroDrift => {
                                self.micro_drift.reset();
                                self.apply_runtime_profile(false);
                            }
                            DashboardAction::SelectProfile(id) => {
                                self.config.active_profile_id = id;
                                self.config.enabled = true;
                                self.micro_drift.reset();
                                self.apply_active_profile();
                            }
                            DashboardAction::SelectStyle(id) => {
                                self.config.active_style_id = id;
                                self.config.style_enabled = true;
                                self.apply_active_profile();
                            }
                            DashboardAction::SelectDevice(dev) => {
                                self.config.selected_device_id = dev;
                                self.apply_active_profile();
                            }
                            DashboardAction::SetBackendPref(pref) => {
                                self.config.backend_preference = pref;
                                self.apply_active_profile();
                            }
                            DashboardAction::OpenCalibrate => self.active_tab = Tab::Calibrate,
                            DashboardAction::OpenProfiles => {
                                self.profiles_state.sub_tab = ProfilesSubTab::SurfaceProfiles;
                                self.active_tab = Tab::ProfilesAndStyles;
                            }
                            DashboardAction::OpenStyles => {
                                self.profiles_state.sub_tab = ProfilesSubTab::MotionStyles;
                                self.active_tab = Tab::ProfilesAndStyles;
                            }
                        }
                    }
                    Tab::Calibrate => {
                        let surf_name = if self.config.enabled {
                            self.config
                                .active_profile()
                                .map(|p| p.name.clone())
                                .unwrap_or_else(|| "Calibration OFF".to_string())
                        } else {
                            "Calibration OFF".to_string()
                        };
                        let style_name = self
                            .config
                            .active_style()
                            .map(|s| s.name.clone())
                            .unwrap_or_else(|| "None".to_string());
                        match render_calibrate(
                            ui,
                            &mut self.cal_state,
                            self.config.enabled,
                            &surf_name,
                            &style_name,
                            self.config.style_enabled,
                            &self.config.custom_paths,
                            self.config.baseline_counts_per_ref,
                            &self.config.active_theme,
                            &pal,
                        ) {
                            CalibrateAction::None => {}
                            CalibrateAction::DeactivateAll => self.deactivate_all(),
                            CalibrateAction::ToggleCalibrationEnabled => {
                                self.config.enabled = !self.config.enabled;
                                self.apply_active_profile();
                            }
                            CalibrateAction::SaveCustomPath(cp) => {
                                if let Some(existing) =
                                    self.config.custom_paths.iter_mut().find(|p| p.id == cp.id)
                                {
                                    *existing = cp;
                                } else {
                                    self.config.custom_paths.push(cp);
                                }
                                save_config(&self.config);
                            }
                            CalibrateAction::SaveProfile(prof) => {
                                self.save_and_activate_profile(*prof);
                            }
                        }
                    }
                    Tab::ProfilesAndStyles => {
                        match render_profiles(
                            ui,
                            &mut self.config,
                            &mut self.profiles_state,
                            &self.recent_apps,
                            &pal,
                        ) {
                            ProfilesAction::None => {}
                            ProfilesAction::ProfilesChanged => self.apply_active_profile(),
                            ProfilesAction::WriterPathChanged => {
                                self.backend
                                    .set_writer_path(self.config.rawaccel_writer_path.clone());
                                self.apply_active_profile();
                            }
                        }
                    }
                    Tab::AppStyling => {
                        if render_theme_editor(
                            ui,
                            &mut self.config.active_theme,
                            &self.system_fonts,
                            &mut self.theme_state,
                            &pal,
                        ) {
                            save_config(&self.config);
                        }
                    }
                    Tab::About => {
                        render_about(ui, &self.logo_tex, &self.config.active_theme, &pal);
                    }
                };

                if want_fullscreen {
                    render_body(ui);
                } else {
                    egui::ScrollArea::vertical().show(ui, render_body);
                }
            });
    }
}

fn push_trail(trail: &mut Vec<(f32, f32)>, pt: (f32, f32)) {
    if trail.len() >= 90 {
        trail.remove(0);
    }
    trail.push(pt);
}

fn config_path() -> PathBuf {
    if let Ok(appdata) = std::env::var("APPDATA") {
        let dir = PathBuf::from(appdata).join("Miyacca");
        let _ = std::fs::create_dir_all(&dir);
        return dir.join("config.json");
    }
    PathBuf::from("miyacca_config.json")
}

fn load_config() -> AppConfig {
    let path = config_path();
    std::fs::read_to_string(path)
        .ok()
        .and_then(|s| serde_json::from_str::<AppConfig>(&s).ok())
        .map(|mut cfg| {
            cfg.active_theme = cfg.active_theme.sanitized();
            cfg
        })
        .unwrap_or_default()
}

fn save_config(config: &AppConfig) {
    if let Ok(json) = serde_json::to_string_pretty(config) {
        let _ = std::fs::write(config_path(), json);
    }
}

fn build_tray() -> Result<TrayHandles, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    let show_item = MenuItem::new("Show / Hide Miyacca", true, None);
    let deactivate_item = MenuItem::new("Deactivate Calibration (1.0x)", true, None);
    let calibrate_item = MenuItem::new("Quick Calibrate", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    menu.append(&show_item)?;
    menu.append(&deactivate_item)?;
    menu.append(&calibrate_item)?;
    menu.append(&quit_item)?;

    let icon = branding::tray_icon()?;
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Miyacca Mouse Calibration")
        .with_icon(icon)
        .build()?;

    Ok(TrayHandles {
        _tray: tray,
        show_id: show_item.id().clone(),
        deactivate_id: deactivate_item.id().clone(),
        calibrate_id: calibrate_item.id().clone(),
        quit_id: quit_item.id().clone(),
    })
}
