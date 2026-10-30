use std::sync::Arc;

use asciitect_core::{
    Cell, CellShape, ColorId, Document, Font, GlyphId, Ink, Palette, Rgb, Session,
};
use asciitect_io::{
    GifError, GifJob, GifOptions, GifPlayback, Job, Step, export_gif, gif_dimensions,
};
use asciitect_render::render_frame;
use asciitect_text::GifDefect;

#[allow(dead_code)]
mod support;

#[test]
fn a_block_exports_the_same_gif_as_its_copies() {
    let (block, dense) = support::blocks::block_and_dense();
    assert!(!block.is_dense() && dense.is_dense());
    for scale in [1, 3] {
        let options = GifOptions {
            scale,
            looping: true,
        };
        let shared = export_gif(&block, options).unwrap();
        let copies = export_gif(&dense, options).unwrap();
        assert!(shared.bytes == copies.bytes, "scale {scale}");
        assert_eq!(shared.timing_adjusted, copies.timing_adjusted);
    }
}

fn drawing() -> Document {
    let mut doc = Document::new(3, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
    doc.add_frame(125);
    for (frame, x, color) in [(0, 0, 0), (1, 2, 1)] {
        doc.cel_mut(0, frame).unwrap().set(
            x,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(color)),
            },
        );
    }
    doc
}

#[test]
fn the_default_options_are_scale_four_looping() {
    assert_eq!(
        GifOptions::default(),
        GifOptions {
            scale: 4,
            looping: true,
        }
    );
}

#[test]
fn gif_preserves_scaled_pixels_transparency_and_loop_seam() {
    let doc = drawing();
    let encoded = export_gif(
        &doc,
        GifOptions {
            scale: 2,
            looping: true,
        },
    )
    .unwrap();
    assert!(encoded.timing_adjusted);
    let mut playback = GifPlayback::new(Arc::from(encoded.bytes)).unwrap();
    assert!(playback.looping());
    for (frame, delay) in [(0, 100), (1, 130), (0, 100)] {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, frame, 2).unwrap());
        assert_eq!(playback.delay_ms(), delay);
    }
}

#[test]
fn one_shot_playback_stops_on_the_last_image() {
    let doc = drawing();
    let encoded = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(encoded.bytes)).unwrap();
    assert!(!playback.looping());
    assert!(playback.advance().unwrap());
    assert!(playback.advance().unwrap());
    assert!(!playback.advance().unwrap());
    assert_eq!(playback.image(), &render_frame(&doc, 1, 1).unwrap());
    assert!(
        !playback.advance().unwrap(),
        "an ended playback stays ended"
    );
    assert_eq!(playback.image(), &render_frame(&doc, 1, 1).unwrap());
}

#[test]
fn unused_document_colors_do_not_force_quantization_or_rejection() {
    let mut doc = drawing();
    for value in 0..300u16 {
        doc.palette
            .push(Rgb::new((value >> 8) as u8, value as u8, 0));
    }
    assert!(
        export_gif(
            &doc,
            GifOptions {
                scale: 1,
                looping: true
            }
        )
        .is_ok()
    );
}

