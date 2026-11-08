//! Random sessions on small drawings, from a fixed seed: after every action the document is
//! valid and what changed on screen was reported; undoing everything gives the drawing back,
//! and redoing everything gives the last state back.

use std::sync::Arc;

use asciitect_core::{
    Align, Anchor, Cell, ColorId, Dirty, Document, FillMode, Font, GlyphId, Grid, Ink, Layer,
    MAX_CANVAS, Mirror, NewLayer, Palette, Picture, Placement, Reflection, Rgb, Session, Tag, Tool,
    Well, line_cells, turned_char,
};

/// Xorshift: the same seed gives the same session everywhere.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n.max(1)
    }

    fn range(&mut self, low: i64, high: i64) -> i64 {
        low + self.below((high - low + 1) as u64) as i64
    }

    /// True `percent` times in a hundred.
    fn chance(&mut self, percent: u64) -> bool {
        self.below(100) < percent
    }

    fn pick<T: Copy>(&mut self, items: &[T]) -> T {
        items[self.below(items.len() as u64) as usize]
    }
}

/// Four glyphs of random pixels, three with a character, in cells of 1 to 3 pixels a side.
fn font(rng: &mut Rng) -> Font {
    let (w, h) = (rng.range(1, 3) as u32, rng.range(1, 3) as u32);
    let mut font = Font::new(w, h).unwrap();
    for (id, ch) in [(35, Some('#')), (65, Some('A')), (7, None), (98, Some('b'))] {
        let bits = (0..w * h).map(|_| rng.chance(50)).collect();
        font.insert(GlyphId(id), ch, bits).unwrap();
    }
    font
}

/// Up to 6 × 6 cells, 3 layers and 3 frames, some cells drawn, some tags.
fn drawing(rng: &mut Rng) -> Document {
    let (cols, rows) = (rng.range(1, 6) as u32, rng.range(1, 6) as u32);
    let mut doc = Document::new(cols, rows, font(rng)).unwrap();
    for index in 0..rng.below(3) {
        doc.add_layer(&format!("L{index}"));
    }
    for _ in 0..rng.below(3) {
        doc.add_frame(rng.range(1, 300) as u32);
    }
    let glyphs: Vec<GlyphId> = doc.font.glyphs().iter().map(|glyph| glyph.id()).collect();
    for layer in 0..doc.layers().len() {
        for frame in 0..doc.frames().len() {
            for y in 0..rows as i32 {
                for x in 0..cols as i32 {
                    if rng.chance(30) {
                        let ink = rng.chance(70).then(|| Ink {
                            glyph: rng.pick(&glyphs),
                            fg: ColorId(rng.below(6) as u32),
                        });
                        let bg = rng.chance(30).then(|| ColorId(rng.below(6) as u32));
                        doc.cel_mut(layer, frame)
                            .unwrap()
                            .set(x, y, Cell { ink, bg });
                    }
                }
            }
        }
    }
    doc.layer_mut(0).unwrap().visible = rng.chance(70);
    let frames = doc.frames().len() as u64;
    for index in 0..rng.below(3) {
        let (a, b) = (rng.below(frames) as usize, rng.below(frames) as usize);
        doc.tags.push(Tag {
            name: format!("t{index}"),
            from: a.min(b),
            to: a.max(b),
        });
    }
    doc.validate().unwrap();
    doc
}

/// A coordinate, now and then far off the canvas.
fn coordinate(rng: &mut Rng, size: u32) -> i32 {
    if rng.chance(3) {
        rng.pick(&[i32::MIN, i32::MAX, -5000, 5000])
    } else {
        rng.range(-2, i64::from(size) + 1) as i32
    }
}

/// A picture of 1 to 8 pixels a side, random pixels and a stand-in for its PNG.
fn small_picture(rng: &mut Rng) -> Picture {
    let (width, height) = (rng.range(1, 8) as u32, rng.range(1, 8) as u32);
    let rgba: Arc<[u8]> = (0..width * height * 4)
        .map(|_| rng.below(256) as u8)
        .collect();
    Picture::new(width, height, rgba, vec![0x89, b'P', b'N', b'G'].into()).unwrap()
}

