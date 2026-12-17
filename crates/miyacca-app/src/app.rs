use crate::style::{apply_theme_to_ctx, root_frame, Palette};
use crate::views::calibrate::{render_calibrate, CalibrateAction, CalibrateState};
use crate::views::dashboard::{render_dashboard, DashboardAction, DashboardContext};
use crate::views::profiles::{render_profiles, ProfilesAction, ProfilesViewState};
use crate::views::theme_editor::{render_theme_editor, ThemeEditorState};
use eframe::egui::{self, RichText, ViewportCommand};
use miyacca_core::{AppConfig, MotionProcessor, MouseDeviceSpec, ThemeMode, UiThemePreset};
use miyacca_platform::{
    active_app::current_foreground_app, devices::enumerate_mice,
    hook_backend::is_kill_switch_pressed, raw_input::spawn_raw_input_listener, BackendManager,
    RawMouseSample,
};
use std::path::PathBuf;
use std::sync::mpsc::Receiver;
use std::time::{Duration, Instant};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Dashboard,
    Calibrate,
    ProfilesAndApps,
    UiStyle,
}

struct TrayHandles {
    _tray: TrayIcon,
    show_id: MenuId,
    toggle_id: MenuId,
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
}

impl MiyaccaApp {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let config = load_config();
        let active_prof = config.active_profile().clone();
        let mut backend = BackendManager::new(
            config.backend_preference,
            config.rawaccel_writer_path.clone(),
            config.anti_cheat_watchlist.clone(),
        );
        backend.enabled = config.enabled;
        let _ = backend.apply(&active_prof, config.selected_device_id.as_deref());

        let devices = enumerate_mice();
        let raw_rx = spawn_raw_input_listener();
        let preview_processor = MotionProcessor::new(active_prof);
        apply_theme_to_ctx(&config.active_theme, &cc.egui_ctx);

