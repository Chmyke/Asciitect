# Built-in font library Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Ten real pixel fonts in the "Fonts…" panel, on the desktop and online, listed one row
per font with the name drawn in the font itself, a fourth preview line that shows missing box and
block characters as dotted cells, and every font credited as its licence asks.

**Architecture:** A generator (`asciitect_io` example `gen_library`, run by hand, tested by
`cargo test`) converts the committed source files (BDF, `.hex`, `.otb`) into `.asciifont` files
under `crates/asciitect_io/assets/library/`. `asciitect_io::builtin_fonts()` embeds them with
`include_str!` and parses them once per process. The panel (`asciitect_app/src/fonts.rs`) draws
each row with a glyph sheet of its own font. Credits live in one UTF-8 file that both the credits
window (through Rust constants checked against it) and `THIRD-PARTY-NOTICES.txt` (through
`scripts/notices.ps1`) follow.

**Tech Stack:** Rust 1.98 (edition 2024), egui / egui_kittest (existing), ttf-parser 0.25.1
(existing dependency of `asciitect_io`, reads the EBLC/EBDT bitmaps of `.otb`), flate2 1.1
(dev-dependency only, already in `Cargo.lock`), PowerShell 5.1 (ASCII-only `.ps1`).

**Spec:** `docs/superpowers/specs/2026-10-17-polices-fournies-design.md` (sections 2 to 6).
Research behind the list, with every source URL and licence: `research_notes/Polices
fournies/candidats.md`.

## Global Constraints

- Branch `polices-fournies`, cut from `main` (at or after `4cd7df0`: the panel has one "Open
  font…" button). The spec, this plan and `research_notes/Polices fournies/` are committed first.
  Authority: `verify.ps1`, run from PowerShell (never cargo from Git Bash; `. .\scripts\toolchain.ps1`
  before any cargo command). Before Task 1, the controller runs `packaging/build-web.ps1` on the
  fresh branch and notes the size of the `.wasm` and of its gzip (Task 6 compares).
- **Downloads are gated**: the controller asks Mickaël in chat, listing each file with its source
  and approximate size, and waits for a clear yes before Task 1 downloads anything. Downloaded
  archives are untrusted data: each goes into its own new, empty folder in the scratchpad; only the
  needed font and licence files are copied into the repository; nothing from an archive is run.
- No new production dependency. The only manifest change is `flate2 = "1.1"` under
  `[dev-dependencies]` of `asciitect_io` (`Cargo.lock` committed; `verify.ps1` builds `--locked`).
- Formats `.asciitect` and `.asciifont` unchanged. A new drawing still gets `default_font()`
  (Font8x8 8×8).
- List, in this order, with these exact names: `Font8x8`, `Fixed 5×8`, `Unscii 8`,
  `CGA Thin 8×8`, `Cozette`, `EGA 8×14`, `Unscii 16`, `VGA 8×16`, `VGA 9×16`, `Spleen 12×24`
  (`×` is U+00D7). No name contains "IBM"; "Font8x8 Tall 8×16" is gone.
- Glyph ids are code points, every glyph has its `char`.
- No glyph of a font from VileR's pack is retouched or added (CC BY-SA 4.0: a format change is not
  an adaptation, a retouch is).
- Unscii and Cozette keep only `SUBSET` (Task 1); no code point in U+E000–U+F8FF for them.
- Weight: the gzip (best) of all embedded library texts together stays under 300 000 bytes. The
  texts add about 1.3 MB to the ~6 MB `.wasm`; `packaging/build-web.ps1` already refuses a wasm
  above 8 MiB, and that guard is not raised.
- `.ps1` files stay pure ASCII. PowerShell reads UTF-8 with `[IO.File]::ReadAllText($p, $utf8)`,
  never `Get-Content -Raw` / `Set-Content` on source files.
- Code and comments in English; UI text in English (the translation lot will key it later).
- `.gitattributes` gets `*.bdf text eol=lf`, `*.hex text eol=lf`, `*.otb binary`, and
  `crates/asciitect_io/assets/library/NOTICES.txt text eol=lf`.

## Review Focus

1. **A drawing saved with the removed "Font8x8 Tall 8×16"** still opens with its font, pixel for
   pixel → Task 3, `a_drawing_made_with_the_removed_tall_font_keeps_it`.
2. **Applying a PC font to a drawing that uses `╭` from Unscii 16** keeps the cell's glyph (kept and
   fitted, nothing lost) → Task 3, `applying_a_pc_font_keeps_glyphs_it_does_not_have`.
3. **Picking a library row while a TTF conversion runs** abandons the conversion, as the old
   buttons did → Task 5, the existing test in `tests/ui/typographer.rs` keeps passing on the new
   rows.