/// A placement over and around a small drawing, now and then one outside the limits, which the
/// session must refuse.
fn placement(rng: &mut Rng) -> Placement {
    if rng.chance(5) {
        return Placement {
            x: i32::MAX,
            y: i32::MIN,
            width: 0,
            opacity: 255,
            visible: true,
        };
    }
    Placement {
        x: rng.range(-300, 300) as i32,
        y: rng.range(-300, 300) as i32,
        width: rng.range(1, 400) as u32,
        opacity: rng.below(101) as u8,
        visible: rng.chance(70),
    }
}

/// A converted layer for `doc`: up to 3 colors to add, up to 2 frames to add, cells of every
/// color it will have, the new ones most often. Now and then one computed for another state of
/// the drawing, which the session must refuse.
fn converted(rng: &mut Rng, doc: &Document) -> NewLayer {
    let colors: Vec<Rgb> = (0..rng.below(4))
        .map(|_| Rgb::new(rng.below(256) as u8, 40, 50))
        .collect();
    let new_frames: Vec<u32> = (0..rng.below(3))
        .map(|_| rng.range(1, 300) as u32)
        .collect();
    let mut palette_len = doc.palette.len();
    let (mut cols, mut frames) = (doc.cols(), doc.frames().len() + new_frames.len());
    match rng.below(20) {
        0 => palette_len += 1,
        1 => cols += 1,
        2 => frames += 1,
        _ => {}
    }
    let total = (palette_len + colors.len()) as u64;
    let color = |rng: &mut Rng| {
        let low = if rng.chance(70) && !colors.is_empty() {
            palette_len as u64
        } else {
            0
        };
        ColorId((low + rng.below(total - low)) as u32)
    };
    let glyphs: Vec<GlyphId> = doc.font.glyphs().iter().map(|glyph| glyph.id()).collect();
    let cels = (0..frames)
        .map(|_| {
            let mut grid = Grid::new(cols, doc.rows());
            for y in 0..doc.rows() as i32 {
                for x in 0..cols as i32 {
                    if rng.chance(50) {
                        let ink = (rng.chance(70) && !glyphs.is_empty()).then(|| Ink {
                            glyph: rng.pick(&glyphs),
                            fg: color(rng),
                        });
                        let bg = rng.chance(40).then(|| color(rng));
                        grid.set(x, y, Cell { ink, bg });
                    }
                }
            }
            grid
        })
        .collect();
    NewLayer {
        name: format!("c{}", rng.below(3)),
        colors,
        cels,
        new_frames,
        palette_len,
    }
}