        let tray = build_tray().ok();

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
            cal_state: CalibrateState::default(),
            profiles_state: ProfilesViewState::default(),
            theme_state: ThemeEditorState::default(),
            last_app_poll: Instant::now() - Duration::from_secs(2),
            active_app_label: String::new(),
            last_matched_rule_id: None,
            recent_apps: Vec::new(),
            tray,
            window_visible: true,
            last_error: None,
        }
    }

    fn apply_active_profile(&mut self) {
        let prof = self.config.active_profile().clone();
        self.preview_processor.set_profile(prof.clone());
        self.backend.enabled = self.config.enabled;
        self.backend.preference = self.config.backend_preference;
        if let Err(e) = self
            .backend
            .apply(&prof, self.config.selected_device_id.as_deref())
        {
            self.last_error = Some(e);
        } else {
            self.last_error = None;
        }
        save_config(&self.config);
    }

    fn poll_raw_input(&mut self) {
        let mut got_any = false;
        while let Ok(sample) = self.raw_rx.try_recv() {
            got_any = true;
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

            if self.active_tab == Tab::Calibrate && self.cal_state.recording {
                self.cal_state.session.push_sample(
                    sample.dx as f64,
                    sample.dy as f64,
                    sample.dt_ms,
                );
            }
        }
        if !got_any {
            self.raw_speed_cps *= 0.92;
        }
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

        let Some((show_id, toggle_id, calibrate_id, quit_id)) = self.tray.as_ref().map(|t| {
            (
                t.show_id.clone(),
                t.toggle_id.clone(),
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
            } else if ev.id == toggle_id {
                self.config.enabled = !self.config.enabled;
                self.apply_active_profile();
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
        if is_kill_switch_pressed() && self.config.enabled {
            self.config.enabled = false;
            self.apply_active_profile();
        }

        self.poll_raw_input();
        self.poll_foreground_app();
        self.poll_tray(ctx);
        self.backend.tick();

        ctx.request_repaint_after(Duration::from_millis(33));

        let pal = apply_theme_to_ctx(&self.config.active_theme, ctx);
        ctx.send_viewport_cmd(ViewportCommand::Decorations(
            self.config.active_theme.geometry.window_decorations,
        ));

        egui::CentralPanel::default()
            .frame(root_frame(&self.config.active_theme, &pal))
            .show(ctx, |ui| {
                // Minimal top navigation bar (also draggable when native titlebar is hidden).
                let nav_res = ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("MIYACCA")
                            .strong()
                            .color(pal.accent_main)
                            .heading(),
                    );
                    ui.add_space(10.0);
                    for (tab, label) in [
                        (Tab::Dashboard, "Dashboard"),
                        (Tab::Calibrate, "Calibrate"),
                        (Tab::ProfilesAndApps, "Profiles & Apps"),
                        (Tab::UiStyle, "UI & JSON Style"),
                    ] {
                        if ui.selectable_label(self.active_tab == tab, label).clicked() {
                            self.active_tab = tab;
                        }
                    }

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Hide to Tray").clicked() {
                            self.window_visible = false;
                            ctx.send_viewport_cmd(ViewportCommand::Visible(false));
                        }
                    });
                });
                if !self.config.active_theme.geometry.window_decorations
                    && nav_res.response.interact(egui::Sense::drag()).dragged()
                {
                    ctx.send_viewport_cmd(ViewportCommand::StartDrag);
                }

                if let Some(err) = &self.last_error {
                    ui.small(RichText::new(err).color(pal.accent_warn));
                }

                ui.add_space(6.0);
                egui::ScrollArea::vertical().show(ui, |ui| match self.active_tab {
                    Tab::Dashboard => {
                        let status = self.backend.status();
                        let d_ctx = DashboardContext {
                            config: &self.config,
                            backend_status: &status,
                            devices: &self.devices,
                            active_app: &self.active_app_label,
                            raw_speed_cps: self.raw_speed_cps,
                            raw_trail: &self.raw_trail,
                            cal_trail: &self.cal_trail,
                        };
                        match render_dashboard(ui, &d_ctx, &pal) {
                            DashboardAction::None => {}
                            DashboardAction::ToggleEnabled => {
                                self.config.enabled = !self.config.enabled;
                                self.apply_active_profile();
                            }
                            DashboardAction::SelectProfile(id) => {
                                self.config.active_profile_id = id;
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
                            DashboardAction::SwitchThemeMode(mode) => {
                                self.config.active_theme = UiThemePreset::for_mode(mode);
                                save_config(&self.config);
                            }
                            DashboardAction::OpenCalibrate => self.active_tab = Tab::Calibrate,
                            DashboardAction::OpenProfiles => self.active_tab = Tab::ProfilesAndApps,
                        }
                    }
                    Tab::Calibrate => {
                        match render_calibrate(
                            ui,
                            &mut self.cal_state,
                            self.config.baseline_counts_per_ref,
                            &self.config.active_theme,
                            &pal,
                        ) {
                            CalibrateAction::None => {}
                            CalibrateAction::UpdateBaseline(counts) => {
                                self.config.baseline_counts_per_ref = counts.max(100.0);
                                save_config(&self.config);
                            }
                            CalibrateAction::SaveProfile(prof) => {
                                let prof = *prof;
                                let id = prof.id.clone();
                                if let Some(existing) =
                                    self.config.profiles.iter_mut().find(|p| p.id == id)
                                {
                                    *existing = prof;
                                } else {
                                    self.config.profiles.push(prof);
                                }
                                self.config.active_profile_id = id;
                                self.apply_active_profile();
                                self.active_tab = Tab::Dashboard;
                            }
                        }
                    }
                    Tab::ProfilesAndApps => {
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
                    Tab::UiStyle => {
                        if render_theme_editor(
                            ui,
                            &mut self.config.active_theme,
                            &mut self.theme_state,
                            &pal,
                        ) {
                            save_config(&self.config);
                        }
                    }
                });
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
            if cfg.profiles.is_empty() {
                cfg.profiles = AppConfig::default().profiles;
            }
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
    let toggle_item = MenuItem::new("Toggle Calibration", true, None);
    let calibrate_item = MenuItem::new("Quick Calibrate", true, None);
    let quit_item = MenuItem::new("Quit", true, None);

    menu.append(&show_item)?;
    menu.append(&toggle_item)?;
    menu.append(&calibrate_item)?;
    menu.append(&quit_item)?;

    let icon = make_crosshair_icon();
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Miyacca Mouse Calibration")
        .with_icon(icon)
        .build()?;

    Ok(TrayHandles {
        _tray: tray,
        show_id: show_item.id().clone(),
        toggle_id: toggle_item.id().clone(),
        calibrate_id: calibrate_item.id().clone(),
        quit_id: quit_item.id().clone(),
    })
}

fn make_crosshair_icon() -> Icon {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    for y in 0..size {
        for x in 0..size {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let dist = (dx * dx + dy * dy).sqrt();
            let on_ring = (dist - 11.0).abs() < 1.6;
            let on_cross = (dx.abs() < 1.2 && dist < 13.0) || (dy.abs() < 1.2 && dist < 13.0);
            let idx = (y * size + x) * 4;
            if on_ring || on_cross {
                rgba[idx] = 92;
                rgba[idx + 1] = 225;
                rgba[idx + 2] = 230;
                rgba[idx + 3] = 255;
            } else if dist < 14.0 {
                rgba[idx] = 20;
                rgba[idx + 1] = 20;
                rgba[idx + 2] = 24;
                rgba[idx + 3] = 255;
            }
        }
    }
    Icon::from_rgba(rgba, size as u32, size as u32).expect("valid 32x32 icon")
}
