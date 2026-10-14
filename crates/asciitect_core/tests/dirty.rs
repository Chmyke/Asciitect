use asciitect_core::{CellRect, Dirty};

fn cell(x: u32, y: u32) -> Dirty {
    Dirty::Cells(CellRect { x, y, w: 1, h: 1 })
}

#[test]
fn merging_sparse_regions_covers_every_edit_without_overlapping_patches() {
    let (cols, rows) = (241_u32, 139_u32);
    let mut first = Dirty::None;
    let mut second = Dirty::None;
    let mut changed = Vec::new();
    for i in 0..37 {
        let point = ((i * 71 + 7) % cols, (i * 31 + 11) % rows);
        changed.push(point);
        if i % 2 == 0 {
            first = first.union(cell(point.0, point.1));
        } else {
            second = second.union(cell(point.0, point.1));
        }
    }
    let dirty = first.union(second);
    assert_eq!(dirty.union(Dirty::None), dirty);
    assert_eq!(Dirty::None.union(dirty), dirty);
    assert_eq!(dirty.union(Dirty::All), Dirty::All);
    assert_eq!(Dirty::All.union(dirty), Dirty::All);
    let mut painted = vec![false; (cols * rows) as usize];
    for region in dirty.regions(cols, rows) {
        assert!(region.w > 0 && region.h > 0);
        assert!(region.x + region.w <= cols && region.y + region.h <= rows);
        for y in region.y..region.y + region.h {
            for x in region.x..region.x + region.w {
                let previous = std::mem::replace(&mut painted[(y * cols + x) as usize], true);
                assert!(!previous, "patches overlap at ({x}, {y})");
            }
        }
    }
    for (x, y) in changed {
        assert!(
            painted[(y * cols + x) as usize],
            "changed cell ({x}, {y}) was missed"
        );
    }
}

#[test]
fn a_dense_edit_coalesces_to_one_clipped_region() {
    let (cols, rows) = (73, 59);
    let mut dirty = Dirty::None;
    for y in 0..rows {
        for x in 0..cols {
            dirty = dirty.union(cell(x, y));
        }
    }
    assert_eq!(
        dirty.regions(cols, rows).collect::<Vec<_>>(),
        vec![CellRect {
            x: 0,
            y: 0,
            w: cols,
            h: rows
        }]
    );
}

#[test]
fn small_edits_keep_their_exact_rectangle() {
    let dirty = cell(3, 4).union(cell(5, 6));
    assert_eq!(
        dirty,
        Dirty::Cells(CellRect {
            x: 3,
            y: 4,
            w: 3,
            h: 3
        })
    );
    assert_eq!(
        dirty.regions(4, 5).collect::<Vec<_>>(),
        vec![CellRect {
            x: 3,
            y: 4,
            w: 1,
            h: 1
        }]
    );
    assert!(Dirty::None.regions(4, 5).next().is_none());
}

#[test]
fn a_rectangle_joins_tiles_the_same_way_from_either_side() {
    let tiles = cell(0, 0).union(cell(100, 100));
    let lone = cell(40, 70);
    assert_eq!(lone.union(tiles), tiles.union(lone));
    let tile = |x, y| CellRect { x, y, w: 32, h: 32 };
    assert_eq!(
        lone.union(tiles).regions(128, 128).collect::<Vec<_>>(),
        vec![tile(0, 0), tile(32, 64), tile(96, 96)]
    );
}

#[test]
fn rectangles_that_cover_no_canvas_cell_add_no_tile() {
    let empty = Dirty::Cells(CellRect {
        x: 500,
        y: 500,
        w: 0,
        h: 0,
    });
    let beyond = Dirty::Cells(CellRect {
        x: asciitect_core::MAX_CANVAS,
        y: 0,
        w: 5,
        h: 1,
    });
    let only_origin = vec![CellRect {
        x: 0,
        y: 0,
        w: 32,
        h: 32,
    }];
    for nothing in [empty, beyond] {
        // Far enough from the origin that the union switches to tiles.
        let dirty = cell(0, 0).union(nothing);
        assert!(matches!(dirty, Dirty::Tiles(_)), "{nothing:?}");
        assert_eq!(dirty.regions(1024, 1024).collect::<Vec<_>>(), only_origin);
    }
}

#[test]
fn each_view_reads_what_changed_since_it_last_looked() {
    use asciitect_core::{Document, Font, GlyphId, Session, ViewId};
    let mut font = Font::new(1, 1).unwrap();
    font.insert(GlyphId(1), Some('#'), vec![true]).unwrap();
    let mut s = Session::new(Document::new(8, 4, font).unwrap());
    let onion = ViewId(1);
    assert_eq!(
        s.take_changes(onion),
        Dirty::All,
        "a view starts by seeing everything"
    );
    assert_eq!(s.take_dirty(), Dirty::All);
    s.pointer_down(1, 1);
    s.pointer_up(1, 1);
    assert_eq!(s.take_dirty(), cell(1, 1));
    assert_eq!(s.take_dirty(), Dirty::None, "the canvas has seen it");
    s.pointer_down(5, 2);
    s.pointer_up(5, 2);
    // The onion skin did not look in between: it gets both edits, whatever the canvas read.
    assert_eq!(s.take_changes(onion), cell(1, 1).union(cell(5, 2)));
    assert_eq!(s.take_changes(onion), Dirty::None);
    assert_eq!(s.take_dirty(), cell(5, 2));
    assert_eq!(
        s.take_changes(ViewId(7)),
        Dirty::All,
        "a later view starts from everything"
    );
}
