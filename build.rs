fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/black-hole-bin.ico");
        res.set("ProductName", "BlackHoleBin");
        res.set(
            "FileDescription",
            "BlackHoleBin - 桌面黑洞回收站",
        );
        res.set(
            "LegalCopyright",
            "Copyright (c) 2026 BlackHoleBin contributors",
        );
        res.set("OriginalFilename", "BlackHoleBin.exe");
        res.set("CompanyName", "BlackHoleBin");
        if let Err(e) = res.compile() {
            println!("cargo:warning=icon resource skipped: {e}");
        }
    }
}
