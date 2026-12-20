//! System tray (Windows), menu bar (macOS) and StatusNotifierItem (Linux) icon.
//!
//! Menu clicks arrive on the menu-event handler, which may run on another thread.
//! Actions that do not need the window are done right there; everything else is
//! forwarded to the UI and the (possibly hidden) window is woken up.

use crate::app::{Shared, UiRequest, start_switch, wake};
use crate::core::Switcher;
use crate::i18n::{f, t};
use eframe::egui;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use tray_icon::menu::{CheckMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};

#[cfg(target_os = "macos")]
const ICON: (&[u8], u32) = (include_bytes!("../assets/tray_template_44.rgba"), 44);
#[cfg(not(target_os = "macos"))]
const ICON: (&[u8], u32) = (include_bytes!("../assets/tray_color_32.rgba"), 32);

fn label(s: &str) -> String {
    // On Linux, a single underscore marks a mnemonic; escape it.
    if cfg!(target_os = "linux") {
        s.replace('_', "__")
    } else {
        s.to_string()
    }
}

/// A fingerprint of everything the menu shows; rebuild only when it changes.
pub fn signature(sw: &Switcher, busy: &Option<String>) -> String {
    let st = sw.state();
    format!(
        "{:?}|{}|{:?}|{}",
        st.active,
        sw.has_active_data(),
        busy,
        sw.stored_profiles().join("\u{1f}")
    )
}

pub fn build_menu(sw: &Switcher, busy: &Option<String>) -> Menu {
    let s = t();
    let menu = Menu::new();
    let idle = busy.is_none();

    if let Some(target) = busy {
        let _ = menu.append(&MenuItem::new(f(s.switching_to, target), false, None));
        let _ = menu.append(&PredefinedMenuItem::separator());
    }

    let active = sw.state().active;
    match (&active, sw.has_active_data()) {
        (Some(a), _) => {
            let _ = menu.append(&CheckMenuItem::with_id(
                format!("sw:{a}"),
                label(a),
                idle,
                true,
                None,
            ));
        }
        (None, true) => {
            let _ = menu.append(&MenuItem::with_id("open", s.tray_unnamed, true, None));
        }
        _ => {}
    }
    for name in sw.stored_profiles() {
        let _ = menu.append(&CheckMenuItem::with_id(
            format!("sw:{name}"),
            label(&name),
            idle,
            false,
            None,
        ));
    }

    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&MenuItem::with_id("add", s.tray_add, idle, None));
    let _ = menu.append(&MenuItem::with_id("open", s.tray_open, true, None));
    let _ = menu.append(&PredefinedMenuItem::separator());
    let _ = menu.append(&MenuItem::with_id("quit", s.tray_quit, true, None));
    menu
}

pub fn create(
    ctx: &egui::Context,
    shared: Arc<Mutex<Shared>>,
    data_dir: PathBuf,
) -> Option<TrayIcon> {
    let sw = Switcher::with_dir(data_dir.clone());
    let busy = shared.lock().unwrap().busy.clone();
    let icon = Icon::from_rgba(ICON.0.to_vec(), ICON.1, ICON.1).ok()?;

    let builder = TrayIconBuilder::new();
    // macOS draws a template icon in the menu bar's own colour (light/dark aware).
    #[cfg(target_os = "macos")]
    let builder = builder.with_icon_templated(icon);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_icon(icon);
    let tray = builder
        .with_id("claude-account-switcher")
        .with_tooltip(t().title)
        .with_menu(Box::new(build_menu(&sw, &busy)))
        .with_menu_on_left_click(true)
        .build()
        .map_err(|e| eprintln!("tray unavailable: {e}"))
        .ok()?;

    let ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        let id = e.id.0.as_str();
        match id {
            "add" => {
                shared.lock().unwrap().request = Some(UiRequest::Add);
                show_window(&ctx);
            }
            "open" => show_window(&ctx),
            "quit" => {
                shared.lock().unwrap().quitting = true;
                // Make sure the UI runs even if the window is hidden, then close.
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                wake(&ctx);
            }
            _ => {
                if let Some(name) = id.strip_prefix("sw:") {
                    start_switch(&ctx, &shared, data_dir.clone(), name.to_string());
                }
                shared.lock().unwrap().menu_dirty = true;
                wake(&ctx);
            }
        }
    })));

    Some(tray)
}

pub fn show_window(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    wake(ctx);
}
