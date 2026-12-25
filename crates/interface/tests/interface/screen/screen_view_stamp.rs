use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::view_state::melyth_screen_hosts::ScreenHosts;
use melyth_interface::view_state::screen_view_inputs::{ScreenViewInputs, ScreenViewStamp};

#[test]
fn a_view_stamp_is_stale_until_read_and_again_when_any_input_moves() {
    let mut stamp = ScreenViewStamp::default();
    let inputs = ScreenViewInputs::default();

    assert!(stamp.is_stale(&inputs), "nothing was read yet");

    stamp.note_read(inputs);

    assert!(!stamp.is_stale(&inputs));
    assert!(stamp.is_stale(&ScreenViewInputs { project_epoch: 1, ..inputs }));
    assert!(stamp.is_stale(&ScreenViewInputs { shelf_view: 1, ..inputs }));
}

#[test]
fn a_user_only_shelf_view_change_makes_the_stamp_stale() {
    let mut hosts = ScreenHosts::default();
    let before = ScreenViewInputs { shelf_view: hosts.shelf_view_revision, ..ScreenViewInputs::default() };

    hosts.view_stamp.note_read(before);

    assert!(!hosts.view_stamp.is_stale(&before));

    hosts.note_shelf_view_changed();

    let after = ScreenViewInputs { shelf_view: hosts.shelf_view_revision, ..before };

    assert!(hosts.view_stamp.is_stale(&after));
}

#[test]
fn a_screen_with_no_dock_has_none_settling() {
    let screen = InterfaceScreen::new(800.0, 600.0, 2.0);

    assert!(!screen.has_settling_dock());
}
