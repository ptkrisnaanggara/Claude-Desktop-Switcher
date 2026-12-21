//! The window: account list, inline add/rename/delete, settings.

use crate::core::{Switcher, claude_running, launch_claude, open_folder, quit_claude, valid_name};
use crate::i18n::{f, t};
use crate::theme::{self, Palette, medium, palette, regular, semibold};
use crate::tray;
use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, Frame, Key, Layout, Margin, RichText, Sense,
    Stroke, Ui, Vec2,
};
use egui_phosphor::regular as icon;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const REPO_URL: &str = env!("CARGO_PKG_REPOSITORY");
pub const WEBSITE_URL: &str = env!("CARGO_PKG_HOMEPAGE");
pub const AUTHOR_NAME: &str = "Krisna Anggara";
pub const AUTHOR_URL: &str = "https://github.com/ptkrisnaanggara";

// ------------------------------------------------------------------ shared state

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
pub struct Settings {
    pub launch_after: bool,
    pub share_config: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            launch_after: true,
            share_config: false,
        }
    }
}

impl Settings {
    fn path(sw: &Switcher) -> PathBuf {
        sw.root.join(".settings.json")
    }
    pub fn load(sw: &Switcher) -> Self {
        std::fs::read_to_string(Self::path(sw))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
    fn save(&self, sw: &Switcher) {
        let _ = std::fs::create_dir_all(&sw.root);
        if let Ok(s) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(Self::path(sw), s);
        }
    }
}

pub struct Toast {
    pub text: String,
    pub error: bool,
    pub at: Instant,
}

pub enum UiRequest {
    Add,
}

pub struct Shared {
    /// Target of a switch in progress.
    pub busy: Option<String>,
    pub toast: Option<Toast>,
    pub menu_dirty: bool,
    pub request: Option<UiRequest>,
    pub quitting: bool,
    pub settings: Settings,
    /// Where the tray icon was last clicked: (x, y, w, h) in physical screen pixels.
    pub tray_rect: Option<(f64, f64, f64, f64)>,
}

/// Wake the UI, even when the window is hidden.
pub fn wake(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
    ctx.request_repaint();
}

fn set_toast(shared: &Arc<Mutex<Shared>>, r: Result<String, String>) {
    let (text, error) = match r {
        Ok(m) => (m, false),
        Err(e) => (e, true),
    };
    shared.lock().unwrap().toast = Some(Toast {
        text,
        error,
        at: Instant::now(),
    });
}

/// Quit Claude, swap profiles, relaunch — on a worker thread.
pub fn start_switch(
    ctx: &egui::Context,
    shared: &Arc<Mutex<Shared>>,
    data_dir: PathBuf,
    target: String,
) {
    let settings = {
        let mut s = shared.lock().unwrap();
        if s.busy.is_some() {
            return;
        }
        if s.settings_active_is(&data_dir, &target) {
            return;
        }
        s.busy = Some(target.clone());
        s.menu_dirty = true;
        s.settings.clone()
    };
    wake(ctx);

    let ctx = ctx.clone();
    let shared = shared.clone();
    std::thread::spawn(move || {
        let sw = Switcher::with_dir(data_dir);
        let r = (|| {
            if claude_running() && !quit_claude() {
                return Err(t().err_quit.to_string());
            }
            let mut msg = sw.switch(&target, settings.share_config)?;
            if settings.launch_after && !launch_claude() {
                msg.push_str(t().msg_open_manually);
            }
            Ok(msg)
        })();
        set_toast(&shared, r);
        {
            let mut s = shared.lock().unwrap();
            s.busy = None;
            s.menu_dirty = true;
        }
        wake(&ctx);
    });
}

impl Shared {
    fn settings_active_is(&self, data_dir: &std::path::Path, target: &str) -> bool {
        Switcher::with_dir(data_dir.to_path_buf())
            .state()
            .active
            .as_deref()
            == Some(target)
    }
}

// ------------------------------------------------------------------ app

