//! The state of the mirror axes: where they are and whether they fit a canvas.

use asciitect_core::Mirror;

#[test]
fn turning_an_axis_on_puts_it_in_the_middle() {
    assert_eq!(Mirror::OFF.with_vertical(true, 80).vertical, Some(80));
    assert_eq!(Mirror::OFF.with_horizontal(true, 25).horizontal, Some(25));
    let both = Mirror::OFF
        .with_vertical(true, 80)
        .with_horizontal(true, 25);
    assert_eq!(both.with_vertical(false, 80).vertical, None);
    assert_eq!(both.with_vertical(false, 80).horizontal, Some(25));
    assert!(both.is_on());
    assert!(!Mirror::OFF.is_on());
}

#[test]
fn fits_keeps_axes_inside() {
    let axis = |v: u32| Mirror {
        vertical: Some(v),
        horizontal: None,
    };
    assert!(axis(1).fits(10, 5));
    assert!(axis(19).fits(10, 5));
    assert!(!axis(0).fits(10, 5));
    assert!(!axis(20).fits(10, 5));
    let across = Mirror {
        vertical: None,
        horizontal: Some(9),
    };
    assert!(across.fits(10, 5));
    assert!(
        !Mirror {
            horizontal: Some(10),
            ..across
        }
        .fits(10, 5)
    );
    assert!(axis(1).fits(1, 1));
    assert!(!axis(2).fits(1, 1));
    assert!(Mirror::OFF.fits(1, 1));
}

#[test]
fn a_one_cell_canvas_centers_at_one() {
    let both = Mirror {
        vertical: Some(7),
        horizontal: Some(3),
    };
    let centered = both.centered(1, 1);
    assert_eq!((centered.vertical, centered.horizontal), (Some(1), Some(1)));
    assert!(centered.fits(1, 1));
    assert_eq!(Mirror::OFF.centered(5, 5), Mirror::OFF);
}
