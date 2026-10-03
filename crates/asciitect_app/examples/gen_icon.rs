//! Writes the application icon. Run after changing `icon.rs`:
//! `cargo run -p asciitect_app --example gen_icon`

fn main() -> std::io::Result<()> {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/asciitect.ico");
    std::fs::write(path, asciitect_app::icon::ico())
}