#[test]
fn rejects_excess_colors_and_invalid_scales_without_changing_document() {
    let mut doc = Document::new(257, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(
        (0..257u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for x in 0..257 {
        doc.cel_mut(0, 0).unwrap().set(
            x,
            0,
            Cell {
                ink: None,
                bg: Some(ColorId(x as u32)),
            },
        );
    }
    let before = doc.clone();
    let error = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap_err();
    assert!(error.to_string().contains("colors"));
    assert_eq!(doc, before);
    assert!(
        export_gif(
            &drawing(),
            GifOptions {
                scale: 0,
                looping: true
            }
        )
        .is_err()
    );
}

#[test]
fn local_palettes_preserve_more_than_256_colors_across_the_animation() {
    let mut doc = Document::new(256, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(100);
    doc.palette = Palette::from_colors(
        (0..512u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for frame in 0..2 {
        for x in 0..256 {
            doc.cel_mut(0, frame).unwrap().set(
                x,
                0,
                Cell {
                    ink: None,
                    bg: Some(ColorId(frame as u32 * 256 + x as u32)),
                },
            );
        }
    }
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    for frame in 0..2 {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, frame, 1).unwrap());
    }
}

#[test]
fn an_opaque_image_of_256_colors_exports_beside_an_image_with_transparency() {
    // Each image fits a table of its own: the first needs no transparent entry.
    let mut doc = Document::new(256, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(100);
    doc.palette = Palette::from_colors(
        (0..512u16)
            .map(|n| Rgb::new((n >> 8) as u8, n as u8, 0))
            .collect(),
    );
    for frame in 0..2 {
        for x in 0..256 {
            let bg = (frame == 0 || x > 0).then_some(ColorId(frame as u32 * 256 + x as u32));
            doc.cel_mut(0, frame)
                .unwrap()
                .set(x, 0, Cell { ink: None, bg });
        }
    }
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    for frame in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, frame, 1).unwrap());
    }
}

#[test]
fn an_unchanged_opaque_block_survives_a_change_elsewhere_in_a_transparent_animation() {
    // With transparency each image is cleared before the next, so the next must redraw what
    // stays the same, not only what changed.
    let mut doc = Document::new(64, 8, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(vec![
        Rgb::new(9, 9, 9),
        Rgb::new(200, 0, 0),
        Rgb::new(0, 200, 0),
    ]);
    doc.add_frame(100);
    for frame in 0..2 {
        let grid = doc.cel_mut(0, frame).unwrap();
        for y in 0..8 {
            for x in 0..8 {
                grid.set(
                    x,
                    y,
                    Cell {
                        ink: None,
                        bg: Some(ColorId(0)),
                    },
                );
            }
        }
        grid.set(
            63,
            7,
            Cell {
                ink: None,
                bg: Some(ColorId(1 + frame as u32)),
            },
        );
    }
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    for frame in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, frame, 1).unwrap());
    }
}

#[test]
fn identical_images_merge_and_long_delays_survive_block_splitting() {
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(700_000);
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    assert!(!result.timing_adjusted);
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    let mut durations = Vec::new();
    while playback.advance().unwrap() {
        durations.push(playback.delay_ms());
        assert_eq!(playback.image().rgba, [0, 0, 0, 0]);
    }
    assert_eq!(durations, [655_350, 44_750]);
}

fn first_lasts(doc: &mut Document, ms: u32) {
    let edit = asciitect_core::TimelineEdit::Duration { index: 0, ms };
    asciitect_core::apply(doc, &asciitect_core::Op::Timeline(edit)).unwrap();
}

#[test]
fn identical_frames_merged_keep_their_total_duration_rounded_once() {
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    let delays = |doc: &Document| {
        let result = export_gif(doc, options).unwrap();
        let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
        let mut delays = Vec::new();
        while playback.advance().unwrap() {
            delays.push(playback.delay_ms());
        }
        (delays, result.timing_adjusted)
    };
    // A hundred frames of 1 ms are one image of 100 ms, exactly.
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    first_lasts(&mut doc, 1);
    for _ in 1..100 {
        doc.add_frame(1);
    }
    assert_eq!(delays(&doc), (vec![100], false));
    // Three of 15 ms are 45 ms, rounded once to 50 ms (not three times to 60 ms).
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    first_lasts(&mut doc, 15);
    doc.add_frame(15);
    doc.add_frame(15);
    assert_eq!(delays(&doc), (vec![50], true));
}

/// Frames of `durations`, each a different color from the one before, and the delays the
/// exported GIF plays with whether it says the timing was adjusted.
fn delays_of_different_frames(durations: &[u32]) -> (Vec<u32>, bool) {
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors(vec![Rgb::new(255, 0, 0), Rgb::new(0, 0, 255)]);
    first_lasts(&mut doc, durations[0]);
    for &ms in &durations[1..] {
        doc.add_frame(ms);
    }
    for frame in 0..durations.len() {
        let bg = Some(ColorId(frame as u32 % 2));
        doc.cel_mut(0, frame)
            .unwrap()
            .set(0, 0, Cell { ink: None, bg });
    }
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    let result = export_gif(&doc, options).unwrap();
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    let mut delays = Vec::new();
    while playback.advance().unwrap() {
        delays.push(playback.delay_ms());
    }
    (delays, result.timing_adjusted)
}

