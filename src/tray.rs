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
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, TrayIconEvent};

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

    // Remember where the icon is, so the window can open next to it.
    let sh = shared.clone();
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click { rect, position, .. } = e {
            let r = if rect.size.width > 0 {
                (
                    rect.position.x,
                    rect.position.y,
                    rect.size.width as f64,
                    rect.size.height as f64,
                )
            } else {
                (position.x, position.y, 0.0, 0.0)
            };
            if r.0 != 0.0 || r.1 != 0.0 {
                sh.lock().unwrap().tray_rect = Some(r);
            }
        }
    }));

    let ctx = ctx.clone();
    MenuEvent::set_event_handler(Some(Arc::new(move |e: MenuEvent| {
        let id = e.id.0.as_str();
        match id {
            "add" => {
                shared.lock().unwrap().request = Some(UiRequest::Add);
                show_near_tray(&ctx, &shared);
            }
            "open" => show_near_tray(&ctx, &shared),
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

/// Show the window like a menu-bar popover: just below the icon when the bar is
/// at the top of the screen (macOS, most Linux panels), just above it when the
/// taskbar is at the bottom (Windows). Falls back to the system's placement.
pub fn show_near_tray(ctx: &egui::Context, shared: &Arc<Mutex<Shared>>) {
    let rect = shared.lock().unwrap().tray_rect;
    if let Some((x, y, w, h)) = rect {
        let (ppp, monitor, outer) = ctx.input(|i| {
            let v = i.viewport();
            (v.native_pixels_per_point, v.monitor_size, v.outer_rect)
        });
        let ppp = ppp.unwrap_or(1.0).max(0.5) as f64;
        let (win_w, win_h) = outer
            .map(|r| (r.width() as f64, r.height() as f64))
            .unwrap_or((400.0, 590.0));
        let (ix, iy, iw, ih) = (x / ppp, y / ppp, w / ppp, h / ppp);
        let gap = 6.0;
        let mut px = ix + iw / 2.0 - win_w / 2.0;
        let bar_at_top = match monitor {
            Some(m) => iy < m.y as f64 / 2.0,
            None => iy < 300.0,
        };
        let py = if bar_at_top {
            iy + ih + gap
        } else {
            iy - win_h - gap
        };
        if let Some(m) = monitor {
            px = px.min(m.x as f64 - win_w - 8.0);
        }
        px = px.max(8.0);
        ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(egui::pos2(
            px as f32,
            py.max(0.0) as f32,
        )));
    }
    show_window(ctx);
}

pub fn show_window(ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    wake(ctx);
}