/// One public action of the session, chosen at random; returns its name.
fn act(rng: &mut Rng, s: &mut Session) -> &'static str {
    let (cols, rows) = (s.doc().cols(), s.doc().rows());
    let glyphs: Vec<GlyphId> = s
        .doc()
        .font
        .glyphs()
        .iter()
        .map(|glyph| glyph.id())
        .collect();
    match rng.below(50) {
        0..=2 => {
            s.set_tool(rng.pick(&[
                Tool::Pencil,
                Tool::Eraser,
                Tool::Rect,
                Tool::Ellipse,
                Tool::Fill,
                Tool::Picker,
                Tool::Select,
                Tool::Text,
                Tool::Reference,
            ]));
            s.filled = rng.chance(30);
            s.set_square_shapes(rng.chance(30));
            "set_tool"
        }
        3..=5 => {
            s.pointer_down(coordinate(rng, cols), coordinate(rng, rows));
            "pointer_down"
        }
        6..=7 => {
            s.pointer_drag(coordinate(rng, cols), coordinate(rng, rows));
            "pointer_drag"
        }
        8..=9 => {
            s.pointer_up(coordinate(rng, cols), coordinate(rng, rows));
            "pointer_up"
        }
        10 => {
            s.cancel_pointer_gesture();
            "cancel_pointer_gesture"
        }
        11..=12 => {
            s.undo();
            "undo"
        }
        13 => {
            s.redo();
            "redo"
        }
        14 => {
            s.brush.glyph = (!glyphs.is_empty() && rng.chance(80)).then(|| rng.pick(&glyphs));
            "brush glyph"
        }
        15 => {
            let well = rng.pick(&[Well::Glyph, Well::Background]);
            if rng.chance(50) {
                s.set_brush_color(well, ColorId(rng.below(70) as u32));
            } else {
                s.set_free_color(well, Rgb::new(rng.below(3) as u8, 7, 9));
            }
            "brush color"
        }
        16 => {
            if rng.chance(50) {
                s.swap_brush_colors();
            } else {
                s.clear_background();
            }
            "swap or clear"
        }
        17 => {
            let id = ColorId(rng.pick(&[0, 1, 64, 65]));
            s.set_palette_color(id, Rgb::new(rng.below(4) as u8, 1, 2));
            "set_palette_color"
        }
        18 => {
            s.begin_palette_edit(ColorId(rng.pick(&[0, 1, 64, 65])));
            "begin_palette_edit"
        }
        19 => {
            s.preview_palette_edit(Rgb::new(rng.below(4) as u8, 3, 3));
            "preview_palette_edit"
        }
        20 => {
            if rng.chance(50) {
                s.finish_palette_edit();
            } else {
                s.cancel_palette_edit();
            }
            "end palette edit"
        }
        21 => {
            if rng.chance(50) {
                s.select_all();
            } else {
                s.clear_selection();
            }
            "select"
        }
        22 => {
            match rng.below(3) {
                0 => s.copy(),
                1 => s.cut(),
                _ => s.delete_selection(),
            }
            "copy, cut or delete"
        }
        23 => {
            s.paste(coordinate(rng, cols), coordinate(rng, rows));
            "paste"
        }
        24 => {
            s.move_selection(rng.range(-3, 3) as i32, rng.range(-3, 3) as i32);
            "move_selection"
        }
        25 => {
            s.commit_floating();
            "commit_floating"
        }
        26 => {
            match rng.below(4) {
                0 => s.type_char(rng.pick(&['#', 'A', 'b', 'q', ' '])),
                1 => s.text_newline(),
                2 => s.text_backspace(),
                _ => s.paste_text("A#\r\nbA\nq#"),
            }
            "text"
        }
        27 => {
            s.move_text_cursor(rng.range(-2, 2) as i32, rng.range(-2, 2) as i32);
            "move_text_cursor"
        }
        28 => {
            let cols = if rng.chance(5) {
                rng.pick(&[0, MAX_CANVAS + 1])
            } else {
                rng.range(1, 7) as u32
            };
            let align = [Align::Start, Align::Center, Align::End];
            let anchor = Anchor {
                h: rng.pick(&align),
                v: rng.pick(&align),
            };
            let _ = s.resize_canvas(cols, rng.range(1, 7) as u32, anchor);
            "resize_canvas"
        }
        29 => {
            match rng.below(3) {
                0 => {
                    let _ = s.insert_frame(rng.chance(50));
                }
                1 => s.delete_frame(),
                _ => s.move_frame(rng.below(4) as usize),
            }
            "frame"
        }
        30 => {
            match rng.below(3) {
                0 => s.begin_duration_edit(),
                1 => s.set_frame_duration(rng.range(0, 300) as u32),
                _ => s.finish_duration_edit(),
            }
            "duration"
        }
        31 => {
            match rng.below(3) {
                0 => {
                    let _ = s.insert_layer();
                }
                1 => {
                    s.delete_layer();
                }
                _ => s.move_layer(rng.below(4) as usize),
            }
            "layer"
        }
        32 => {
            s.update_layer(Layer {
                name: format!("n{}", rng.below(3)),
                visible: rng.chance(70),
                locked: rng.chance(25),
                group: None,
                depth: 0,
                motion: Box::default(),
            });
            "update_layer"
        }
        33 => {
            if rng.chance(50) {
                s.set_frame(rng.below(4) as usize);
            } else {
                s.set_layer(rng.below(4) as usize);
            }
            "set_frame or set_layer"
        }
        34..=35 => {
            let (x, y) = (rng.range(-1, 3) as i32, rng.range(-1, 3) as i32);
            match rng.below(3) {
                0 => {
                    s.begin_glyph_stroke(rng.pick(&glyphs), x, y, rng.chance(50));
                }
                1 => s.drag_glyph_stroke(x, y),
                _ => s.finish_glyph_stroke(),
            }
            "glyph stroke"
        }
        36 => {
            if rng.chance(50) {
                let _ = s.duplicate_glyph(rng.pick(&glyphs));
            } else {
                let _ = s.add_glyph(Some('n'));
            }
            "add glyph"
        }
        37..=38 => {
            s.set_reference(small_picture(rng));
            "set_reference"
        }
        39..=41 => {
            // Now and then the very placement it already has: that one records nothing.
            let current = s.reference().map(|reference| reference.placement);
            let next = match current {
                Some(current) if rng.chance(20) => current,
                _ => placement(rng),
            };
            s.place_reference(next);
            "place_reference"
        }
        42 => {
            if rng.chance(50) {
                s.begin_reference_gesture();
            } else {
                s.end_reference_gesture();
            }
            "reference gesture"
        }
        43 => {
            s.toggle_reference();
            "toggle_reference"
        }
        44 => {
            s.remove_reference();
            "remove_reference"
        }
        45..=46 => {
            let _ = s.apply_conversion(converted(rng, s.doc()));
            "apply_conversion"
        }
        _ => {
            let _ = s.use_font(font(rng));
            "use_font"
        }
    }
}

