//! Core logic: locating Claude Desktop's data folder, profiles, detecting /
//! quitting / launching Claude Desktop, and swapping profiles.
//!
//! Each account is a complete copy of Claude Desktop's data folder, kept in
//! `<data folder>-profiles/<name>`. Switching = quit Claude, rename folders
//! (instant, same disk), relaunch Claude.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::i18n::{f, t};

pub const STATE_FILE: &str = ".switcher.json";
pub const CONFIG_NAME: &str = "claude_desktop_config.json";

pub type Res<T> = Result<T, String>;

#[derive(Serialize, Deserialize, Default, Clone)]
pub struct State {
    pub active: Option<String>,
}

pub struct Switcher {
    pub data_dir: PathBuf,
    pub root: PathBuf,
}

fn env_path(key: &str) -> Option<PathBuf> {
    std::env::var_os(key)
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
}

fn home() -> PathBuf {
    env_path("HOME")
        .or_else(|| env_path("USERPROFILE"))
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn candidate_data_dirs() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        vec![home().join("Library/Application Support/Claude")]
    } else if cfg!(windows) {
        let appdata = env_path("APPDATA").unwrap_or_else(|| home().join("AppData\\Roaming"));
        let local = env_path("LOCALAPPDATA").unwrap_or_else(|| home().join("AppData\\Local"));
        let mut v = vec![appdata.join("Claude")];
        // Microsoft Store / MSIX install
        if let Ok(rd) = fs::read_dir(local.join("Packages")) {
            for e in rd.flatten() {
                if e.file_name().to_string_lossy().starts_with("Claude_") {
                    v.push(e.path().join("LocalCache\\Roaming\\Claude"));
                }
            }
        }
        v
    } else {
        let cfg = env_path("XDG_CONFIG_HOME").unwrap_or_else(|| home().join(".config"));
        vec![cfg.join("Claude")]
    }
}

pub fn profiles_root(data_dir: &Path) -> PathBuf {
    let name = data_dir
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "Claude".into());
    data_dir.with_file_name(format!("{name}-profiles"))
}

pub fn valid_name(name: &str) -> Res<String> {
    let n = name.trim();
    let ok = !n.is_empty()
        && n.len() <= 40
        && !n.starts_with('.')
        && n.chars()
            .all(|c| c.is_ascii_alphanumeric() || "._- ".contains(c));
    if ok {
        Ok(n.to_string())
    } else {
        Err(t().err_invalid_name.to_string())
    }
}

impl Switcher {
    pub fn detect() -> Self {
        let data_dir = if let Some(p) = env_path("CLAUDE_DATA_DIR") {
            p
        } else {
            let c = candidate_data_dirs();
            c.iter()
                .find(|p| p.exists())
                .or_else(|| c.iter().find(|p| profiles_root(p).exists()))
                .cloned()
                .unwrap_or_else(|| c[0].clone())
        };
        Self::with_dir(data_dir)
    }

    pub fn with_dir(data_dir: PathBuf) -> Self {
        let root = profiles_root(&data_dir);
        Self { data_dir, root }
    }

    pub fn state(&self) -> State {
        fs::read_to_string(self.root.join(STATE_FILE))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    fn save_state(&self, st: &State) -> Res<()> {
        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;
        let s = serde_json::to_string_pretty(st).map_err(|e| e.to_string())?;
        fs::write(self.root.join(STATE_FILE), s).map_err(|e| e.to_string())
    }

    pub fn has_active_data(&self) -> bool {
        self.data_dir.exists()
    }

    /// Stored profiles (excluding the active one).
    pub fn stored_profiles(&self) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(&self.root)
            .map(|rd| {
                rd.flatten()
                    .filter(|e| e.path().is_dir())
                    .map(|e| e.file_name().to_string_lossy().to_string())
                    .filter(|n| !n.starts_with('.'))
                    .collect()
            })
            .unwrap_or_default();
        v.sort_by_key(|s| s.to_lowercase());
        v
    }

    /// Give the currently signed-in account a name.
    pub fn name_active(&self, name: &str) -> Res<String> {
        let name = valid_name(name)?;
        if !self.has_active_data() {
            return Err(t().err_no_data.into());
        }
        if self.root.join(&name).exists() {
            return Err(f(t().err_exists, &name));
        }
        let mut st = self.state();
        st.active = Some(name.clone());
        self.save_state(&st)?;
        Ok(f(t().msg_named, &name))
    }

