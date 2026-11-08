//! The texts of the timeline that carry values or choose their form: they read as they did when
//! the screens spelled them out.

use super::*;

#[test]
fn a_frame_rate_reads_with_its_unit() {
    let fps = |value: f64, decimals: usize| TimelineText::Fps { value, decimals }.to_string();
    assert_eq!(fps(10.0, 0), "10 fps");
    assert_eq!(fps(12.5, 1), "12.5 fps");
    assert_eq!(fps(12.5, 2), "12.5 fps");
    assert_eq!(fps(1000.0 / 3.0, 3), "333.333 fps");
    assert_eq!(fps(0.333, 3), "0.333 fps");
    assert_eq!(fps(10.0, 2), "10 fps");
    assert_eq!(TimelineText::FpsBelowHundredth.to_string(), "< 0.01 fps");
}

#[test]
fn the_texts_that_reserve_a_width_keep_their_letters() {
    assert_eq!(TimelineText::LongestDuration.to_string(), "99999 ms");
    assert_eq!(TimelineText::DurationSuffix.to_string(), " ms");
}

#[test]
fn the_accessible_names_of_the_grid_carry_their_numbers() {
    assert_eq!(
        TimelineText::CelName { layer: 2, frame: 5 }.to_string(),
        "Layer 2, frame 5"
    );
    assert_eq!(
        TimelineText::LayerVisible { number: 3 }.to_string(),
        "Layer 3 visible"
    );
    assert_eq!(
        TimelineText::LayerLocked { number: 3 }.to_string(),
        "Layer 3 locked"
    );
    assert_eq!(
        TimelineText::LayerSolo { number: 3 }.to_string(),
        "Layer 3 solo"
    );
    assert_eq!(TimelineText::Frame { number: 4 }.to_string(), "Frame 4");
    assert_eq!(
        TimelineText::FrameTip {
            number: 4,
            duration: TimelineText::Milliseconds { ms: 80 }.to_string()
        }
        .to_string(),
        "Frame 4 \u{b7} 80 ms"
    );
    assert_eq!(
        TimelineText::Rate {
            value: 8.333,
            decimals: 2
        }
        .to_string(),
        "8.33"
    );
}

#[test]
fn the_duration_tip_names_how_many_frames_it_changes() {
    assert_eq!(
        TimelineText::DurationOfPicked { count: 3 }.to_string(),
        "Duration of each of the 3 picked frames"
    );
}

#[test]
fn the_actions_on_blocks_read_as_the_menus_show_them() {
    assert_eq!(TimelineText::SplitBlock.to_string(), "Split here");
    assert_eq!(TimelineText::MakeUnique.to_string(), "Make unique");
    assert_eq!(TimelineText::DeleteBlock.to_string(), "Delete block");
    assert_eq!(TimelineText::ExtendBlock.to_string(), "Extend");
    assert_eq!(
        TimelineText::MergeIdentical.to_string(),
        "Merge identical frames"
    );
    assert_eq!(
        TimelineText::CelHeld { from: 1, to: 3 }.to_string(),
        "held from frame 1 to 3"
    );
}

#[test]
fn the_group_entries_read_as_the_menu_shows_them() {
    assert_eq!(TimelineText::GroupLayer.to_string(), "Group layer");
    assert_eq!(TimelineText::Ungroup.to_string(), "Ungroup");
    assert_eq!(
        TimelineText::GroupContent { number: 3 }.to_string(),
        "Layer 3 content"
    );
}

#[test]
fn the_preview_names_the_reduction_of_the_pixels() {
    assert_eq!(
        TimelineText::PixelsOneToOne.to_string(),
        "1:1 pixels \u{b7} scroll to inspect"
    );
    assert_eq!(
        TimelineText::PixelsReduced { step: 4 }.to_string(),
        "1:4 pixels \u{b7} scroll to inspect"
    );
}