/// What the frame shows, cell by cell: glyph pixels and color, and background color.
type Look = Vec<(Option<(Vec<bool>, Rgb)>, Option<Rgb>)>;

fn look(doc: &Document, frame: usize) -> Option<Look> {
    let flat = doc.flatten(frame)?;
    let rgb = |id| doc.palette.get(id).unwrap();
    let glyph = |id| {
        doc.font
            .get(id)
            .map(|g| g.bits().to_vec())
            .unwrap_or_default()
    };
    Some(
        flat.cells()
            .iter()
            .map(|cell| {
                (
                    cell.ink.map(|ink| (glyph(ink.glyph), rgb(ink.fg))),
                    cell.bg.map(rgb),
                )
            })
            .collect(),
    )
}

/// The document with only its first `len` palette entries: colors can join the palette
/// without an undo step, so undo never takes them away.
fn first_colors(doc: &Document, len: usize) -> Document {
    let mut doc = doc.clone();
    doc.palette = Palette::from_colors(doc.palette.colors()[..len.min(doc.palette.len())].to_vec());
    doc
}

/// Undoes or redoes while there is something to; an endless history is a failure.
fn to_the_end(
    s: &mut Session,
    can: fn(&Session) -> bool,
    step: fn(&mut Session),
) -> Result<(), String> {
    for _ in 0..10_000 {
        if !can(s) {
            return Ok(());
        }
        step(s);
    }
    Err("the history never ends".to_owned())
}

/// The generator and the session of `seed`, before any action.
fn begin(seed: u64) -> (Rng, Session) {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let start = drawing(&mut rng);
    let mut s = Session::new(start);
    s.take_dirty();
    (rng, s)
}