    pub fn profile_exists(&self, name: &str) -> bool {
        self.root.join(name).exists()
    }

    /// Switch to profile `target`. If it doesn't exist, start a fresh profile (new sign-in).
    /// Claude Desktop must be closed before calling this.
    pub fn switch(&self, target: &str, share_config: bool) -> Res<String> {
        let target = valid_name(target)?;
        let mut st = self.state();
        if st.active.as_deref() == Some(target.as_str()) {
            return Ok(f(t().msg_already_active, &target));
        }
        let target_dir = self.root.join(&target);
        let is_new = !target_dir.exists();

        let mut active = st.active.clone();
        let mut note = String::new();
        if self.has_active_data() && active.is_none() {
            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            let n = format!("akun-{ts}");
            note = f(t().msg_unnamed_saved, &n);
            active = Some(n);
        }
        if let Some(a) = &active
            && self.has_active_data()
            && self.root.join(a).exists()
        {
            return Err(f(t().err_conflict, a));
        }

        fs::create_dir_all(&self.root).map_err(|e| e.to_string())?;

        let shared_cfg = if share_config {
            fs::read(self.data_dir.join(CONFIG_NAME)).ok()
        } else {
            None
        };

        let mut parked: Option<PathBuf> = None;
        if self.has_active_data() {
            let p = self.root.join(active.as_ref().unwrap());
            fs::rename(&self.data_dir, &p).map_err(|e| f(t().err_move, &e.to_string()))?;
            parked = Some(p);
        }
        if !is_new && let Err(e) = fs::rename(&target_dir, &self.data_dir) {
            {
                if let Some(p) = &parked {
                    let _ = fs::rename(p, &self.data_dir); // roll back
                }
                return Err(f(t().err_move, &e.to_string()));
            }
        }
        if let Some(bytes) = shared_cfg {
            let _ = fs::create_dir_all(&self.data_dir);
            let _ = fs::write(self.data_dir.join(CONFIG_NAME), bytes);
        }

        st.active = Some(target.clone());
        self.save_state(&st)?;
        let msg = if is_new {
            t().msg_switched_new
        } else {
            t().msg_switched
        };
        Ok(note + &f(msg, &target))
    }

    pub fn rename(&self, old: &str, new: &str) -> Res<String> {
        let (old, new) = (valid_name(old)?, valid_name(new)?);
        let mut st = self.state();
        if self.root.join(&new).exists() || st.active.as_deref() == Some(new.as_str()) {
            return Err(f(t().err_exists, &new));
        }
        if st.active.as_deref() == Some(old.as_str()) {
            st.active = Some(new.clone());
            self.save_state(&st)?;
        } else if self.root.join(&old).exists() {
            fs::rename(self.root.join(&old), self.root.join(&new)).map_err(|e| e.to_string())?;
        } else {
            return Err(f(t().err_not_found, &old));
        }
        Ok(t().msg_renamed.replace("{a}", &old).replace("{b}", &new))
    }

    pub fn delete(&self, name: &str) -> Res<String> {
        let name = valid_name(name)?;
        if self.state().active.as_deref() == Some(name.as_str()) {
            return Err(t().err_delete_active.into());
        }
        let p = self.root.join(&name);
        if !p.exists() {
            return Err(f(t().err_not_found, &name));
        }
        fs::remove_dir_all(&p).map_err(|e| e.to_string())?;
        Ok(f(t().msg_deleted, &name))
    }
}

// ------------------------------------------------------------------ processes

fn cmd(program: &str) -> Command {
    #[allow(unused_mut)]
    let mut c = Command::new(program);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    c
}

#[cfg(windows)]
const WIN_FILTER: &str = "Get-Process claude -ErrorAction SilentlyContinue | \
    Where-Object { $_.Path -match 'AnthropicClaude|WindowsApps' }";

#[cfg(windows)]
fn ps(script: &str) -> String {
    cmd("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", script])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
        .unwrap_or_default()
}

#[cfg(target_os = "linux")]
fn linux_pids() -> Vec<i32> {
    let me = std::process::id() as i32;
    let mut v = vec![];
    if let Ok(rd) = fs::read_dir("/proc") {
        for e in rd.flatten() {
            let Ok(pid) = e.file_name().to_string_lossy().parse::<i32>() else {
                continue;
            };
            if pid == me {
                continue;
            }
            let Ok(exe) = fs::read_link(e.path().join("exe")) else {
                continue;
            };
            let low = exe.to_string_lossy().to_lowercase();
            if low.contains("claude-desktop") || low.contains("/claude/claude") {
                v.push(pid);
            }
        }
    }
    v
}

