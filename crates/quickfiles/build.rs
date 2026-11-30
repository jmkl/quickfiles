fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico"); // stored as resource ID 1
        res.set("ProductName", "quickfile");
        res.set("FileDescription", "Quick Search using Everything-IPC api");
        res.compile().expect("failed to embed Windows resources");
    }
}