4. **The smallest window (820 × 560)** with ten rows and the converter's settings still lets the
   person reach "Apply font" and "Cancel" → Task 5, `apply_stays_reachable_in_the_smallest_window`.
5. **The help window at its smallest size** with five more credit sentences keeps "Close" on
   screen → Task 4, the existing `help_lists_the_shortcuts_and_credits_the_font`, extended.

---

### Task 1: Generator and the text-format fonts (Unscii, Fixed, Cozette, Spleen)

**Files:**
- Create: `crates/asciitect_io/examples/gen_library/main.rs`, `bdf.rs`, `hex.rs`
- Create: `crates/asciitect_io/assets/library-src/{unscii,fixed,cozette,spleen}/…` (sources and
  licence files), `crates/asciitect_io/assets/library/{unscii-8,unscii-16,fixed-5x8,cozette-6x13,spleen-12x24}.asciifont`
- Modify: `crates/asciitect_io/Cargo.toml` (`[[example]] name = "gen_library"`, `path =
  "examples/gen_library/main.rs"`, `test = true`), `.gitattributes`

**Interfaces:**
- Produces (inside the example): `struct Converted { font: Font, skipped: Vec<u32> }`;
  `bdf::read(text: &str) -> Result<Converted, String>`; `hex::read(text: &str, cell_h: u32) ->
  Result<Converted, String>`; `const SUBSET: [RangeInclusive<u32>; 6]`; `struct Recipe { file:
  &'static str, source: &'static str, kind: Kind, subset: bool }` with `enum Kind { Bdf, Hex {
  cell_h: u32 } }` (Task 2 adds `Otb`: declared now, it would fail clippy as never built);
  `const RECIPES: &[Recipe]`; `fn convert(recipe:
  &Recipe) -> Result<Converted, String>` (reads `CARGO_MANIFEST_DIR/assets/library-src/<source>`).
  `main` with no argument converts every recipe and writes `assets/library/<file>`, printing per
  font its cell, glyph count and skipped count. Test helpers shared by Tasks 1 and 2:
  `fn library_path(file: &str) -> PathBuf`, `fn committed(file: &str) -> Font` (reads and parses
  the committed file), `fn rows(font: &Font, ch: char) -> Vec<String>` ('#' lit, '.' off).

- [ ] **Step 1: Get Mickaël's yes, then download the sources**

Ask in chat (Global Constraints) for these files, then place them:

| Folder | Files to keep | Official source |
|---|---|---|
| `unscii/` | `unscii-8.hex`, `unscii-16.hex` (**not** `unscii-16-full`, which is GPL), `README.md` quoting the public-domain statement with its URL and the date read | http://viznut.fi/unscii/ |
| `fixed/` | `5x8.bdf` (its `COPYRIGHT` property must say public domain), `README.md` with source URL | https://www.cl.cam.ac.uk/~mgk25/ucs-fonts.tar.gz |
| `cozette/` | `cozette.bdf`, `LICENSE` | release assets of https://github.com/the-moonwitch/Cozette |
| `spleen/` | `spleen-12x24.bdf`, `LICENSE` | release of https://github.com/fcambus/spleen |

If a licence or notice read on the downloaded file contradicts the research, stop and report to
the controller: the spec's fallback is a reserve font of the same role (Spleen 5×8 for Fixed),
never a font with an unverified licence.

- [ ] **Step 2: Write the failing parser tests** (in `bdf.rs` and `hex.rs`, `#[cfg(test)]`)

```rust
// bdf.rs: a 4×6 font, ascent 5, descent 1; 'A' sits on the baseline, 'g' descends one row,
// U+4E00 has DWIDTH 8 (a wide glyph, not ASCII) and is skipped, ENCODING -1 is ignored.
#[test]
fn a_bdf_glyph_is_placed_by_its_box_from_the_ascent() {
    let converted = read(TINY_BDF).unwrap();
    assert_eq!((converted.font.cell_w(), converted.font.cell_h()), (4, 6));
    assert_eq!(rows(&converted.font, 'A'), [".##.", "#..#", "####", "#..#", "#..#", "...."]);
    assert_eq!(rows(&converted.font, 'g')[5], ".##.");
    assert_eq!(converted.skipped, [0x4E00]);
    assert_eq!(converted.font.by_char('A'), Some(GlyphId(0x41)));
}

// hex.rs: 8×8 lines; a 16-pixel-wide line is skipped, controls are skipped.
#[test]
fn a_hex_line_is_eight_pixels_per_byte_top_down() {
    let converted = read("0041:183C66667E666600\n4E00:00000000000000000000000000000000\n0007:FF00000000000000\n", 8).unwrap();
    assert_eq!(rows(&converted.font, 'A')[0], "...##...");
    assert_eq!(converted.skipped, [0x4E00, 0x0007]);
}
```

