fn main() {
    // Embed the icon and version info into the Windows .exe (skipped if no rc tool is found)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico")
            .set("ProductName", "Claude Account Switcher")
            .set("FileDescription", "Claude Account Switcher");
        if let Err(e) = res.compile() {
            println!("cargo:warning=exe icon skipped: {e}");
        }
    }
}
