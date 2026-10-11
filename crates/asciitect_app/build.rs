//! Embeds the application icon and its name in the Windows executable.

fn main() {
    println!("cargo:rerun-if-changed=assets/asciitect.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/asciitect.ico")
            // Windows shows the description as the program's name: task manager, "Open with".
            .set("FileDescription", "Asciitect")
            .set("ProductName", "Asciitect")
            .set("CompanyName", "Mickael Mancini")
            .set("LegalCopyright", "Copyright (c) 2026 Mickael Mancini")
            .compile()
            .expect("the icon is embedded in the executable");
    }
}