fn run(seed: u64, steps: usize) -> Result<(), String> {
    let (mut rng, mut s) = begin(seed);
    let start = s.doc().clone();
    let start_state = s.state_id();
    let mut done = Vec::new();
    let mut seen = vec![first_colors(&start, 0)];
    // The window calls a drawing saved by its state id: one id is always one document.
    let mut states = vec![(start_state, s.committed_snapshot())];
    // Whether a color joined the palette outside the history: undo cannot give its state back.
    let mut added_outside = false;
    for _ in 0..steps {
        let (before, frame) = (s.doc().clone(), s.frame());
        let action = act(&mut rng, &mut s);
        done.push(action);
        added_outside |= s.doc().palette.len() > before.palette.len()
            && !matches!(action, "apply_conversion" | "redo");
        let (state, committed) = (s.state_id(), s.committed_snapshot());
        match states.iter().find(|(id, _)| *id == state) {
            Some((_, known)) if *known != committed => {
                return Err(format!("one state id names two documents, after {done:?}"));
            }
            Some(_) => {}
            None => states.push((state, committed)),
        }
        let doc = s.doc();
        doc.validate()
            .map_err(|e| format!("invalid document ({e:?}) after {done:?}"))?;
        if s.layer() >= doc.layers().len() || s.frame() >= doc.frames().len() {
            return Err(format!("active cel out of range after {done:?}"));
        }
        // Nothing of the session names a color the palette does not have: neither the brush
        // nor the cells a paste shows.
        let known = |id: ColorId| doc.palette.contains(id);
        let mut shown = (0..doc.rows() as i32)
            .flat_map(|y| (0..doc.cols() as i32).map(move |x| (x, y)))
            .filter_map(|(x, y)| s.selection_preview_at(x, y));
        if !known(s.brush.fg)
            || s.brush.bg.is_some_and(|bg| !known(bg))
            || shown.any(|cell| {
                cell.ink.is_some_and(|ink| !known(ink.fg)) || cell.bg.is_some_and(|bg| !known(bg))
            })
        {
            return Err(format!("a color past the palette's end after {done:?}"));
        }
        let state = first_colors(doc, 0);
        if matches!(action, "undo" | "redo") && !seen.contains(&state) {
            return Err(format!(
                "{action} reached a state never seen, after {done:?}"
            ));
        }
        seen.push(state);
        let dirty = s.take_dirty();
        let same_place =
            (before.cols(), before.rows(), frame) == (s.doc().cols(), s.doc().rows(), s.frame());
        // The onion skin shows the frames on either side: their changes must be reported too.
        let shown = [
            frame.checked_sub(1).map(|f| (f, f)),
            Some((frame, s.frame())),
            Some((frame + 1, frame + 1)),
        ];
        for (shown, now) in shown.into_iter().flatten() {
            let (old, new) = (look(&before, shown), look(s.doc(), now));
            match (old, new) {
                (Some(old), Some(new)) if same_place => {
                    let cols = s.doc().cols();
                    for (index, _) in old
                        .iter()
                        .zip(&new)
                        .enumerate()
                        .filter(|(_, (a, b))| a != b)
                    {
                        let (x, y) = (index as u32 % cols, index as u32 / cols);
                        let covered = dirty.regions(cols, s.doc().rows()).any(|r| {
                            (r.x..r.x + r.w).contains(&x) && (r.y..r.y + r.h).contains(&y)
                        });
                        if !covered {
                            return Err(format!(
                                "cell {x},{y} of frame {shown} changed unreported after {done:?}"
                            ));
                        }
                    }
                }
                (old, new) if old != new && dirty != Dirty::All => {
                    return Err(format!(
                        "frame {shown} changed without Dirty::All after {done:?}"
                    ));
                }
                _ => {}
            }
        }
    }
    s.finish_palette_edit();
    s.finish_glyph_stroke();
    s.finish_duration_edit();
    s.cancel_pointer_gesture();
    s.cancel_selection_gesture();
    to_the_end(&mut s, Session::can_redo, Session::redo)?;
    let (end, end_state) = (s.doc().clone(), s.state_id());
    to_the_end(&mut s, Session::can_undo, Session::undo)?;
    let colors = start.palette.len();
    if first_colors(s.doc(), colors) != start {
        return Err(format!(
            "undoing everything did not give the drawing back, after {done:?}"
        ));
    }
    if !added_outside && s.state_id() != start_state {
        return Err(format!(
            "undoing everything did not give the first state back, after {done:?}"
        ));
    }
    to_the_end(&mut s, Session::can_redo, Session::redo)?;
    if *s.doc() != end || s.state_id() != end_state {
        return Err(format!(
            "redoing everything did not give the last state back, after {done:?}"
        ));
    }
    Ok(())
}