#[derive(PartialEq)]
enum View {
    Main,
    Settings,
}

enum Edit {
    None,
    Add(String),
    NameActive(String),
    Rename { old: String, new: String },
    Delete(String),
}

pub struct App {
    sw: Switcher,
    shared: Arc<Mutex<Shared>>,
    tray: Option<tray_icon::TrayIcon>,
    menu_sig: String,
    view: View,
    edit: Edit,
    focus_edit: bool,
    autostart: Option<auto_launch::AutoLaunch>,
    autostart_on: bool,
    logo: Option<egui::TextureHandle>,
}

impl App {
    pub fn new(cc: &eframe::CreationContext<'_>, sw: Switcher, start_hidden: bool) -> Self {
        theme::install(&cc.egui_ctx);
        match std::env::var("CLAUDE_SWITCHER_THEME").as_deref() {
            Ok("light") => cc.egui_ctx.set_theme(egui::Theme::Light),
            Ok("dark") => cc.egui_ctx.set_theme(egui::Theme::Dark),
            _ => {}
        }
        let shared = Arc::new(Mutex::new(Shared {
            busy: None,
            toast: None,
            menu_dirty: false,
            request: None,
            quitting: false,
            settings: Settings::load(&sw),
            tray_rect: None,
        }));
        let tray = tray::create(&cc.egui_ctx, shared.clone(), sw.data_dir.clone());
        if tray.is_none() && start_hidden {
            tray::show_window(&cc.egui_ctx);
        }
        let autostart = crate::autostart::build();
        let autostart_on = autostart
            .as_ref()
            .and_then(|a| a.is_enabled().ok())
            .unwrap_or(false);
        let menu_sig = tray::signature(&sw, &None);
        Self {
            sw,
            shared,
            tray,
            menu_sig,
            view: View::Main,
            edit: Edit::None,
            focus_edit: false,
            autostart,
            autostart_on,
            logo: None,
        }
    }

    pub fn shared(&self) -> Arc<Mutex<Shared>> {
        self.shared.clone()
    }

    fn toast(&self, r: Result<String, String>) {
        set_toast(&self.shared, r);
    }

    fn busy(&self) -> Option<String> {
        self.shared.lock().unwrap().busy.clone()
    }

    fn switch_to(&self, ctx: &egui::Context, name: &str) {
        start_switch(
            ctx,
            &self.shared,
            self.sw.data_dir.clone(),
            name.to_string(),
        );
    }

    fn sync_tray(&mut self) {
        let busy = self.busy();
        let sig = tray::signature(&self.sw, &busy);
        let dirty = std::mem::take(&mut self.shared.lock().unwrap().menu_dirty);
        if let Some(tr) = &self.tray
            && (dirty || sig != self.menu_sig)
        {
            tr.set_menu(Some(Box::new(tray::build_menu(&self.sw, &busy))));
            self.menu_sig = sig;
        }
    }

    fn begin(&mut self, e: Edit) {
        self.edit = e;
        self.focus_edit = true;
    }

    // -------------------------------------------------------------- header