#[test]
fn no_image_lasts_under_twenty_ms_which_browsers_would_slow_to_a_hundred() {
    let (delays, adjusted) = delays_of_different_frames(&[10; 8]);
    assert_eq!(delays, [20; 8]);
    assert!(adjusted);
    let (delays, adjusted) = delays_of_different_frames(&[1, 0, 15, 19]);
    assert_eq!(delays, [20; 4]);
    assert!(adjusted);
}

#[test]
fn rounding_is_carried_to_the_next_image_so_the_total_stays_within_ten_ms() {
    // Twelve frames of 25 ms end at 25, 50, 75... ms: each image ends on the nearest 10 ms.
    let (delays, adjusted) = delays_of_different_frames(&[25; 12]);
    assert_eq!(delays, [30, 20].repeat(6));
    assert!(adjusted);
    let (delays, _) = delays_of_different_frames(&[15; 40]);
    assert!(delays.iter().all(|&ms| ms >= 20), "{delays:?}");
    // What the 20 ms floor adds is taken back from the first image long enough to give it.
    let (delays, _) = delays_of_different_frames(&[15, 15, 15, 100]);
    assert_eq!(delays, [20, 20, 20, 90]);
    let (delays, _) = delays_of_different_frames(&[15, 35].repeat(10));
    assert_eq!(delays, [20, 30].repeat(10));
    for durations in [
        &[25; 12][..],
        &[15, 15, 15, 100],
        &[33; 30],
        &[47, 21, 58, 125, 34],
    ] {
        let (delays, _) = delays_of_different_frames(durations);
        let encoded: u32 = delays.iter().sum();
        let document: u32 = durations.iter().sum();
        assert!(
            encoded.abs_diff(document) <= 10,
            "{durations:?} gave {delays:?}"
        );
    }
}

#[test]
fn exact_multiples_of_ten_from_twenty_ms_are_kept_as_they_are() {
    let durations = [20, 30, 100, 1230, 20, 650];
    assert_eq!(
        delays_of_different_frames(&durations),
        (durations.to_vec(), false)
    );
}

#[test]
fn a_delay_split_into_blocks_leaves_no_last_block_under_twenty_ms() {
    // 655 360 ms is 65 536 ticks: one more than a block holds.
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    first_lasts(&mut doc, 655_360);
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    assert!(!result.timing_adjusted);
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    let mut durations = Vec::new();
    while playback.advance().unwrap() {
        durations.push(playback.delay_ms());
    }
    assert_eq!(durations, [655_340, 20]);
}

#[test]
fn sparse_opaque_changes_are_encoded_as_smaller_rectangles() {
    let mut doc = Document::new(128, 32, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(100);
    for frame in 0..2 {
        for y in 0..32 {
            for x in 0..128 {
                doc.cel_mut(0, frame).unwrap().set(
                    x,
                    y,
                    Cell {
                        ink: None,
                        bg: Some(ColorId(0)),
                    },
                );
            }
        }
    }
    doc.cel_mut(0, 1).unwrap().set(
        30,
        10,
        Cell {
            ink: None,
            bg: Some(ColorId(1)),
        },
    );
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 2,
            looping: true,
        },
    )
    .unwrap();
    let mut decoder = gif::DecodeOptions::new()
        .read_info(result.bytes.as_slice())
        .unwrap();
    assert_eq!(decoder.read_next_frame().unwrap().unwrap().width, 256);
    let frame = decoder.read_next_frame().unwrap().unwrap();
    assert_eq!(
        (frame.left, frame.top, frame.width, frame.height),
        (60, 20, 2, 2)
    );
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    for index in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, index, 2).unwrap());
    }
}