/// Actions that make one undo step of their own, whatever gesture is open.
const ONE_STEP: &[&str] = &[
    "set_palette_color",
    "resize_canvas",
    "frame",
    "layer",
    "update_layer",
    "add glyph",
    "use_font",
    "set_reference",
    "toggle_reference",
    "remove_reference",
    "apply_conversion",
];

/// Replays `seed` action by action; whenever a one-step action changed the drawing, a single
/// undo must give back the drawing as it was just before that action.
fn one_step_actions_undo_alone(seed: u64, steps: usize) -> Result<(), String> {
    for prefix in 0..steps {
        let (mut rng, mut s) = begin(seed);
        let mut done = Vec::new();
        for _ in 0..prefix {
            done.push(act(&mut rng, &mut s));
        }
        // A floating paste is dropped by the undo itself, and a color being adjusted is kept
        // as its own step first: neither is the action's own step.
        if s.has_floating_selection() || s.palette_edit().is_some() {
            continue;
        }
        let (before, state) = (s.committed_snapshot(), s.state_id());
        let action = act(&mut rng, &mut s);
        if !ONE_STEP.contains(&action) || s.state_id() == state {
            continue;
        }
        // Undo during a selection drag only drops the drag, by design: drop it first.
        s.cancel_selection_gesture();
        s.undo();
        if first_colors(&s.committed_snapshot(), before.palette.len()) != before {
            return Err(format!(
                "one undo did not take back {action:?} alone, after {done:?}"
            ));
        }
    }
    Ok(())
}

#[test]
fn a_one_step_action_is_undone_alone_whatever_gesture_is_open() {
    for seed in 1..=400 {
        if let Err(problem) = one_step_actions_undo_alone(seed, 60) {
            panic!("seed {seed}: {problem}");
        }
    }
}

#[test]
fn random_sessions_keep_the_document_valid_and_undo_everything_exactly() {
    for seed in 1..=2000 {
        if let Err(problem) = run(seed, 100) {
            panic!("seed {seed}: {problem}");
        }
    }
}

/// Brush glyphs for the mirror model: pairs that turn, and one that does not.
const TURNING: [char; 11] = ['/', '\\', '(', ')', '[', ']', '<', '>', '{', '}', '#'];

/// The character a reflection turns `ch` into.
fn turned(ch: char, reflection: Reflection) -> char {
    reflection
        .turns()
        .iter()
        .fold(ch, |ch, &turn| turned_char(ch, turn))
}

/// Whether column (or row) `place` lies on `axis`.
fn on_axis(axis: Option<u32>, place: i32) -> bool {
    axis.is_some_and(|axis| i64::from(2 * place + 1) == i64::from(axis))
}

