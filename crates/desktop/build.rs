//! Build script: on Windows, embeds the app icon and the product name in `rusty_marko.exe`, so
//! Explorer and the taskbar show them. Other platforms need nothing at build time.

fn main() {
    println!("cargo::rerun-if-changed=../../assets/icon/rusty-marko.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut resource = winresource::WindowsResource::new();
        resource
            .set_icon("../../assets/icon/rusty-marko.ico")
            .set("ProductName", "Rusty Marko")
            .set("FileDescription", "Rusty Marko");
        resource
            .compile()
            .expect("embedding the Windows icon failed");
    }
}
