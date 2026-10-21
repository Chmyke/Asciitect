use asciitect_app::animation::Playback;
use asciitect_core::Frame;

#[test]
fn variable_durations_and_long_suspensions_do_not_drift() {
    let frames = [
        Frame { duration_ms: 100 },
        Frame { duration_ms: 250 },
        Frame { duration_ms: 50 },
    ];
    let mut p = Playback::default();
    p.start(10.0, 0, &frames);
    assert_eq!(p.advance(10.099, &frames, true).unwrap().0, 0);
    assert_eq!(p.advance(10.1001, &frames, true).unwrap().0, 1);
    assert_eq!(p.advance(10.3501, &frames, true).unwrap().0, 2);
    assert_eq!(p.advance(1010.1001, &frames, true).unwrap().0, 1);
    let (frame, wait) = p.advance(1010.1001, &frames, true).unwrap();
    assert_eq!(frame, 1);
    assert!((wait - 0.2499).abs() < 0.001);
}

#[test]
fn nonloop_stops_on_last_frame_and_zero_delays_are_bounded() {
    let frames = [Frame { duration_ms: 0 }, Frame { duration_ms: 100 }];
    let mut p = Playback::default();
    p.start(0.0, 1, &frames);
    assert_eq!(p.advance(0.101, &frames, false).unwrap().0, 1);
    assert!(!p.is_playing());
    p.start(0.0, 0, &frames);
    assert_eq!(p.advance(0.002, &frames, true).unwrap().0, 1);
    p.stop();
    assert!(p.advance(10.0, &frames, true).is_none());
}

#[test]
fn an_animation_without_frames_stops_playing_and_shows_nothing() {
    let frames = [Frame { duration_ms: 100 }, Frame { duration_ms: 100 }];
    let mut p = Playback::default();
    p.start(0.0, 0, &frames);
    assert!(p.is_playing());
    assert!(p.advance(0.05, &[], true).is_none());
    assert!(!p.is_playing());
}

#[test]
fn one_frame_has_nothing_to_play() {
    let frames = [Frame { duration_ms: 100 }];
    let mut p = Playback::default();
    p.start(0.0, 0, &frames);
    assert!(!p.is_playing());
    assert!(p.advance(0.05, &frames, true).is_none());
    p.start(0.0, 0, &[]);
    assert!(!p.is_playing());
}
