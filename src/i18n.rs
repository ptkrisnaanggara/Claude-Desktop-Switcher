//! UI strings. Indonesian when the system locale is `id*`, English otherwise.

use std::sync::OnceLock;

pub struct Strings {
    // errors & results (core)
    pub err_invalid_name: &'static str,
    pub err_no_data: &'static str,
    pub err_exists: &'static str,
    pub err_conflict: &'static str,
    pub err_move: &'static str,
    pub err_not_found: &'static str,
    pub err_delete_active: &'static str,
    pub err_quit: &'static str,
    pub msg_named: &'static str,
    pub msg_already_active: &'static str,
    pub msg_unnamed_saved: &'static str,
    pub msg_switched: &'static str,
    pub msg_switched_new: &'static str,
    pub msg_renamed: &'static str,
    pub msg_deleted: &'static str,
    pub msg_open_manually: &'static str,

    // main window
    pub title: &'static str,
    pub subtitle: &'static str,
    pub in_use: &'static str,
    pub awaiting_login: &'static str,
    pub unnamed_title: &'static str,
    pub unnamed_sub: &'static str,
    pub name_it: &'static str,
    pub no_account_title: &'static str,
    pub no_account_sub: &'static str,
    pub switching_to: &'static str,
    pub section_others: &'static str,
    pub switch: &'static str,
    pub empty_others: &'static str,
    pub add_account: &'static str,
    pub add_placeholder: &'static str,
    pub add_hint: &'static str,
    pub cont: &'static str,
    pub cancel: &'static str,
    pub save: &'static str,
    pub rename: &'static str,
    pub delete: &'static str,
    pub delete_q: &'static str,

    // settings
    pub settings: &'static str,
    pub set_switching: &'static str,
    pub set_launch: &'static str,
    pub set_launch_d: &'static str,
    pub set_mcp: &'static str,
    pub set_mcp_d: &'static str,
    pub set_app: &'static str,
    pub set_login: &'static str,
    pub set_login_d: &'static str,
    pub set_storage: &'static str,
    pub open_folder: &'static str,
    pub source: &'static str,
    pub unofficial: &'static str,
    pub set_about: &'static str,
    pub about_version: &'static str,
    pub about_body: &'static str,
    pub about_made_by: &'static str,
    pub website: &'static str,
    pub report_issue: &'static str,

    // tray
    pub tray_add: &'static str,
    pub tray_open: &'static str,
    pub tray_quit: &'static str,
    pub tray_unnamed: &'static str,
}

const ID: Strings = Strings {
    err_invalid_name: "Nama tidak valid. Pakai huruf, angka, spasi, titik, _ atau - (maks. 40 karakter).",
    err_no_data: "Belum ada data Claude Desktop. Buka Claude Desktop dan login dulu.",
    err_exists: "Sudah ada akun bernama \"{}\".",
    err_conflict: "Konflik: \"{}\" sudah ada di folder profil. Periksa secara manual.",
    err_move: "Gagal memindahkan data: {}. Tidak ada yang berubah.",
    err_not_found: "Akun \"{}\" tidak ditemukan.",
    err_delete_active: "Akun yang sedang dipakai tidak bisa dihapus.",
    err_quit: "Claude Desktop tidak bisa ditutup. Tutup manual lalu coba lagi.",
    msg_named: "Akun ini sekarang bernama \"{}\".",
    msg_already_active: "\"{}\" sudah aktif.",
    msg_unnamed_saved: "Akun sebelumnya disimpan sebagai \"{}\". ",
    msg_switched: "Berpindah ke \"{}\".",
    msg_switched_new: "Berpindah ke \"{}\". Silakan login di Claude Desktop.",
    msg_renamed: "\"{a}\" sekarang bernama \"{b}\".",
    msg_deleted: "Akun \"{}\" dihapus.",
    msg_open_manually: " Buka Claude Desktop secara manual.",

    title: "Akun Claude",
    subtitle: "untuk Claude Desktop",
    in_use: "Sedang dipakai",
    awaiting_login: "Menunggu login di Claude Desktop",
    unnamed_title: "Akun saat ini",
    unnamed_sub: "Belum diberi nama",
    name_it: "Beri nama",
    no_account_title: "Belum ada akun",
    no_account_sub: "Login di Claude Desktop, lalu kembali ke sini.",
    switching_to: "Berpindah ke {}…",
    section_others: "Ganti ke",
    switch: "Pindah",
    empty_others: "Tambahkan akun kedua untuk mulai berganti akun.",
    add_account: "Tambah akun",
    add_placeholder: "Nama akun, mis. Kerja",
    add_hint: "Claude Desktop akan dibuka tanpa login. Masuk dengan akun baru.",
    cont: "Lanjut",
    cancel: "Batal",
    save: "Simpan",
    rename: "Ganti nama",
    delete: "Hapus",
    delete_q: "Hapus \"{}\"? Sesi login dan data lokalnya ikut terhapus.",

    settings: "Pengaturan",
    set_switching: "Saat berpindah",
    set_launch: "Buka Claude setelah berpindah",
    set_launch_d: "Claude Desktop dijalankan lagi dengan akun tujuan.",
    set_mcp: "Bawa pengaturan MCP",
    set_mcp_d: "Salin claude_desktop_config.json ke akun tujuan.",
    set_app: "Aplikasi",
    set_login: "Jalankan saat login",
    set_login_d: "Ikon langsung tersedia di tray atau menu bar.",
    set_storage: "Penyimpanan",
    open_folder: "Buka folder",
    source: "Kode sumber",
    unofficial: "Proyek komunitas, bukan produk resmi Anthropic.",
    set_about: "Tentang",
    about_version: "Versi {} · Open source, lisensi MIT",
    about_body: "Aplikasi kecil untuk berganti akun Claude Desktop tanpa logout dan login berulang. Semua data tetap di komputer Anda.",
    about_made_by: "Dibuat oleh",
    website: "Situs web",
    report_issue: "Laporkan masalah",

    tray_add: "Tambah akun…",
    tray_open: "Kelola akun…",
    tray_quit: "Keluar",
    tray_unnamed: "Akun saat ini (belum bernama)",
};

