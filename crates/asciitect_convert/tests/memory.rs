//! ROLE: The memory the engine holds at its peak, as an allocator that counts every byte sees
//! it: what the other tests of the engine cannot see from outside.
//! INVARIANTS: One test in this program, so that no other test allocates while it counts. The
//! allocator only counts; it hands every request to the system's.

use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicUsize, Ordering};

use asciitect_convert::{
    Area, ColourSource, Effort, Engine, Frames, GlyphChoices, Input, Method, Plan, Settings, Source,
};
use asciitect_core::{CellShape, Rgb};

/// The bytes allocated and not yet freed, and the most of them since the peak was last reset.
static HELD: AtomicUsize = AtomicUsize::new(0);
static PEAK: AtomicUsize = AtomicUsize::new(0);

/// The system's allocator, counting.
struct Counting;

// SAFETY: every call goes to the system's allocator with the very arguments it was given; the
// counters are atomics and never touch the memory handed out.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: the caller upholds `alloc`'s contract, passed on as it is.
        let pointer = unsafe { System.alloc(layout) };
        if !pointer.is_null() {
            let held = HELD.fetch_add(layout.size(), Ordering::SeqCst) + layout.size();
            PEAK.fetch_max(held, Ordering::SeqCst);
        }
        pointer
    }

    unsafe fn dealloc(&self, pointer: *mut u8, layout: Layout) {
        // SAFETY: `pointer` came from `alloc` above with this `layout`, as the caller promises.
        unsafe { System.dealloc(pointer, layout) };
        HELD.fetch_sub(layout.size(), Ordering::SeqCst);
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

#[test]
fn a_picture_adjusted_anew_lets_the_former_go_first() {
    let font = asciitect_io::builtin_fonts()
        .iter()
        .find(|entry| entry.name == "VGA 8×16")
        .expect("the library has VGA 8×16")
        .font
        .clone();
    // 60 by 20 cells of 8 by 16 pixels: 153 600 drawing pixels, 2.4 MB of adjusted picture.
    let (cols, rows) = (60, 20);
    let (width, height) = (cols * 8, rows * 16);
    let rgba: Vec<u8> = (0..width * height)
        .flat_map(|i| [(i % 251) as u8, (i % 241) as u8, (i % 239) as u8, 255])
        .collect();
    let input = Input {
        frames: vec![Source {
            width,
            height,
            rgba: rgba.into(),
        }],
        area: Area {
            x: 0,
            y: 0,
            width,
            height,
        },
        cols,
        rows,
        font,
        shape: CellShape::Native,
        palette: vec![Rgb::new(0, 0, 0), Rgb::new(255, 255, 255)],
    };
    let mut engine = Engine::new(input).unwrap();
    let plan = |brightness: i8| Plan {
        settings: Settings {
            method: Method::Density,
            colours: ColourSource::Drawing,
            brightness,
            ..Settings::default()
        },
        glyphs: GlyphChoices::default(),
        effort: Effort::Preview,
        frames: Frames::All,
        ramp: None,
    };
    engine.set(&plan(0));
    while !engine.step().done {}

    // Another brightness makes the picture anew. A step of one unit starts the new
    // adjustment, which allocates its planes, and adjusts no pixel.
    engine.set(&plan(30));
    let before = HELD.load(Ordering::SeqCst);
    PEAK.store(before, Ordering::SeqCst);
    assert!(!engine.step_within(1).done);
    assert_eq!(engine.starts().images, 2, "the new adjustment started");
    let over = PEAK.load(Ordering::SeqCst).saturating_sub(before);
    let planes = (width * height) as usize * 16;
    assert!(
        over < planes / 2,
        "{over} bytes held over the {before} before: the new planes ({planes} bytes) were \
         allocated while the former were still held"
    );
}
