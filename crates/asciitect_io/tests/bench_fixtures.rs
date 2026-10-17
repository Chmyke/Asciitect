//! The square drawing the Edge bench opens (`packaging/web-bench/square.asciitect`): it must be
//! exactly what the program writes, or the bench's byte for byte comparison would test the file,
//! not the program.

use asciitect_core::CellShape;
use asciitect_io::{read_project, write_project};

#[test]
fn square_fixture_is_a_square_drawing_written_as_the_program_writes_it() {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../packaging/web-bench/square.asciitect"
    );
    let text = std::fs::read_to_string(path).expect("the square fixture can be read");
    let doc = read_project(&text).expect("the square fixture is a valid project");
    assert_eq!(doc.cell_shape(), CellShape::Square);
    assert_eq!((doc.font.cell_w(), doc.font.cell_h()), (8, 16));
    // Not assert_eq!: a failure would print both 24 KB files.
    assert!(
        write_project(&doc) == text,
        "the fixture is not what the program writes: fix the file, not the test"
    );
}