pub fn claude_running() -> bool {
    #[cfg(target_os = "macos")]
    {
        return cmd("pgrep")
            .args(["-x", "Claude"])
            .output()
            .map(|o| !o.stdout.is_empty())
            .unwrap_or(false);
    }
    #[cfg(windows)]
    {
        return !ps(&format!("{WIN_FILTER} | Select-Object -ExpandProperty Id"))
            .trim()
            .is_empty();
    }
    #[cfg(target_os = "linux")]
    {
        return !linux_pids().is_empty();
    }
    #[allow(unreachable_code)]
    false
}

fn wait_closed(secs: u64) -> bool {
    for _ in 0..secs * 2 {
        if !claude_running() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(500));
    }
    !claude_running()
}

pub fn quit_claude() -> bool {
    #[cfg(target_os = "macos")]
    let _ = cmd("osascript")
        .args(["-e", "quit app \"Claude\""])
        .status();
    #[cfg(windows)]
    ps(&format!(
        "{WIN_FILTER} | ForEach-Object {{ $_.CloseMainWindow() | Out-Null }}"
    ));
    #[cfg(target_os = "linux")]
    for p in linux_pids() {
        let _ = cmd("kill").args(["-TERM", &p.to_string()]).status();
    }

    if wait_closed(10) {
        return true;
    }

    // Force quit
    #[cfg(target_os = "macos")]
    let _ = cmd("pkill").args(["-x", "Claude"]).status();
    #[cfg(windows)]
    ps(&format!("{WIN_FILTER} | Stop-Process -Force"));
    #[cfg(target_os = "linux")]
    for p in linux_pids() {
        let _ = cmd("kill").args(["-KILL", &p.to_string()]).status();
    }
    wait_closed(3)
}

pub fn launch_claude() -> bool {
    #[cfg(target_os = "macos")]
    {
        return cmd("open").args(["-a", "Claude"]).spawn().is_ok();
    }
    #[cfg(windows)]
    {
        if let Some(local) = env_path("LOCALAPPDATA") {
            let exe = local.join("AnthropicClaude\\claude.exe");
            if exe.exists() && cmd(&exe.to_string_lossy()).spawn().is_ok() {
                return true;
            }
        }
        // Store version: launch through AppsFolder
        let id = ps(
            "(Get-StartApps | Where-Object { $_.Name -eq 'Claude' } | Select-Object -First 1).AppID",
        );
        let id = id.trim();
        if !id.is_empty() {
            return cmd("explorer")
                .arg(format!("shell:AppsFolder\\{id}"))
                .spawn()
                .is_ok();
        }
        return false;
    }
    #[cfg(target_os = "linux")]
    {
        for c in ["claude-desktop", "claude-desktop-bin"] {
            if Command::new(c).spawn().is_ok() {
                return true;
            }
        }
        return false;
    }
    #[allow(unreachable_code)]
    false
}

pub fn open_folder(p: &Path) {
    let prog = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(windows) {
        "explorer"
    } else {
        "xdg-open"
    };
    let _ = Command::new(prog).arg(p).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn full_flow() {
        let base = std::env::temp_dir().join(format!("cs-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let data = base.join("Claude");
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("cookie"), "A").unwrap();
        fs::write(data.join(CONFIG_NAME), "{}").unwrap();
        let s = Switcher::with_dir(data.clone());

        s.name_active("kerja").unwrap();
        s.switch("pribadi", false).unwrap();
        assert!(!data.exists());
        fs::create_dir_all(&data).unwrap();
        fs::write(data.join("cookie"), "B").unwrap();
        s.switch("kerja", false).unwrap();
        assert_eq!(fs::read_to_string(data.join("cookie")).unwrap(), "A");
        s.switch("pribadi", true).unwrap();
        assert_eq!(fs::read_to_string(data.join("cookie")).unwrap(), "B");
        assert!(data.join(CONFIG_NAME).exists());
        assert!(s.delete("pribadi").is_err());
        s.rename("kerja", "kantor").unwrap();
        assert_eq!(s.stored_profiles(), vec!["kantor".to_string()]);
        s.delete("kantor").unwrap();
        assert!(s.stored_profiles().is_empty());
        assert!(valid_name("../x").is_err());
        fs::remove_dir_all(&base).unwrap();
    }
}