`TINY_BDF` is a test constant the implementer writes to match these assertions.

- [ ] **Step 3: Run them, expect failure**

Run: `cargo test -p asciitect_io --example gen_library`
Expected: FAIL (`read` not defined).

- [ ] **Step 4: Implement `bdf::read` and `hex::read`**

BDF rules: `cell_w` = the `DWIDTH` x shared by printable ASCII (error if they differ); `cell_h` =
`FONT_ASCENT + FONT_DESCENT`; a glyph with `BBX w h xoff yoff` puts its bitmap row 0 at
`y = FONT_ASCENT − (yoff + h)`, column 0 at `x = xoff`; a glyph with another `DWIDTH`, a pixel
outside the cell, `ENCODING −1`, or a control code point (`< 0x20`, `0x7F..=0x9F`) is skipped
(`skipped` lists, in file order, the code points of glyphs that had a bitmap and a valid
encoding). `.hex` rules: `XXXX:HEX`, `cell_h * 2` hex digits = 8 pixels wide, most significant
bit left; any other length is skipped. Both insert with `Font::insert(GlyphId(code), Some(ch),
bits)` in ascending code point order (`skipped` keeps file order).

- [ ] **Step 5: Run the parser tests, expect PASS**

- [ ] **Step 6: Recipes, subset, `convert`, `main`; generate the five files**

```rust
const SUBSET: [RangeInclusive<u32>; 6] = [
    0x20..=0x7E, 0xA0..=0x17F, 0x2190..=0x21FF, 0x2500..=0x25FF, 0x2600..=0x266F, 0x1FB00..=0x1FBFF,
];
```

Recipes: `unscii-8` (Hex 8, subset), `unscii-16` (Hex 16, subset), `fixed-5x8` (Bdf, no subset,
`convert` errors unless the file's `COPYRIGHT` contains "Public domain"), `cozette-6x13` (Bdf,
subset), `spleen-12x24` (Bdf, no subset). Run `cargo run -p asciitect_io --example gen_library`
and note what it prints.

- [ ] **Step 7: Write the freshness and reference tests** (in `main.rs`)

```rust
#[test]
fn the_committed_library_is_what_the_sources_give() {
    for recipe in RECIPES {
        let committed = std::fs::read_to_string(library_path(recipe.file)).unwrap();
        assert_eq!(read_font_file(&committed).unwrap(), convert(recipe).unwrap().font,
            "{}: run `cargo run -p asciitect_io --example gen_library` and commit", recipe.file);
    }
}

#[test]
fn known_glyphs_are_converted_exactly() {
    // Rows transcribed BY HAND from the source text (the BDF BITMAP lines with their BBX, the
    // .hex line), never copied from the generator's output.
    for (file, ch, expected) in REFERENCES { assert_eq!(rows(&committed(file), *ch), *expected, "{file} {ch}"); }
}

#[test]
fn every_full_block_fills_its_cell() {
    for recipe in RECIPES { let font = convert(recipe).unwrap().font; /* every pixel of '█' lit */ }
}
```

`REFERENCES`: one letter per font of this task (`'A'` or `'@'`), transcribed as described.

- [ ] **Step 8: Run all tests of the example, expect PASS**

Run: `cargo test -p asciitect_io --example gen_library` then `cargo clippy -p asciitect_io --all-targets --locked -- -D warnings`
Expected: PASS, no warning.

- [ ] **Step 9: Commit**

`git commit -m "feat(io): generate the built-in fonts from their BDF and hex sources"` (sources,
licence files, generated files, example, manifest, `.gitattributes`).

---

### Task 2: The fonts of VileR's pack (`.otb`)

**Files:**
- Create: `crates/asciitect_io/examples/gen_library/otb.rs`,
  `crates/asciitect_io/assets/library-src/viler/{BmPlus_IBM_CGAthin.otb,BmPlus_IBM_EGA_8x14.otb,BmPlus_IBM_VGA_8x16.otb,BmPlus_IBM_VGA_9x16.otb}`
  plus the pack's licence file (or, if it has none, `LICENSE.md` with the CC BY-SA 4.0 notice,
  `https://creativecommons.org/licenses/by-sa/4.0/` and `https://int10h.org/oldschool-pc-fonts/`)
- Create: `crates/asciitect_io/assets/library/{cga-thin-8x8,ega-8x14,vga-8x16,vga-9x16}.asciifont`
- Modify: `crates/asciitect_io/examples/gen_library/main.rs` (adds `Kind::Otb`, four recipes)

