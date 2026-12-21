<p align="center">
  <img src="assets/icon_256.png" width="96" alt="">
</p>

<h1 align="center">Claude Account Switcher</h1>

<p align="center">
  Switch between Claude Desktop accounts from your tray or menu bar — no signing out and back in.<br>
  Windows · macOS · Linux · written in Rust<br>
  <a href="https://ptkrisnaanggara.github.io/Claude-Desktop-Switcher/"><strong>Website</strong></a> ·
  <a href="https://github.com/ptkrisnaanggara/Claude-Desktop-Switcher/releases/latest"><strong>Download</strong></a>
</p>

<p align="center">
  <img src="docs/screenshot.png" alt="Claude Account Switcher: account list, account menu and settings">
</p>

> **Unofficial.** A community project, not affiliated with or endorsed by Anthropic.

## Features

- **Lives in the tray / menu bar.** Click the icon, pick an account, done. The active account is ticked.
- **Add an account from the tray.** Claude Desktop reopens signed out; sign in and it's saved.
- **Fast and safe swaps.** Profiles are swapped by renaming folders on the same disk — instant, no copying. If anything fails midway, it rolls back.
- **Quits and relaunches Claude Desktop for you.**
- **Optional:** carry your MCP server config (`claude_desktop_config.json`) across accounts, start at login.
- Light and dark themes that follow your system. English and Bahasa Indonesia.
- Single small native binary. No Electron, no runtime.

## Install

Grab the latest build from **[Releases](../../releases)**:

| OS | File | Notes |
|---|---|---|
| Windows 10/11 | `ClaudeAccountSwitcher-…-windows-setup.exe` | No admin needed. Builds aren't code-signed yet: on SmartScreen choose **More info → Run anyway**. A portable `.exe` is also available. |
| macOS 11+ | `ClaudeAccountSwitcher-…-macos.dmg` | Universal (Apple Silicon + Intel). Not notarized yet: right-click the app → **Open** the first time. Allow *Automation* when asked so it can quit Claude. |
| Linux | `.deb` or `.tar.gz` | Tray needs a StatusNotifierItem host: KDE, XFCE, Cinnamon… On GNOME install the *AppIndicator* extension. Without a tray host it works as a normal window. |

## How it works

Claude Desktop keeps your sign-in inside its data folder:

| OS | Data folder |
|---|---|
| Windows | `%APPDATA%\Claude` (Store build: `%LOCALAPPDATA%\Packages\Claude_*\LocalCache\Roaming\Claude`) |
| macOS | `~/Library/Application Support/Claude` |
| Linux | `~/.config/Claude` |

Each account is that whole folder, parked next to it in `Claude-profiles/<name>`. Switching quits Claude Desktop, renames the active folder into `Claude-profiles/`, renames the target into place, and starts Claude again. Nothing leaves your machine; the app makes no network requests.

Set `CLAUDE_DATA_DIR` to point at a different data folder.

## Build from source

Requires [Rust](https://rustup.rs) (stable).

```sh
cargo run --release
```

Packaging scripts write to `dist/`:

| OS | Command | Output |
|---|---|---|
| Windows | `powershell -ExecutionPolicy Bypass -File packaging\windows\build.ps1` (needs [Inno Setup 6](https://jrsoftware.org/isinfo.php)) | installer + portable `.exe` |
| macOS | `packaging/macos/build.sh` | universal `.dmg` |
| Linux | `packaging/linux/build-deb.sh` | `.deb` + `.tar.gz` |

To release, bump `version` in `Cargo.toml` and push to `main`: the **Release** workflow builds all three, tags `v<version>` and publishes a GitHub Release.

### Project layout

```
src/core.rs      profiles, folder swapping, quitting/launching Claude Desktop
src/app.rs       the window (egui)
src/tray.rs      tray / menu bar icon and menu (tray-icon; ksni on Linux)
src/theme.rs     palette, fonts, small widgets
src/i18n.rs      English + Indonesian strings
src/autostart.rs start-at-login
```

## Contributing

Issues and pull requests are welcome — especially testing on different Claude Desktop versions and Linux desktops, and translations (add a `Strings` table in `src/i18n.rs`).

## Bahasa Indonesia

Aplikasi kecil untuk berganti akun Claude Desktop langsung dari ikon di tray (Windows/Linux) atau menu bar (macOS). Klik ikon → pilih akun → selesai. Untuk menambah akun, pilih **Tambah akun…**; Claude Desktop akan terbuka tanpa login, lalu masuk dengan akun baru. Bahasa antarmuka mengikuti bahasa sistem.

## About

Claude Account Switcher is built by [Krisna Anggara](https://github.com/ptkrisnaanggara). It started as a small script for switching Claude Desktop accounts and grew into a tray app for Windows, macOS and Linux. It's a community project and isn't affiliated with Anthropic.

The website lives in [`docs/`](docs/) and is served with GitHub Pages.

## License

[MIT](LICENSE). Bundled fonts: Lora ([OFL](assets/fonts/OFL-Lora.txt)) and DM Sans ([OFL](assets/fonts/OFL-DMSans.txt)); icons: [Phosphor](https://phosphoricons.com) (MIT).
