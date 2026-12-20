#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod autostart;
mod core;
mod i18n;
mod theme;
mod tray;

use eframe::egui;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};

pub const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_64.rgba");

/// Loopback port used to keep a single instance: a second launch asks the
/// running one to show its window, then exits.
const INSTANCE_PORT: u16 = 47_291;
const HELLO: &[u8] = b"claude-account-switcher:show";

fn main() -> eframe::Result {
    let args: Vec<String> = std::env::args().collect();
    let start_hidden = args.iter().any(|a| a == "--hidden");

    let listener = match TcpListener::bind(("127.0.0.1", INSTANCE_PORT)) {
        Ok(l) => Some(l),
        Err(_) => {
            if let Ok(mut s) = TcpStream::connect(("127.0.0.1", INSTANCE_PORT)) {
                let _ = s.write_all(HELLO);
                return Ok(());
            }
            None // port taken by something else; run without single-instance
        }
    };

    let sw = core::Switcher::detect();
    let icon = egui::IconData {
        rgba: ICON_RGBA.to_vec(),
        width: 64,
        height: 64,
    };
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Claude Account Switcher")
            .with_app_id("claude-account-switcher")
            .with_inner_size([400.0, 560.0])
            .with_min_inner_size([360.0, 440.0])
            .with_visible(!start_hidden)
            .with_icon(icon),
        ..Default::default()
    };

    eframe::run_native(
        "Claude Account Switcher",
        options,
        Box::new(move |cc| {
            let app = app::App::new(cc, sw, start_hidden);
            if let Some(l) = listener {
                let ctx = cc.egui_ctx.clone();
                std::thread::spawn(move || {
                    for mut s in l.incoming().flatten() {
                        let mut buf = [0u8; 64];
                        let n = s.read(&mut buf).unwrap_or(0);
                        if &buf[..n] == HELLO {
                            tray::show_window(&ctx);
                        }
                    }
                });
            }
            let _ = app.shared();
            Ok(Box::new(app))
        }),
    )
}
