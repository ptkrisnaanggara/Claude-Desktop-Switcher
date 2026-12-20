//! "Start at login" support.

use auto_launch::{AutoLaunch, AutoLaunchBuilder};

pub fn build() -> Option<AutoLaunch> {
    let exe = std::env::current_exe().ok()?;
    // On macOS register the .app bundle, not the binary inside it.
    let path = if cfg!(target_os = "macos") {
        exe.ancestors()
            .find(|p| p.extension().is_some_and(|e| e == "app"))
            .map(|p| p.to_path_buf())
            .unwrap_or(exe)
    } else {
        exe
    };
    AutoLaunchBuilder::new()
        .set_app_name("Claude Account Switcher")
        .set_app_path(&path.to_string_lossy())
        .set_args(&["--hidden"])
        .build()
        .ok()
}