const EN: Strings = Strings {
    err_invalid_name: "Invalid name. Use letters, digits, spaces, . _ or - (max 40 characters).",
    err_no_data: "No Claude Desktop data yet. Open Claude Desktop and sign in first.",
    err_exists: "An account named \"{}\" already exists.",
    err_conflict: "Conflict: \"{}\" already exists in the profiles folder. Please check it manually.",
    err_move: "Couldn't move data: {}. Nothing was changed.",
    err_not_found: "Account \"{}\" not found.",
    err_delete_active: "You can't delete the account that's in use.",
    err_quit: "Couldn't quit Claude Desktop. Quit it manually and try again.",
    msg_named: "This account is now called \"{}\".",
    msg_already_active: "\"{}\" is already active.",
    msg_unnamed_saved: "Previous account saved as \"{}\". ",
    msg_switched: "Switched to \"{}\".",
    msg_switched_new: "Switched to \"{}\". Sign in to Claude Desktop.",
    msg_renamed: "\"{a}\" is now called \"{b}\".",
    msg_deleted: "Deleted \"{}\".",
    msg_open_manually: " Open Claude Desktop manually.",

    title: "Claude accounts",
    subtitle: "for Claude Desktop",
    in_use: "In use",
    awaiting_login: "Waiting for sign-in in Claude Desktop",
    unnamed_title: "Current account",
    unnamed_sub: "Not named yet",
    name_it: "Name it",
    no_account_title: "No account yet",
    no_account_sub: "Sign in to Claude Desktop, then come back here.",
    switching_to: "Switching to {}…",
    section_others: "Switch to",
    switch: "Switch",
    empty_others: "Add a second account to start switching.",
    add_account: "Add account",
    add_placeholder: "Account name, e.g. Work",
    add_hint: "Claude Desktop will open signed out. Sign in with the new account.",
    cont: "Continue",
    cancel: "Cancel",
    save: "Save",
    rename: "Rename",
    delete: "Delete",
    delete_q: "Delete \"{}\"? Its sign-in and local data will be removed.",

    settings: "Settings",
    set_switching: "When switching",
    set_launch: "Open Claude after switching",
    set_launch_d: "Relaunch Claude Desktop with the selected account.",
    set_mcp: "Carry over MCP settings",
    set_mcp_d: "Copy claude_desktop_config.json to the selected account.",
    set_app: "App",
    set_login: "Start at login",
    set_login_d: "Keep the icon ready in your tray or menu bar.",
    set_storage: "Storage",
    open_folder: "Open folder",
    source: "Source code",
    unofficial: "Community project, not an official Anthropic product.",
    set_about: "About",
    about_version: "Version {} · Open source, MIT license",
    about_body: "A small app for switching Claude Desktop accounts without signing out and back in. Everything stays on your computer.",
    about_made_by: "Made by",
    website: "Website",
    report_issue: "Report an issue",

    tray_add: "Add account…",
    tray_open: "Manage accounts…",
    tray_quit: "Quit",
    tray_unnamed: "Current account (unnamed)",
};

pub fn t() -> &'static Strings {
    static S: OnceLock<&'static Strings> = OnceLock::new();
    S.get_or_init(|| {
        let forced = std::env::var("CLAUDE_SWITCHER_LANG").ok();
        let loc = forced
            .or_else(sys_locale::get_locale)
            .unwrap_or_default()
            .to_lowercase();
        if loc.starts_with("id") || loc.starts_with("in") {
            &ID
        } else {
            &EN
        }
    })
}

/// Replace the first `{}` with `a`.
pub fn f(s: &str, a: &str) -> String {
    s.replacen("{}", a, 1)
}