/// Draws with random tools and random axes on an empty layer; after every gesture, each cell that
/// is on no axis and whose reflection lies on the canvas holds its reflection's glyph, turned.
fn mirrored_run(seed: u64, gestures: usize) -> Result<(), String> {
    let mut rng = Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    let mut font = Font::new(1, 1).unwrap();
    for ch in TURNING {
        font.insert(GlyphId(ch as u32), Some(ch), vec![true])
            .unwrap();
    }
    let (cols, rows) = (rng.range(1, 7) as u32, rng.range(1, 7) as u32);
    let mut s = Session::new(Document::new(cols, rows, font).unwrap());
    let axis = |rng: &mut Rng, side: u32| {
        rng.chance(75)
            .then(|| rng.range(1, 2 * i64::from(side) - 1) as u32)
    };
    let mirror = Mirror {
        vertical: axis(&mut rng, cols),
        horizontal: axis(&mut rng, rows),
    };
    if mirror.is_on() {
        assert!(s.set_mirror(mirror));
    }
    let mut done = Vec::new();
    for _ in 0..gestures {
        // A straight pencil stroke goes on from the end of the last stroke, mirrored as well.
        let (tool, straight) = rng.pick(&[
            (Tool::Pencil, false),
            (Tool::Eraser, false),
            (Tool::Pencil, true),
            (Tool::Rect, false),
            (Tool::Ellipse, false),
            (Tool::Fill, false),
        ]);
        s.set_tool(tool);
        s.set_straight_strokes(straight);
        s.brush.glyph = Some(GlyphId(rng.pick(&TURNING) as u32));
        s.filled = rng.chance(50);
        s.set_square_shapes(rng.chance(30));
        s.fill = FillMode {
            everywhere: rng.chance(50),
            all_frames: false,
        };
        let mut point = || {
            (
                rng.range(-2, i64::from(cols) + 1) as i32,
                rng.range(-2, i64::from(rows) + 1) as i32,
            )
        };
        let press = point();
        let mut drags: Vec<_> = (0..3).map(|_| point()).collect();
        if tool == Tool::Fill {
            // A fill copy whose cell is off the canvas does nothing, and a flood stops at the
            // edges: off-centre axes keep the drawing symmetric only for a fill everywhere whose
            // every copy lands on the canvas. A press on an axis gives its reflection the same
            // cell, whose glyph need not be symmetric: its copies fill the same cells.
            let on_canvas =
                |(x, y): (i32, i32)| (0..cols as i32).contains(&x) && (0..rows as i32).contains(&y);
            let symmetric = |cell: (i32, i32)| {
                mirror
                    .reflections()
                    .into_iter()
                    .all(|reflection| on_canvas(mirror.reflect(reflection, cell)))
                    && !on_axis(mirror.vertical, cell.0)
                    && !on_axis(mirror.horizontal, cell.1)
            };
            if !symmetric(press) {
                continue;
            }
            // A drag fills every canvas cell it crosses as a press would: one that breaks the
            // rule above turns the gesture into a click.
            let mut last = press;
            let crossed = drags.iter().all(|&to| {
                let cells = line_cells(last, to);
                last = to;
                cells
                    .into_iter()
                    .filter(|&cell| on_canvas(cell))
                    .all(symmetric)
            });
            if !crossed {
                drags = vec![press; 3];
            }
            s.fill.everywhere |= mirror != mirror.centered(cols, rows);
        }
        s.pointer_down(press.0, press.1);
        for &(x, y) in &drags {
            s.pointer_drag(x, y);
        }
        let end = drags[2];
        s.pointer_up(end.0, end.1);
        done.push((tool, straight, press, drags));
        let grid = s.doc().cel(0, 0).unwrap();
        let ch = |x: i32, y: i32| {
            grid.get(x, y)
                .unwrap()
                .ink
                .map(|ink| char::from_u32(ink.glyph.0).unwrap())
        };
        for y in 0..rows as i32 {
            for x in 0..cols as i32 {
                if on_axis(mirror.vertical, x) || on_axis(mirror.horizontal, y) {
                    continue;
                }
                for reflection in mirror.reflections() {
                    let (rx, ry) = mirror.reflect(reflection, (x, y));
                    if !grid.in_bounds(rx, ry) {
                        continue;
                    }
                    let expected = ch(rx, ry).map(|c| turned(c, reflection));
                    if ch(x, y) != expected {
                        return Err(format!(
                            "{mirror:?} on {cols}x{rows}: cell {x},{y} is {:?}, its {reflection:?} \
                             {rx},{ry} turned is {expected:?}, after {done:?}",
                            ch(x, y)
                        ));
                    }
                }
            }
        }
    }
    Ok(())
}

#[test]
fn mirrored_drawing_stays_symmetric() {
    for seed in 1..=1500 {
        if let Err(problem) = mirrored_run(seed, 25) {
            panic!("seed {seed}: {problem}");
        }
    }
}