#[test]
fn an_abandoned_export_holds_nothing_and_oversized_images_fail_before_encoding() {
    // Cancelling is dropping the job: before its first step it has done nothing.
    let doc = Arc::new(drawing());
    let options = GifOptions {
        scale: 1,
        looping: true,
    };
    let job = GifJob::new(doc.clone(), options).unwrap();
    drop(job);
    assert_eq!(Arc::strong_count(&doc), 1);
    let doc = Document::new(1024, 1, Font::new(64, 1).unwrap()).unwrap();
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    assert!(
        GifJob::new(Arc::new(doc.clone()), options)
            .err()
            .is_some_and(|error| error.to_string().contains("large"))
    );
    assert!(
        export_gif(&doc, options)
            .unwrap_err()
            .to_string()
            .contains("large")
    );
}

#[test]
fn abandoning_an_export_once_encoding_has_started_neither_panics_nor_holds_the_drawing() {
    let doc = Arc::new(drawing());
    let options = GifOptions {
        scale: 1,
        looping: true,
    };
    let mut job = GifJob::new(doc.clone(), options).unwrap();
    // The scan of the two images, then the first encoding step: the encoder exists and has
    // written its header.
    while job.progress().done <= 2 {
        assert!(matches!(job.step().unwrap(), Step::Pending { .. }));
    }
    drop(job);
    assert_eq!(Arc::strong_count(&doc), 1);
    // Nothing of the abandoned work leaks into the next export of the same drawing.
    let mut again = GifJob::new(doc.clone(), options).unwrap();
    let bytes = loop {
        if let Step::Done { output, .. } = again.step().unwrap() {
            break output.bytes;
        }
    };
    assert_eq!(bytes, export_gif(&doc, options).unwrap().bytes);
}

#[test]
fn zero_duration_is_explicitly_adjusted_and_binary_saves_preserve_bytes() {
    let mut doc = Document::new(1, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.add_frame(0);
    doc.cel_mut(0, 1).unwrap().set(
        0,
        0,
        Cell {
            ink: None,
            bg: Some(ColorId(0)),
        },
    );
    let result = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: false,
        },
    )
    .unwrap();
    assert!(result.timing_adjusted);
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("animation.gif");
    asciitect_io::save_bytes_atomic(&path, &result.bytes).unwrap();
    assert_eq!(std::fs::read(&path).unwrap(), result.bytes);
    assert!(asciitect_io::save_bytes_atomic(dir.path(), &result.bytes).is_err());
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    assert!(playback.advance().unwrap());
    assert_eq!(playback.delay_ms(), 100);
    assert!(playback.advance().unwrap());
    assert_eq!(playback.delay_ms(), 20);
}

/// 256 colors, one per cell of a row of `cols`; the cells past them stay transparent.
fn two_hundred_and_fifty_six_colors(cols: u32) -> Document {
    let mut doc = Document::new(cols, 1, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors((0..256u16).map(|n| Rgb::new(n as u8, 0, 7)).collect());
    for x in 0..256 {
        let bg = Some(ColorId(x as u32));
        doc.cel_mut(0, 0).unwrap().set(x, 0, Cell { ink: None, bg });
    }
    doc
}

#[test]
fn a_full_global_table_that_also_needs_transparency_gives_way_to_one_table_per_image() {
    // The animation holds 256 colors, which fit one table but not with the entry
    // transparency reserves; the second image has a hole where the first color was.
    let mut doc = two_hundred_and_fifty_six_colors(256);
    doc.add_frame(100);
    for x in 1..256 {
        let bg = Some(ColorId(x as u32));
        doc.cel_mut(0, 1).unwrap().set(x, 0, Cell { ink: None, bg });
    }
    let options = GifOptions {
        scale: 1,
        looping: true,
    };
    let result = export_gif(&doc, options).unwrap();
    let mut playback = GifPlayback::new(Arc::from(result.bytes)).unwrap();
    for frame in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        assert_eq!(playback.image(), &render_frame(&doc, frame, 1).unwrap());
    }
}

