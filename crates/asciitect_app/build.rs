//! Embeds the application icon in the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/asciitect.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/asciitect.ico")
            .compile()
            .expect("the icon is embedded in the executable");
    }
}
