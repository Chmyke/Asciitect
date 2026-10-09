#![cfg(target_os = "windows")]

use asciitect_core::{Cell, ColorId, Document, Font, Palette, Rgb};
use asciitect_io::{GifOptions, export_gif};

#[test]
fn windows_decoder_independently_confirms_transparency_local_palettes_and_loop_seam() {
    let dir = tempfile::tempdir().unwrap();
    for local in [false, true] {
        let mut doc = Document::new(512, 2, Font::new(1, 1).unwrap()).unwrap();
        doc.add_frame(120);
        doc.add_frame(100);
        doc.palette = Palette::from_colors(
            (0..600u16)
                .map(|v| Rgb::new((v >> 8) as u8, v as u8, 64))
                .collect(),
        );
        for frame in 0..3 {
            for x in 0..200 {
                let color = if local {
                    frame * 200 + x as usize
                } else {
                    frame
                };
                doc.cel_mut(0, frame).unwrap().set(
                    x + frame as i32 * 30,
                    0,
                    Cell {
                        ink: None,
                        bg: Some(ColorId(color as u32)),
                    },
                );
            }
        }
        let name = if local { "local" } else { "global" };
        let result = export_gif(
            &doc,
            GifOptions {
                scale: 1,
                looping: true,
            },
        )
        .unwrap();
        std::fs::write(dir.path().join(format!("{name}.gif")), &result.bytes).unwrap();
        for frame in 0..3 {
            let image = asciitect_render::render_frame(&doc, frame, 1).unwrap();
            std::fs::write(dir.path().join(format!("{name}-{frame}.rgba")), image.rgba).unwrap();
        }
    }
    // PITFALL: Windows PowerShell may disallow script files; these are local test commands.
    let script = format!(
        "& {{ {} }} -Directory $env:ASCIITECT_GIF_TEST_DIR",
        include_str!("../../../scripts/check-gif-decoder.ps1")
    );
    let output = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command"])
        .arg(script)
        .env("ASCIITECT_GIF_TEST_DIR", dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