#[test]
fn an_image_of_256_colors_and_a_transparent_pixel_is_refused_with_the_limit_explained() {
    let doc = two_hundred_and_fifty_six_colors(257);
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    assert_eq!(
        export_gif(&doc, options).unwrap_err(),
        GifError::TooManyColors { transparent: true }
    );
}

#[test]
fn the_dimensions_shown_before_an_export_are_its_pixels_or_the_error_it_would_give() {
    let doc = Document::new(4, 2, Font::new(3, 5).unwrap()).unwrap();
    assert_eq!(gif_dimensions(&doc, 1), Ok((12, 10)));
    assert_eq!(gif_dimensions(&doc, 2), Ok((24, 20)));
    let too_large = Document::new(1024, 1, Font::new(64, 1).unwrap()).unwrap();
    for (doc, scale) in [(&doc, 0), (&doc, 65), (&too_large, 1)] {
        let options = GifOptions {
            scale,
            looping: true,
        };
        let refused = GifJob::new(Arc::new(doc.clone()), options).err().unwrap();
        assert_eq!(gif_dimensions(doc, scale), Err(refused), "scale {scale}");
    }
}

/// The document with its cells made square.
fn squared(doc: Document) -> Document {
    let mut session = Session::new(doc);
    assert!(session.set_cell_shape(CellShape::Square));
    session.doc().clone()
}

#[test]
fn a_square_gif_has_square_cells() {
    // Cells of 2 x 4 pixels become 4 x 4: 3 x 1 cells make 12 x 4 pixels.
    let mut font = Font::new(2, 4).unwrap();
    let bits = vec![true, false, false, true, true, true, false, false];
    font.insert(GlyphId(35), Some('#'), bits).unwrap();
    let mut doc = Document::new(3, 1, font).unwrap();
    doc.add_frame(125);
    for (frame, x) in [(0, 0), (1, 2)] {
        let cell = Cell {
            ink: Some(Ink {
                glyph: GlyphId(35),
                fg: ColorId(1),
            }),
            bg: Some(ColorId(2)),
        };
        doc.cel_mut(0, frame).unwrap().set(x, 0, cell);
    }
    let doc = squared(doc);
    let scale = 2;

    let (width, height) = doc.geometry().image_size(doc.cols(), doc.rows());
    assert_eq!((width, height), (12, 4));
    let announced = (width as u32 * scale, height as u32 * scale);
    assert_eq!(gif_dimensions(&doc, scale), Ok(announced));
    let options = GifOptions {
        scale,
        looping: true,
    };
    let encoded = export_gif(&doc, options).unwrap();
    let mut playback = GifPlayback::new(Arc::from(encoded.bytes)).unwrap();
    for frame in [0, 1, 0] {
        assert!(playback.advance().unwrap());
        let image = playback.image();
        assert_eq!((image.width, image.height), announced);
        assert_eq!(image, &render_frame(&doc, frame, scale).unwrap());
    }
}

#[test]
fn square_cells_can_make_a_gif_too_wide() {
    // 1 024 cells of 32 x 64 pixels are 32 768 pixels wide; square, 65 536: more than a GIF holds.
    let native = Document::new(1024, 1, Font::new(32, 64).unwrap()).unwrap();
    assert_eq!(gif_dimensions(&native, 1), Ok((32_768, 64)));
    let square = squared(native);
    assert_eq!(gif_dimensions(&square, 1), Err(GifError::TooLarge));
    let options = GifOptions {
        scale: 1,
        looping: true,
    };
    assert_eq!(
        GifJob::new(Arc::new(square), options).err(),
        Some(GifError::TooLarge)
    );
}