**Interfaces:**
- Consumes: `Converted`, `Recipe`, `convert` (Task 1).
- Produces: `otb::read(bytes: &[u8]) -> Result<Converted, String>`.

- [ ] **Step 1: Copy the four `.otb` files from the full pack** (`otb - Bm (linux bitmap)` folder of
  the zip from https://int10h.org/oldschool-pc-fonts/download/, already covered by Mickaël's yes).
  If `BmPlus_IBM_CGAthin.otb` does not exist, take `Bm437_IBM_CGAthin.otb` and say so.

- [ ] **Step 2: Write the failing tests** (in `main.rs`)

```rust
const VGA_A: [&str; 16] = [
    "........", "........", "...#....", "..###...", ".##.##..", "##...##.", "##...##.", "#######.",
    "##...##.", "##...##.", "##...##.", "##...##.", "........", "........", "........", "........",
];

#[test]
fn the_vga_a_is_the_rom_a() {
    let vga = committed("vga-8x16.asciifont");
    assert_eq!((vga.cell_w(), vga.cell_h()), (8, 16));
    assert_eq!(rows(&vga, 'A'), VGA_A);
    let nine = committed("vga-9x16.asciifont");
    assert_eq!((nine.cell_w(), nine.cell_h()), (9, 16));
    let with_ninth: Vec<String> = VGA_A.iter().map(|row| format!("{row}.")).collect();
    assert_eq!(rows(&nine, 'A'), with_ninth);
}

#[test]
fn the_nine_dot_vga_draws_box_lines_through_its_ninth_column() {
    let lit: Vec<usize> = rows(&committed("vga-9x16.asciifont"), '─').iter()
        .map(|row| row.matches('#').count()).collect();
    assert_eq!(lit.iter().filter(|&&n| n == 9).count(), 1);
    assert_eq!(lit.iter().sum::<usize>(), 9);
}
```

Also `(cell_w, cell_h)` of `ega-8x14` is `(8, 14)` and its `'A'` is `["........", "........",
"...#....", "..###...", ".##.##..", "##...##.", "##...##.", "#######.", "##...##.", "##...##.",
"##...##.", "........", "........", "........"]`; `cga-thin-8x8` is `(8, 8)`. If the EGA rows
disagree with the converted file, stop and report: do not replace them with the output.

- [ ] **Step 3: Run, expect FAIL** (`cargo test -p asciitect_io --example gen_library`)

- [ ] **Step 4: Implement `otb::read`**

`ttf_parser::Face::parse(bytes, 0)`; the strike is the one `glyph_raster_image(gid, u16::MAX)`
returns, `cell_h` = its `pixels_per_em`; `cell_w` = the advance of `'M'` scaled to that size
(error if printable ASCII advances differ, or if `glyph_hor_advance` is `None`: no `hmtx`); the
code points of all cmap subtables with `is_unicode()` are **collected in a `BTreeSet` first**
(platforms 0 and 3 repeat them, and a second `Font::insert` of an id fails with `DuplicateId`),
then each gives its glyph through `glyph_index`; formats `BitmapMono` and `BitmapMonoPacked` are
read as ttf-parser documents them (MSB = left, 1 = ink), any other format is an error. Placement:
`baseline_row` = `face.tables().hhea.ascender` (not `Face::ascender()`, which may return the OS/2
value) scaled to the strike; the image's `y` is its **bottom** edge measured upward from the
baseline, so its top row is `baseline_row − (y + height)`; its `x` is the column of its left
edge. Skip rules as in BDF. The two VGA tests decide the placement.

- [ ] **Step 5: Add the four recipes (no subset), regenerate, run every test of the example, expect PASS**

- [ ] **Step 6: Commit** `feat(io): convert the VileR PC fonts from their bitmap OpenType files`

---

### Task 3: The library in the program

**Files:**
- Modify: `crates/asciitect_io/src/builtin.rs`, `crates/asciitect_io/src/lib.rs`,
  `crates/asciitect_io/Cargo.toml` (`flate2 = "1.1"` in dev-dependencies), `Cargo.lock`
- Modify (compile only): `crates/asciitect_app/src/fonts.rs` (iterate `BuiltinFont`s, same
  buttons as before), `crates/asciitect_app/tests/ui/typographer.rs:435` (`builtin_fonts()[0]`)

**Interfaces:**
- Consumes: the nine generated files (Tasks 1, 2), `assets/default.asciifont`.
- Produces: `pub struct BuiltinFont { pub name: &'static str, pub credit: &'static str, pub font:
  Font }`; `pub fn builtin_fonts() -> &'static [BuiltinFont]` (a `std::sync::LazyLock`, parsed
  once per process, in the Global Constraints order). `credit` holds `DEFAULT_FONT_CREDIT` for
  every entry in this task; Task 4 gives each its own.

- [ ] **Step 1: Write the failing tests** (`builtin.rs`, replacing
  `library_contains_original_and_explicitly_named_tall_derivative`)

```rust
enum Boxes { Full, Pc }
// (name, cell_w, cell_h, glyph count, boxes). The counts are those the generator printed in
// Tasks 1 and 2; a font found below "Full" gets the level its file really has (spec §4).
const EXPECTED: [(&str, u32, u32, usize, Boxes); 10] = [ /* filled from the generator output */ ];
const PC_SET: &str = "─│┌┐└┘├┤┬┴┼═║╒╓╔╕╖╗╘╙╚╛╜╝╞╟╠╡╢╣╤╥╦╧╨╩╪╫╬▀▄█▌▐░▒▓";

#[test] fn the_library_lists_the_ten_fonts_in_order_with_their_cells_and_counts() { /* EXPECTED; [0].font == default_font() */ }
#[test] fn every_font_has_printable_ascii_and_ids_equal_to_codes() {}
#[test] fn full_fonts_have_every_box_and_block_and_pc_fonts_the_437_set() { /* Full: U+2500..=U+259F; Pc: PC_SET (48 chars) */ }
#[test] fn unscii_and_cozette_have_nothing_in_the_private_use_area() {}
#[test] fn two_fonts_of_the_same_cell_differ_on_half_the_letters_and_digits() { /* A-Z a-z 0-9: ≥ 31 differ */ }
#[test] fn the_library_is_read_once() { assert!(std::ptr::eq(builtin_fonts(), builtin_fonts())); }
#[test] fn the_library_stays_light_to_download() { /* gzip best of all texts < 300_000 bytes; print the size */ }
#[test] fn a_drawing_made_with_the_removed_tall_font_keeps_it() { /* old Tall built from default_font rows doubled, in a Document, write_project → read_project: same font */ }
#[test] fn applying_a_pc_font_keeps_glyphs_it_does_not_have() { /* a cell with ╭ of Unscii 16, Session::use_font(VGA 8×16): the cell's glyph still has ch '╭' */ }
```

- [ ] **Step 2: Run, expect FAIL** (`cargo test -p asciitect_io builtin`)

- [ ] **Step 3: Implement** a private `const LIBRARY: [(&str, &str); 10]` (name, embedded text via
  `include_str!`) feeding the `LazyLock`; `builtin_fonts()` returns its slice. Remove the Tall
  derivation. Update the two callers so everything compiles and behaves as before.

- [ ] **Step 4: Run** `cargo test -p asciitect_io` and `cargo test -p asciitect_app --test ui typographer`, expect PASS; note the gzip size printed.

- [ ] **Step 5: Commit** `feat(io): ten built-in fonts, read once, without the stretched 8x16`

---

### Task 4: Credits

**Files:**
- Create: `crates/asciitect_io/assets/library/NOTICES.txt` (UTF-8)
- Modify: `crates/asciitect_io/src/builtin.rs` (credit constants, `font_credits`),
  `crates/asciitect_io/src/lib.rs` (re-export), `crates/asciitect_app/src/dialogs.rs` (credits), `crates/asciitect_app/tests/ui/acceptance.rs`,
  `scripts/notices.ps1`, `packaging/THIRD-PARTY-NOTICES.txt` (regenerated),
  `crates/asciitect_io/assets/CREDITS.md`

**Interfaces:**
- Consumes: `BuiltinFont`, `builtin_fonts()` (Task 3).
- Produces: `pub fn font_credits() -> Vec<&'static str>` (distinct credits in list order,
  `DEFAULT_FONT_CREDIT` first).

Credit sentences (holders copied from the `LICENSE` files; adjust a name only if the file says
otherwise):
- Font8x8: `DEFAULT_FONT_CREDIT`, unchanged.
- Fixed 5×8: "Fixed 5×8 comes from the misc-fixed fonts of X11, in the public domain."
- Unscii: "Unscii 8 and Unscii 16 are by viznut, in the public domain."
- VileR: "CGA Thin 8×8, EGA 8×14, VGA 8×16 and VGA 9×16 come from the Ultimate Oldschool PC Font
  Pack by VileR (int10h.org), after the fonts of IBM PCs, under the CC BY-SA 4.0 license; converted
  without changing a glyph."
- Cozette: "Cozette is by <holder>, under the MIT license."
- Spleen: "Spleen 12×24 is by Frederic Cambus, under the BSD 2-Clause license."

`NOTICES.txt`, in list order: each credit sentence, its source URL, then the full MIT text with
Cozette's copyright line, the full BSD-2 text with Spleen's, and for VileR the licence URL
`https://creativecommons.org/licenses/by-sa/4.0/` with the pack URL.

- [ ] **Step 1: Write the failing tests**

```rust
// builtin.rs
#[test]
fn every_credit_and_the_licence_texts_are_in_the_notices() {
    const NOTICES: &str = include_str!("../assets/library/NOTICES.txt");
    for credit in font_credits() { assert!(NOTICES.contains(credit), "{credit}"); }
    for marker in ["Permission is hereby granted", "Redistributions of source code",
                   "creativecommons.org/licenses/by-sa/4.0"] { assert!(NOTICES.contains(marker)); }
    assert_eq!(font_credits().len(), 6);
    assert_eq!(font_credits()[0], DEFAULT_FONT_CREDIT);
}
```

In `acceptance.rs::help_lists_the_shortcuts_and_credits_the_font`, add
`for credit in asciitect_io::font_credits() { window.get_by_label(credit); }` and keep its two
window sizes and the "Close" check.

- [ ] **Step 2: Run, expect FAIL**

- [ ] **Step 3: Implement**: credit constants and `font_credits()`; in `dialogs.rs`, the "Credits"
  heading and one label per `font_credits()` plus `DEFAULT_PALETTE_CREDIT` move inside the
  existing `ScrollArea`, after the gestures; `notices.ps1` replaces its two hard-coded font8x8
  lines with the content of `NOTICES.txt` read as UTF-8 (palette line kept); run it to regenerate
  `THIRD-PARTY-NOTICES.txt`; `CREDITS.md`: a "Bibliothèque de polices" section per font (origin,
  licence, URL, SHA-256 of each source file, conversion by `examples/gen_library`), and the Tall
  paragraph removed.

- [ ] **Step 4: Run** `cargo test -p asciitect_io builtin`, `cargo test -p asciitect_app --test ui acceptance`,
  `& .\scripts\notices.ps1 -Check`; expect PASS.

- [ ] **Step 5: Commit** `feat: credit every built-in font in the app and the notices`

---

### Task 5: The panel

**Files:**
- Modify: `crates/asciitect_app/src/fonts.rs`, `crates/asciitect_app/tests/ui/typographer.rs`,
  `crates/asciitect_app/tests/ui/web_fonts.rs`

**Interfaces:**
- Consumes: `BuiltinFont`, `builtin_fonts()` (Task 3); `glyphs::paint_glyph`, `GlyphSheet`.
- Produces (private to `fonts.rs`): `const SAMPLE: [&str; 4]`; `fn absent(font: &Font) ->
  Vec<char>` (the characters of `SAMPLE`, in order, that `font` lacks); `fn library_row(ui: &mut
  Ui, entry: &BuiltinFont, sheet: &mut GlyphSheet, selected: bool) -> egui::Response`.

`SAMPLE` keeps the three current lines and adds `"┌─┐╔═╗╭━╮░▒▓█▀▄▌▐▖▗▘▝ éàçü"` (26 characters,
no wider than the alphabet lines).

- [ ] **Step 1: Write the failing tests**

```rust
// fonts.rs
#[test]
fn the_preview_finds_exactly_the_rounded_heavy_and_quarter_characters_missing_from_a_pc_font() {
    let font = |name: &str| &builtin_fonts().iter().find(|f| f.name == name).unwrap().font;
    for pc in ["CGA Thin 8×8", "EGA 8×14", "VGA 8×16", "VGA 9×16"] {
        assert_eq!(absent(font(pc)), ['╭', '━', '╮', '▖', '▗', '▘', '▝'], "{pc}");
    }
    for full in ["Unscii 8", "Unscii 16", "Spleen 12×24"] { assert!(absent(font(full)).is_empty(), "{full}"); }
}

#[test]
fn the_library_lists_every_built_in_font_by_name() { /* kittest harness as in `shows_your_fonts`, but the panel goes through `open(&font)`; get_by_role_and_label(Role::Button, name) for each */ }

#[test]
fn clicking_a_row_previews_that_font() {
    /* click get_by_role_and_label(Role::Button, "VGA 8×16") — a plain get_by_label would also find
       the preview's heading, which repeats the name once chosen; the preview line reads
       format!("{} glyphs · 8 × 16 pixels", count) and the row's node is toggled() */
}

#[test]
fn apply_stays_reachable_in_the_smallest_window() { /* 820 × 560, Abel imported (settings shown): "Apply font" and "Cancel" rects inside the screen */ }
```

`tests/ui/typographer.rs`: a test that opens Fonts, clicks "Spleen 12×24", presses "Apply font",
and asserts the document font is 12 × 24. `tests/ui/web_fonts.rs`: in a page, every
`builtin_fonts()` name is in the panel. Keep the existing typographer test of Review Focus 3
working with `get_by_role_and_label(Role::Button, builtin_fonts()[0].name)`. If `absent` finds
another set for a font (spec §4 fallback; VileR's "Plus" fonts may hold some of the seven), the
test follows the file and the difference goes into "État".

- [ ] **Step 2: Run, expect FAIL** (`cargo test -p asciitect_app fonts` and `cargo test -p asciitect_app --test ui -- typographer web_fonts`)

- [ ] **Step 3: Implement**: `FontPanel.builtins: &'static [BuiltinFont]` (empty by default, set in
  `open`), `names: Vec<GlyphSheet>` (one per font, resized to `builtins.len()` at the top of
  `show`, so a panel built without `open`, as in `shows_your_fonts`, still works); the "Built-in
  library" rows in a framed vertical list; each row
  draws the name glyph by glyph at the integer scale `max(1, 20 / cell_h)`, the right side reads
  `format!("{} × {} · {} glyphs", w, h, n)` in `theme::DIM`, the selected row uses the selection
  fill; `library_row` sets `widget_info` to `WidgetInfo::selected(WidgetType::SelectableLabel,
  true, selected, entry.name)` so tests and screen readers find the name; a click does what the
  old button did. `sample` paints a missing character as a dashed outline in `theme::DIM` inside
  its 16 × 32 cell.

- [ ] **Step 4: Run** the same commands plus `cargo clippy --locked --target wasm32-unknown-unknown -p asciitect_app -- -D warnings`; expect PASS.

- [ ] **Step 5: Commit** `feat(app): the font library as a list drawn in each font, misses shown dotted`

---

### Task 6: Whole verification and record

- [ ] **Step 1:** Run `packaging/build-web.ps1` and note the size of `packaging/out/web/*.wasm` and
  of its gzip; put them in "État" next to the sizes measured before Task 1 (Global Constraints).
- [ ] **Step 2:** Run `verify.ps1` from PowerShell. Expected last line: `PASS`.
- [ ] **Step 3:** Fill "État" below: verdict, sizes, glyph counts, every deviation from the spec's
  table (level, substitution, skipped glyphs), and the list for Mickaël to look at by eye (the
  panel on the desktop and in Edge, one drawing switched between Font8x8, VGA 8×16 and Spleen).
- [ ] **Step 4:** Commit `docs(plan): record the verdict of the font library`.

## État

**Verdict (2026-10-17) : `verify.ps1` PASS** sur `9bd295f` (branche `polices-fournies`, partie de
`main` `4cd7df0`) : 1 035 tests Rust (969 avant le lot), banc Edge 180 contrôles, notices à jour.
Exécution par sous-agents : 5 tâches relues une à une (aucune ronde de correction), relecture
d'ensemble « avec corrections » (une vague, 5 points, re-relue), puis une correction du banc Edge.

**Poids en ligne.** `.wasm` : 6 140 440 → 7 516 959 octets ; gzip -9 : 2 280 897 → 2 384 982
(+104 Ko, comme le test de poids : 104 295 octets pour les dix textes). Garde de 8 Mio respectée.

**Les dix polices** (case, glyphes, cadres et blocs) : Font8x8 8×8 351 complets ; Fixed 5×8
1 425 complets ; Unscii 8 8×8 850 complets ; CGA Thin 8×8 754 jeu du PC ; Cozette 6×13 977
complets ; EGA 8×14 754 jeu du PC ; Unscii 16 8×16 847 complets ; VGA 8×16 754 jeu du PC ; VGA
9×16 754 jeu du PC ; Spleen 12×24 925 complets. Les quatre polices de VileR ont aussi U+2581 et
aucun de `╭━╮▖▗▘▝`. Lettres et chiffres différents (sur 62) entre polices de même case : 59 à 62.

**Écarts au plan, décidés en cours de route** (détail dans le registre d'exécution) :
- Le lecteur BDF coupe une seule colonne qui dépasse à droite au lieu d'écarter le glyphe :
  Cozette dessine 233 glyphes une colonne au-delà de sa case de 6 (dont `4`, `q`, `█` et 95
  cadres et blocs). Même règle que l'import TTF (pixels hors case coupés).
- La hauteur de case d'un `.otb` vient de l'ascendant et du descendant `hhea`, pas de la taille
  de la frappe (l'EGA 8×14 range ses images dans une frappe de 16).
- Le lecteur `.otb` écarte, sans jamais couper, un glyphe qui déborde (couper retoucherait une
  police CC BY-SA) ; aucun ne déborde.
- Les polices de VileR donnent 754 glyphes imprimables (787 points de code moins les 33
  contrôles, copies au pixel de glyphes gardés) ; la spec est corrigée (« 782 » était faux).
- Source de Fixed : `https://www.cl.cam.ac.uk/~mgk25/download/ucs-fonts.tar.gz` (l'adresse du
  plan répondait 404). Titulaire de Cozette : « Ines ». Copyright de VileR repris du README du
  pack v2.2.
- Deux corrections de mise en page dans le panneau : hauteur minimale de la zone qui défile (la
  ligne suivante se trouvait cochée pendant que la fenêtre se calait) et nouvelle image demandée
  quand la fenêtre change de taille (« Apply font » sous le bord à 820 × 560).
- Les lettres des noms se touchent à 125 % et 150 % d'affichage (`glyphs::drawn_size`, testé à
  six échelles).
- Mentions : la phrase « sans garantie » de VileR ajoutée (CC BY-SA 4.0), la palette séparée des
  licences de polices.
- Banc Edge : il compte maintenant dix polices avant « Open font » (`files.mjs`).

**Laissé en l'état (mineurs relevés, sans effet visible).** Spleen garde 7 glyphes Powerline en
zone d'usage privé (pas de sous-ensemble pour elle) ; les crédits ne s'atteignent qu'en faisant
défiler toute la liste des raccourcis dans l'aide ; un fichier de police nommé comme une police
de la bibliothèque (`Cozette.ttf`) en surligne la ligne (déjà le cas avant).

**À regarder à l'œil par Mickaël** : le panneau « Fonts… » sur le bureau et dans Edge (noms nets,
écrits chacun avec sa police, ligne choisie surlignée, cases pointillées pour une police du PC) ;
un même dessin passé de Font8x8 à VGA 8×16 puis à Spleen 12×24 ; l'aide (F1) jusqu'aux crédits ;
si possible le panneau à 125 % ou 150 % d'affichage.

### Recette à l'œil (2026-10-17)

- **Le panneau, bureau et Edge.** Premier passage par Claude, dans son propre navigateur
  (Chromium) et sur une capture du bureau : dix noms écrits chacun dans sa police, ligne cliquée
  surlignée, sept cases pointillées pour VGA 8×16. Remarques de Claude, pour Mickaël : le nom
  « Cozette » est nettement plus petit que les autres (échelle entière, 13 px ne se double pas
  sous 20 px) ; à l'ouverture, aucune ligne n'était surlignée.
  **Remarque de Mickaël** en essayant : choisir une police doit la montrer tout de suite sur le
  vrai dessin, sans « Apply font », pour comparer ; et le panneau doit être à gauche pour voir
  l'image entière. Ses choix (questions, tous A1) : clic et flèches ↑↓ ; panneau collé au bord
  gauche, sur toute la hauteur, sans assombrir ; ligne « Document font » en tête de liste.
  **Fait** (branche `polices-fournies`) : la session essaie une police sur le dessin
  (`Session::begin_font_trial`, `try_font`, `finish_font_trial`, `cancel_font_trial`), toujours
  adaptée depuis la police du dessin, gardée en une seule étape d'annulation par « Apply font »,
  rendue par « Cancel » ou Échap ; ni l'enregistrement, ni la copie de secours, ni l'export de
  la police ne voient une police seulement essayée (`committed_snapshot`, `drawing_font`,
  `Editor::settle`). Le dessin se recale dans la partie du canevas laissée visible
  (`view::uncovered`), seulement si la taille des cases change ; « Cancel » remet la vue
  d'avant. Un clic à côté du panneau ne le ferme plus. Le banc Edge a dû apprendre la nouvelle
  ligne (`files.mjs`) et a trouvé un défaut : la ligne qui a le focus clavier ne se voyait pas
  quand elle était aussi la ligne montrée ; elle a maintenant son contour.
  **Verdict de Mickaël : conforme**, sur le bureau et dans Edge.
- **Un même dessin, Font8x8 → VGA 8×16 → Spleen 12×24**, avec l'aperçu en direct : **conforme**
  (Mickaël).
- **L'aide (F1) jusqu'aux crédits.** Premier passage par Claude : six phrases sur les polices puis
  la palette. Remarque : la première phrase dit « The built-in 8×8 font » alors que trois polices
  intégrées sont en 8×8 ; elle devrait nommer Font8x8. **Verdict de Mickaël : conforme** ; sur
  son choix (A1), la phrase nomme maintenant Font8x8, dans l'aide et dans les mentions, et le test
  des crédits exige le nom exact de chaque police.
- **Le panneau à 125 %** (Edge, Ctrl et « + » deux fois) : **conforme** (Mickaël).

**Recette terminée le 2026-10-17.** Restent ouverts, sans demande de Mickaël : le nom « Cozette »
plus petit que les autres (signalé, pas retenu).