    fn header(&mut self, ui: &mut Ui, p: &Palette) {
        let logo = self
            .logo
            .get_or_insert_with(|| {
                let img = egui::ColorImage::from_rgba_unmultiplied([64, 64], crate::ICON_RGBA);
                ui.ctx()
                    .load_texture("logo", img, egui::TextureOptions::LINEAR)
            })
            .clone();
        ui.horizontal(|ui| {
            if self.view == View::Settings {
                if theme::icon_button(ui, icon::ARROW_LEFT, 17.0, t().cancel).clicked() {
                    self.view = View::Main;
                }
                ui.label(RichText::new(t().settings).font(theme::serif(20.0)));
            } else {
                ui.add(
                    egui::Image::new(&logo)
                        .fit_to_exact_size(Vec2::splat(30.0))
                        .corner_radius(7.0),
                );
                ui.add_space(2.0);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 0.0;
                    ui.label(RichText::new(t().title).font(theme::serif(19.0)));
                    ui.label(
                        RichText::new(t().subtitle)
                            .font(regular(12.0))
                            .color(p.muted),
                    );
                });
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if self.view == View::Main
                    && theme::icon_button(ui, icon::GEAR_SIX, 18.0, t().settings).clicked()
                {
                    self.view = View::Settings;
                    self.edit = Edit::None;
                }
            });
        });
    }

    // -------------------------------------------------------------- main view

    fn main_view(&mut self, ui: &mut Ui, p: &Palette) {
        let ctx = ui.ctx().clone();
        let st = self.sw.state();
        let has_data = self.sw.has_active_data();
        let busy = self.busy();
        let others = self.sw.stored_profiles();

        // ---- active account card
        Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::symmetric(14, 14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                let editing_active = matches!(
                    &self.edit,
                    Edit::NameActive(_)
                ) || matches!(&self.edit, Edit::Rename { old, .. } if Some(old) == st.active.as_ref());

                ui.horizontal(|ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::splat(42.0), Sense::hover());
                    let shown = if has_data || st.active.is_some() { st.active.as_deref() } else { None };
                    theme::paint_avatar(ui, rect.center(), 21.0, shown);
                    ui.add_space(4.0);

                    if editing_active {
                        self.inline_name_editor(ui, p, &ctx);
                        return;
                    }

                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing.y = 3.0;
                        let (title, sub, dot): (String, String, Option<Color32>) =
                            match (&st.active, has_data) {
                                (Some(a), true) => (a.clone(), t().in_use.into(), Some(p.success)),
                                (Some(a), false) => (a.clone(), t().awaiting_login.into(), Some(p.warning)),
                                (None, true) => (t().unnamed_title.into(), t().unnamed_sub.into(), None),
                                (None, false) => (t().no_account_title.into(), t().no_account_sub.into(), None),
                            };
                        ui.add_space(2.0);
                        ui.label(RichText::new(title).font(theme::serif(18.0)));
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            if let Some(target) = &busy {
                                ui.add(egui::Spinner::new().size(12.0).color(p.accent));
                                ui.label(RichText::new(f(t().switching_to, target)).font(regular(12.5)).color(p.muted));
                            } else {
                                if let Some(c) = dot {
                                    let (r, _) = ui.allocate_exact_size(Vec2::new(7.0, 12.0), Sense::hover());
                                    ui.painter().circle_filled(r.center(), 3.5, c);
                                }
                                ui.add(egui::Label::new(RichText::new(sub).font(regular(12.5)).color(p.muted)).wrap());
                            }
                        });
                    });

                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if busy.is_some() {
                            return;
                        }
                        match (&st.active, has_data) {
                            (None, true) => {
                                if theme::primary_button(ui, t().name_it).clicked() {
                                    self.begin(Edit::NameActive(String::new()));
                                }
                            }
                            (Some(a), _) => {
                                let r = theme::icon_button(ui, icon::PENCIL_SIMPLE, 16.0, t().rename);
                                if r.clicked() {
                                    self.begin(Edit::Rename { old: a.clone(), new: a.clone() });
                                }
                            }
                            _ => {}
                        }
                    });
                });
            });

        ui.add_space(14.0);

        // ---- other accounts
        ui.horizontal(|ui| {
            theme::section(ui, t().section_others);
            if !others.is_empty() {
                ui.label(
                    RichText::new(others.len().to_string())
                        .font(medium(11.0))
                        .color(p.faint),
                );
            }
        });
        ui.add_space(2.0);

        let list_enabled = busy.is_none();
        egui::ScrollArea::vertical()
            .auto_shrink([false, true])
            .max_height(ui.available_height())
            .show(ui, |ui| {
                ui.add_enabled_ui(list_enabled, |ui| {
                    if others.is_empty() && !matches!(self.edit, Edit::Add(_)) {
                        ui.add_space(4.0);
                        ui.label(
                            RichText::new(t().empty_others)
                                .font(regular(13.0))
                                .color(p.muted),
                        );
                        ui.add_space(6.0);
                    }
                    for name in &others {
                        self.account_row(ui, p, &ctx, name);
                    }
                    ui.add_space(4.0);
                    self.add_row(ui, p, &ctx);
                });
            });
    }

    fn account_row(&mut self, ui: &mut Ui, p: &Palette, ctx: &egui::Context, name: &str) {
        // Inline states replace the row.
        if let Edit::Rename { old, .. } = &self.edit
            && old == name
        {
            {
                Frame::new()
                    .inner_margin(Margin::symmetric(8, 6))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                            theme::paint_avatar(ui, r.center(), 15.0, Some(name));
                            self.inline_name_editor(ui, p, ctx);
                        });
                    });
                return;
            }
        }
        if let Edit::Delete(d) = &self.edit
            && d == name
        {
            {
                let name = name.to_string();
                Frame::new()
                    .fill(p.danger.gamma_multiply(0.08))
                    .stroke(Stroke::new(1.0, p.danger.gamma_multiply(0.35)))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.add(
                            egui::Label::new(
                                RichText::new(f(t().delete_q, &name)).font(regular(13.0)),
                            )
                            .wrap(),
                        );
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            let del = ui.add(
                                egui::Button::new(
                                    RichText::new(t().delete)
                                        .font(medium(13.5))
                                        .color(Color32::WHITE),
                                )
                                .fill(p.danger)
                                .stroke(Stroke::NONE),
                            );
                            if del.clicked() {
                                let r = self.sw.delete(&name);
                                self.toast(r);
                                self.edit = Edit::None;
                            }
                            if theme::ghost_button(ui, t().cancel).clicked()
                                || ui.input(|i| i.key_pressed(Key::Escape))
                            {
                                self.edit = Edit::None;
                            }
                        });
                    });
                ui.add_space(4.0);
                return;
            }
        }

        let h = 42.0;
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), h), Sense::click());
        let more_rect = egui::Rect::from_center_size(
            egui::pos2(rect.right() - 20.0, rect.center().y),
            Vec2::splat(28.0),
        );
        let more = ui.interact(more_rect, resp.id.with("more"), Sense::click());
        let enabled = ui.is_enabled();
        let hovered = enabled && (resp.hovered() || more.hovered());
        let menu_id = resp.id.with("menu");
        let menu_open = egui::Popup::is_id_open(ctx, menu_id);

        let painter = ui.painter();
        if hovered || menu_open {
            painter.rect_filled(rect, CornerRadius::same(9), p.hover);
        }
        theme::paint_avatar(
            ui,
            egui::pos2(rect.left() + 8.0 + 13.0, rect.center().y),
            13.0,
            Some(name),
        );
        let painter = ui.painter();
        painter.text(
            egui::pos2(rect.left() + 8.0 + 26.0 + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            name,
            regular(14.5),
            if enabled { p.text } else { p.muted },
        );
        if hovered {
            painter.text(
                egui::pos2(more_rect.left() - 6.0, rect.center().y),
                Align2::RIGHT_CENTER,
                format!("{}  {}", t().switch, icon::ARROW_RIGHT),
                medium(13.0),
                p.accent,
            );
            if more.hovered() {
                painter.rect_filled(more_rect, CornerRadius::same(7), p.border);
            }
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if hovered || menu_open {
            painter.text(
                more_rect.center(),
                Align2::CENTER_CENTER,
                icon::DOTS_THREE,
                regular(18.0),
                p.muted,
            );
        }

        let mut action: Option<Edit> = None;
        let menu_ui = |ui: &mut Ui, action: &mut Option<Edit>| {
            ui.set_min_width(150.0);
            if ui
                .button(format!("{}   {}", icon::PENCIL_SIMPLE, t().rename))
                .clicked()
            {
                *action = Some(Edit::Rename {
                    old: name.to_string(),
                    new: name.to_string(),
                });
            }
            if ui
                .button(RichText::new(format!("{}   {}", icon::TRASH, t().delete)).color(p.danger))
                .clicked()
            {
                *action = Some(Edit::Delete(name.to_string()));
            }
        };
        egui::Popup::menu(&more)
            .id(menu_id)
            .show(|ui| menu_ui(ui, &mut action));
        egui::Popup::context_menu(&resp)
            .id(menu_id.with("ctx"))
            .show(|ui| menu_ui(ui, &mut action));

        if let Some(a) = action {
            self.begin(a);
        } else if resp.clicked() {
            self.switch_to(ctx, name);
        }
    }

    fn add_row(&mut self, ui: &mut Ui, p: &Palette, ctx: &egui::Context) {
        if let Edit::Add(_) = &self.edit {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::same(12))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        let preview = match &self.edit {
                            Edit::Add(s) if !s.trim().is_empty() => Some(s.trim().to_string()),
                            _ => None,
                        };
                        let (r, _) = ui.allocate_exact_size(Vec2::splat(30.0), Sense::hover());
                        theme::paint_avatar(ui, r.center(), 15.0, preview.as_deref());
                        self.inline_name_editor(ui, p, ctx);
                    });
                    ui.add_space(2.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(t().add_hint)
                                .font(regular(12.0))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
            return;
        }

        // A row like the Claude apps' "New chat": a clay circle with a plus, then the label.
        let (rect, resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 42.0), Sense::click());
        let hovered = resp.hovered() && ui.is_enabled();
        let painter = ui.painter();
        if hovered {
            painter.rect_filled(rect, CornerRadius::same(9), p.hover);
        }
        let c = egui::pos2(rect.left() + 8.0 + 13.0, rect.center().y);
        let grow = ui.ctx().animate_bool_responsive(resp.id, hovered);
        painter.circle_filled(c, 13.0 + grow, p.accent);
        painter.text(
            c,
            Align2::CENTER_CENTER,
            icon::PLUS,
            regular(15.0),
            p.on_accent,
        );
        painter.text(
            egui::pos2(rect.left() + 8.0 + 26.0 + 12.0, rect.center().y),
            Align2::LEFT_CENTER,
            t().add_account,
            medium(14.0),
            if hovered { p.text } else { p.muted },
        );
        if hovered {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        }
        if resp.clicked() {
            self.begin(Edit::Add(String::new()));
        }
    }

    /// Text field + confirm/cancel, shared by add, rename and name-active.
    fn inline_name_editor(&mut self, ui: &mut Ui, p: &Palette, ctx: &egui::Context) {
        let (buf, hint, ok_label) = match &mut self.edit {
            Edit::Add(s) => (s, t().add_placeholder, t().cont),
            Edit::NameActive(s) => (s, t().add_placeholder, t().save),
            Edit::Rename { new, .. } => (new, t().add_placeholder, t().save),
            _ => return,
        };
        let mut submit = false;
        let mut cancel = false;
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme::primary_button(ui, ok_label).clicked() {
                submit = true;
            }
            if theme::icon_button(ui, icon::X, 15.0, t().cancel).clicked() {
                cancel = true;
            }
            let te = egui::TextEdit::singleline(buf)
                .hint_text(RichText::new(hint).color(p.faint))
                .font(regular(14.0))
                .margin(Margin::symmetric(8, 5));
            let r = ui.add_sized([ui.available_width(), 30.0], te);
            if self.focus_edit {
                r.request_focus();
                self.focus_edit = false;
            }
            if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                submit = true;
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }
        });

        if cancel {
            self.edit = Edit::None;
            return;
        }
        if !submit {
            return;
        }
        let edit = std::mem::replace(&mut self.edit, Edit::None);
        match edit {
            Edit::Add(s) => match valid_name(&s) {
                Ok(n)
                    if self.sw.profile_exists(&n)
                        || self.sw.state().active.as_deref() == Some(n.as_str()) =>
                {
                    self.toast(Err(f(t().err_exists, &n)));
                    self.edit = Edit::Add(s);
                }
                Ok(n) => self.switch_to(ctx, &n),
                Err(e) => {
                    self.toast(Err(e));
                    self.edit = Edit::Add(s);
                }
            },
            Edit::NameActive(s) => {
                let r = self.sw.name_active(&s);
                if r.is_err() {
                    self.edit = Edit::NameActive(s);
                }
                self.toast(r);
            }
            Edit::Rename { old, new } => {
                if old.trim() == new.trim() {
                    return;
                }
                let r = self.sw.rename(&old, &new);
                if r.is_err() {
                    self.edit = Edit::Rename { old, new };
                }
                self.toast(r);
            }
            _ => {}
        }
    }

    // -------------------------------------------------------------- settings

    fn settings_view(&mut self, ui: &mut Ui, p: &Palette) {
        let mut s = self.shared.lock().unwrap().settings.clone();
        let mut changed = false;

        let row = |ui: &mut Ui, title: &str, desc: &str, on: &mut bool| -> bool {
            let mut c = false;
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 52.0);
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new(title).font(medium(14.0)));
                    ui.add(
                        egui::Label::new(RichText::new(desc).font(regular(12.5)).color(p.muted))
                            .wrap(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    c = theme::toggle(ui, on).changed();
                });
            });
            c
        };
        let card = |ui: &mut Ui, add: &mut dyn FnMut(&mut Ui)| {
            Frame::new()
                .fill(p.surface)
                .stroke(Stroke::new(1.0, p.border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(14))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    add(ui)
                });
        };

        theme::section(ui, t().set_switching);
        card(ui, &mut |ui| {
            changed |= row(ui, t().set_launch, t().set_launch_d, &mut s.launch_after);
            ui.add_space(6.0);
            ui.separator();
            ui.add_space(6.0);
            changed |= row(ui, t().set_mcp, t().set_mcp_d, &mut s.share_config);
        });
        ui.add_space(14.0);

        theme::section(ui, t().set_app);
        let mut auto = self.autostart_on;
        let mut auto_changed = false;
        card(ui, &mut |ui| {
            auto_changed = row(ui, t().set_login, t().set_login_d, &mut auto);
        });
        if auto_changed && let Some(a) = &self.autostart {
            {
                let r = if auto { a.enable() } else { a.disable() };
                match r {
                    Ok(_) => self.autostart_on = auto,
                    Err(e) => self.toast(Err(e.to_string())),
                }
            }
        }
        ui.add_space(14.0);

        theme::section(ui, t().set_storage);
        let path = self.sw.root.clone();
        card(ui, &mut |ui| {
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_width(ui.available_width() - 120.0);
                    ui.add(
                        egui::Label::new(
                            RichText::new(path.display().to_string())
                                .font(regular(12.5))
                                .color(p.muted),
                        )
                        .wrap(),
                    );
                });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui
                        .button(format!("{}  {}", icon::FOLDER_OPEN, t().open_folder))
                        .clicked()
                    {
                        let _ = std::fs::create_dir_all(&path);
                        open_folder(&path);
                    }
                });
            });
        });

        ui.add_space(14.0);
        theme::section(ui, t().set_about);
        let logo = self.logo.clone();
        card(ui, &mut |ui| {
            ui.horizontal(|ui| {
                if let Some(logo) = &logo {
                    ui.add(
                        egui::Image::new(logo)
                            .fit_to_exact_size(Vec2::splat(38.0))
                            .corner_radius(9.0),
                    );
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.label(RichText::new("Claude Account Switcher").font(semibold(14.5)));
                    ui.label(
                        RichText::new(f(t().about_version, env!("CARGO_PKG_VERSION")))
                            .font(regular(12.5))
                            .color(p.muted),
                    );
                });
            });
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(t().about_body).font(regular(13.0))).wrap());
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                ui.label(
                    RichText::new(t().about_made_by)
                        .font(regular(13.0))
                        .color(p.muted),
                );
                ui.hyperlink_to(
                    RichText::new(AUTHOR_NAME)
                        .font(medium(13.0))
                        .color(p.accent),
                    AUTHOR_URL,
                );
            });
            ui.add_space(4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing.y = 6.0;
                ui.hyperlink_to(
                    RichText::new(format!("{}  {}", icon::GLOBE_SIMPLE, t().website))
                        .font(regular(13.0))
                        .color(p.accent),
                    WEBSITE_URL,
                );
                if !REPO_URL.is_empty() {
                    ui.hyperlink_to(
                        RichText::new(format!("{}  {}", icon::GITHUB_LOGO, t().source))
                            .font(regular(13.0))
                            .color(p.accent),
                        REPO_URL,
                    );
                    ui.hyperlink_to(
                        RichText::new(format!("{}  {}", icon::BUG, t().report_issue))
                            .font(regular(13.0))
                            .color(p.accent),
                        format!("{REPO_URL}/issues"),
                    );
                }
            });
        });
        ui.add_space(10.0);
        ui.label(
            RichText::new(t().unofficial)
                .font(regular(12.0))
                .color(p.faint),
        );

        if changed {
            s.save(&self.sw);
            self.shared.lock().unwrap().settings = s;
        }
    }

    // -------------------------------------------------------------- toast

    fn toast_bar(&mut self, ui: &mut Ui, p: &Palette) {
        let toast = {
            let s = self.shared.lock().unwrap();
            s.toast.as_ref().map(|t| (t.text.clone(), t.error, t.at))
        };
        let Some((text, error, at)) = toast else {
            return;
        };
        let life = if error { 8.0 } else { 5.0 };
        let age = at.elapsed().as_secs_f32();
        if age > life {
            self.shared.lock().unwrap().toast = None;
            return;
        }
        ui.ctx().request_repaint_after(Duration::from_millis(250));
        let (ic, col) = if error {
            (icon::WARNING_CIRCLE, p.danger)
        } else {
            (icon::CHECK_CIRCLE, p.success)
        };
        Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1.0, p.border))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 9))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new(ic).font(regular(16.0)).color(col));
                    ui.add(egui::Label::new(RichText::new(text).font(regular(13.0))).wrap());
                });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let p = palette(&ctx);

        // Requests from the tray.
        let req = self.shared.lock().unwrap().request.take();
        if let Some(UiRequest::Add) = req {
            self.view = View::Main;
            self.begin(Edit::Add(String::new()));
        }

        // Closing the window hides it to the tray, unless quitting or there is no tray.
        if ctx.input(|i| i.viewport().close_requested()) {
            let quitting = self.shared.lock().unwrap().quitting;
            if self.tray.is_some() && !quitting {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                self.edit = Edit::None;
            }
        }

        self.sync_tray();
        if self.busy().is_some() {
            ctx.request_repaint_after(Duration::from_millis(100));
        }

        egui::Panel::top("header")
            .frame(Frame::new().fill(p.bg).inner_margin(Margin {
                left: 18,
                right: 12,
                top: 14,
                bottom: 10,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.header(ui, p));

        egui::Panel::bottom("toast")
            .frame(Frame::new().fill(p.bg).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 0,
                bottom: 14,
            }))
            .show_separator_line(false)
            .show(ui, |ui| self.toast_bar(ui, p));

        egui::CentralPanel::default_margins()
            .frame(Frame::new().fill(p.bg).inner_margin(Margin {
                left: 16,
                right: 16,
                top: 6,
                bottom: 8,
            }))
            .show(ui, |ui| match self.view {
                View::Main => self.main_view(ui, p),
                View::Settings => {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        Frame::new()
                            .inner_margin(Margin {
                                left: 0,
                                right: 10,
                                top: 0,
                                bottom: 4,
                            })
                            .show(ui, |ui| self.settings_view(ui, p));
                    });
                }
            });
    }
}