#[test]
fn an_export_that_would_outgrow_the_bytes_it_may_hold_fails_with_a_message() {
    // Two equal images make one of their summed duration, written as blocks of at most
    // 65 535 ticks of 10 ms that each repeat the image: 6 554 copies of 32 768 pixels of
    // noise outgrow the 256 MiB an export may hold.
    let mut doc = Document::new(256, 128, Font::new(1, 1).unwrap()).unwrap();
    doc.palette = Palette::from_colors((0..256u16).map(|n| Rgb::new(n as u8, 0, 7)).collect());
    doc.add_frame(u32::MAX);
    let mut noise = 1u32;
    for y in 0..128 {
        for x in 0..256 {
            noise = noise.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let bg = Some(ColorId(noise >> 24));
            for frame in 0..2 {
                doc.cel_mut(0, frame)
                    .unwrap()
                    .set(x, y, Cell { ink: None, bg });
            }
        }
    }
    let options = GifOptions {
        scale: 1,
        looping: false,
    };
    assert_eq!(
        export_gif(&doc, options).unwrap_err(),
        GifError::FileTooLarge
    );
}

#[test]
fn a_playback_of_more_bytes_than_an_export_may_hold_is_refused_before_decoding() {
    let limit = asciitect_render::MAX_PIXELS as usize * 4;
    let error = GifPlayback::new(Arc::from(vec![0; limit + 1]))
        .err()
        .unwrap();
    assert_eq!(error, GifError::PlaybackTooLarge);
}

#[test]
fn each_gif_error_keeps_the_message_it_had_as_a_sentence() {
    for (error, message) in [
        (GifError::BadScale, "GIF: scale must be 1 to 64"),
        (
            GifError::TooLarge,
            "GIF: image too large; reduce the scale or canvas size",
        ),
        (
            GifError::TooManyColors { transparent: true },
            "GIF: too many colors for exact export: at most 255 opaque colors per image with \
             transparency",
        ),
        (
            GifError::TooManyColors { transparent: false },
            "GIF: too many colors for exact export: at most 256 colors per image",
        ),
        (
            GifError::FileTooLarge,
            "GIF: file too large; reduce the scale or animation length",
        ),
        (GifError::PlaybackTooLarge, "GIF: file too large"),
        (GifError::PlaybackSize, "GIF: image too large or empty"),
        (GifError::NoImages, "GIF: animation has no images"),
        (
            GifError::UnsupportedDisposal,
            "GIF: unsupported disposal in prepared animation",
        ),
        (GifError::OutsideCanvas, "GIF: frame outside canvas"),
        (GifError::Finished, "GIF: export already finished"),
        (
            GifError::Codec("format error".to_owned()),
            "GIF: format error",
        ),
        (
            GifError::Internal(GifDefect::MissingFrame),
            "GIF: missing frame",
        ),
        (
            GifError::OutOfMemory,
            "GIF: not enough memory; reduce the scale or canvas size",
        ),
    ] {
        assert_eq!(error.to_string(), message);
    }
}

#[test]
fn a_faded_layer_over_paper_exports_its_blended_colors_exactly() {
    let mut doc = drawing();
    for x in 0..3 {
        let paper = Cell {
            ink: None,
            bg: Some(ColorId(0)),
        };
        doc.cel_mut(0, 0).unwrap().set(x, 0, paper);
        doc.cel_mut(0, 1).unwrap().set(x, 0, paper);
    }
    let top = doc.add_layer("Veil");
    let veil = Cell {
        ink: None,
        bg: Some(ColorId(1)),
    };
    doc.cel_mut(top, 0).unwrap().set(1, 0, veil);
    doc.cel_mut(top, 1).unwrap().set(1, 0, veil);
    let opacity = &mut doc.layer_mut(top).unwrap().motion;
    opacity.set(
        asciitect_core::Property::Opacity,
        Some(0),
        asciitect_core::Value::Number(30),
    );
    opacity.set(
        asciitect_core::Property::Opacity,
        Some(1),
        asciitect_core::Value::Number(70),
    );
    let encoded = export_gif(
        &doc,
        GifOptions {
            scale: 1,
            looping: true,
        },
    )
    .unwrap();
    let mut playback = GifPlayback::new(Arc::from(encoded.bytes)).unwrap();
    for frame in 0..2 {
        assert!(playback.advance().unwrap());
        let image = render_frame(&doc, frame, 1).unwrap();
        assert_eq!(playback.image(), &image, "frame {frame}");
        assert_ne!(image.rgba[4..8], [0, 0, 255, 255], "the veil is blended");
    }
}
