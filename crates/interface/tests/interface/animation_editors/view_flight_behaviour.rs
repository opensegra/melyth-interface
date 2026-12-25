use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};

fn opened_editor() -> AnimationEditorsRegion {
    let mut region = AnimationEditorsRegion::new(AnimationEditorKind::DopeSheet, "area.timing");

    region.adopt(AnimationEditorsSnapshot { frame_start: 1, frame_end: 250, ..AnimationEditorsSnapshot::default() });
    region.respond(&RegionEvent::Resized { width_points: 1200.0, height_points: 400.0, pixels_per_point: 2.0 });

    region
}

fn adopted(region: &mut AnimationEditorsRegion, frame_end: i32) {
    region.adopt(AnimationEditorsSnapshot { frame_start: 1, frame_end, ..AnimationEditorsSnapshot::default() });
}

fn pressed_home() -> RegionEvent {
    RegionEvent::KeyPressed { key: "home".to_owned(), modifiers: KeyModifiers::default() }
}

#[test]
fn home_starts_a_flight_rather_than_jumping_the_view() {
    let mut region = opened_editor();
    let standing = region.view_range();

    adopted(&mut region, 40);

    let _ = region.respond(&pressed_home());

    assert_eq!(region.view_range(), standing, "the first step stands where the view was");
    assert!(region.advance_time(0.02), "a flight is still in the air after a frame");
    assert_ne!(region.view_range(), standing, "the frame moved the view");
}

#[test]
fn the_flight_lands_and_then_asks_for_nothing_more() {
    let mut region = opened_editor();
    let standing = region.view_range();

    adopted(&mut region, 40);

    let _ = region.respond(&pressed_home());

    let mut frames = 0;

    while region.advance_time(0.02) {
        frames += 1;

        assert!(frames < 100, "a flight that never lands");
    }

    let landed = region.view_range();

    assert!(landed.span() < standing.span(), "{landed:?} against {standing:?}");
    assert!(!region.advance_time(0.02), "a landed flight asks for no more frames");
    assert_eq!(region.view_range(), landed, "a landed view stays where it landed");
}

#[test]
fn a_region_with_no_flight_asks_for_no_more_frames() {
    let mut region = opened_editor();

    assert!(!region.advance_time(0.05));
}
