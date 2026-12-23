fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_WINDOWS").is_ok() {
        winresource::WindowsResource::new()
            .set_icon("assets/icon.ico")
            .set("ProductName", "Yesterday's Ghost")
            .set("FileDescription", "Yesterday's Ghost")
            .set("LegalCopyright", "MIT licence")
            .compile()
            .expect("the icon and version details");
    }
}
