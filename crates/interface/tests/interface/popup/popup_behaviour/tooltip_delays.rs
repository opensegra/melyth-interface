use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::popup::tooltip_metrics::{
    DRAG_THRESHOLD_POINTS, QUICK_DELAY_SECONDS, REOPENS_WITHIN_SECONDS, SETTLED_DELAY_SECONDS,
};
use melyth_interface::popup::tooltip_timing::{TooltipPass, TooltipResting, TooltipTiming};

const UI_TOOLTIP_DELAY: f64 = 0.5;
const UI_TOOLTIP_DELAY_QUICK: f64 = 0.2;
const REOPEN_WINDOW_SECONDS: f64 = 0.1;
const DRAG_THRESHOLD_MOUSE: f32 = 3.0;

fn at(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

fn settled_on(control_id: &str) -> TooltipResting<'_> {
    TooltipResting {
        control_id,
        has_something_to_say: true,
        shows_quick_label_first: false,
        is_tall_label: false,
        is_forced: false,
    }
}

fn quick_settled_on(control_id: &str) -> TooltipResting<'_> {
    TooltipResting { shows_quick_label_first: true, ..settled_on(control_id) }
}

#[test]
fn the_two_delays_are_the_reference_s_own() {
    assert_eq!(SETTLED_DELAY_SECONDS, UI_TOOLTIP_DELAY, "UI_TOOLTIP_DELAY is 0.5 (UI_interface_c.hh:3066)");
    assert_eq!(QUICK_DELAY_SECONDS, UI_TOOLTIP_DELAY_QUICK, "UI_TOOLTIP_DELAY_QUICK is 0.2 (UI_interface_c.hh:3067)");
    assert_eq!(
        REOPENS_WITHIN_SECONDS, REOPEN_WINDOW_SECONDS,
        "a tooltip closed less than 0.1 s ago reopens at once (interface_handlers.cc:9719)"
    );
    assert_eq!(
        DRAG_THRESHOLD_POINTS, DRAG_THRESHOLD_MOUSE,
        "the motion that restarts the timer is WM_event_drag_threshold, U.drag_threshold_mouse 3 \
         (DNA_userdef_types.h:1211, wm_event_query.cc:419-426)"
    );
}

#[test]
fn a_plain_control_waits_half_a_second_and_then_shows_the_whole_tip() {
    let mut timing = TooltipTiming::default();

    timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0);

    assert_eq!(
        timing.settle(0.49),
        None,
        "nothing shows before UI_TOOLTIP_DELAY of 0.5 s (interface_handlers.cc:9357, UI_interface_c.hh:3066)"
    );
    assert_eq!(
        timing.settle(0.5),
        Some(TooltipPass::Full),
        "at 0.5 s the whole tip is shown in one pass (interface_handlers.cc:9356-9359)"
    );
}

#[test]
fn a_truncated_label_shows_its_label_at_point_two_and_the_whole_tip_at_half_a_second() {
    let mut timing = TooltipTiming::default();

    timing.enter(quick_settled_on("outliner.object.name"), at(100.0, 100.0), 0.0);

    assert_eq!(
        timing.settle(0.19),
        None,
        "a quick tip waits UI_TOOLTIP_DELAY_QUICK of 0.2 s (interface_handlers.cc:9356-9357)"
    );
    assert_eq!(
        timing.settle(0.2),
        Some(TooltipPass::QuickLabel),
        "pass 1 shows the label alone (interface_handlers.cc:9327-9332, 9360-9364)"
    );
    assert_eq!(
        timing.settle(0.49),
        Some(TooltipPass::QuickLabel),
        "the second pass waits UI_TOOLTIP_DELAY - UI_TOOLTIP_DELAY_QUICK, another 0.3 s \
         (interface_handlers.cc:9331)"
    );
    assert_eq!(
        timing.settle(0.5),
        Some(TooltipPass::Full),
        "pass 0 replaces the label with the whole tip 0.5 s after the pointer settled \
         (interface_handlers.cc:9327-9332)"
    );
}

#[test]
fn a_tooltip_closed_a_moment_ago_comes_back_at_once() {
    let mut timing = TooltipTiming::default();

    timing.enter(quick_settled_on("outliner.object.name"), at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::QuickLabel, 0.2);
    timing.leave(1.0);
    timing.enter(quick_settled_on("outliner.object.other"), at(100.0, 140.0), 1.05);

    assert_eq!(
        timing.settle(1.05),
        Some(TooltipPass::QuickLabel),
        "within 0.1 s of a tooltip closing the next label tip is shown immediately with \
         WM_tooltip_immediate_init (interface_handlers.cc:9716-9722)"
    );
}

#[test]
fn a_tooltip_closed_long_ago_waits_its_delay_again() {
    let mut timing = TooltipTiming::default();

    timing.enter(quick_settled_on("outliner.object.name"), at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::QuickLabel, 0.2);
    timing.leave(1.0);
    timing.enter(quick_settled_on("outliner.object.other"), at(100.0, 140.0), 2.0);

    assert_eq!(
        timing.settle(2.0),
        None,
        "past the 0.1 s window the timer is started again, not fired (interface_handlers.cc:9719)"
    );
    assert_eq!(timing.settle(2.2), Some(TooltipPass::QuickLabel));
}

#[test]
fn a_waiting_tooltip_restarts_only_once_the_pointer_has_really_moved() {
    let mut timing = TooltipTiming::default();

    timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0);

    assert!(
        !timing.note_pointer(at(101.0, 101.0), 0.1),
        "movement within the drag threshold leaves the timer alone, so a pen or a touch can still \
         reach a tooltip (interface_handlers.cc:10481-10485)"
    );
    assert!(
        timing.note_pointer(at(104.0, 104.0), 0.2),
        "movement past WM_event_drag_threshold restarts the timer while nothing is showing \
         (interface_handlers.cc:10481-10485)"
    );
    assert_eq!(
        timing.settle(0.6),
        None,
        "the restarted timer counts the full 0.5 s from the new resting point \
         (interface_handlers.cc:10488-10491)"
    );
    assert_eq!(timing.settle(0.71), Some(TooltipPass::Full));
}

#[test]
fn a_shown_tooltip_does_not_chase_the_pointer() {
    let mut timing = TooltipTiming::default();

    timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::Full, 0.5);

    assert!(
        !timing.note_pointer(at(140.0, 140.0), 0.6),
        "with the tooltip showing the reference resets it only for a tall label, otherwise the tooltip \
         would follow the pointer (interface_handlers.cc:10473-10479)"
    );
    assert_eq!(timing.shown_pass(), Some(TooltipPass::Full));
    assert!(timing.is_showing());
}

#[test]
fn a_tall_label_s_tooltip_is_repositioned_when_the_pointer_moves_inside_it() {
    let mut timing = TooltipTiming::default();
    let tall_label = TooltipResting { is_tall_label: true, ..settled_on("filebrowser.thumbnail") };

    timing.enter(tall_label, at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::Full, 0.5);

    assert!(
        timing.note_pointer(at(160.0, 160.0), 0.6),
        "a Label taller than UI_UNIT_Y is the exception: moving inside it dismisses and repositions the \
         tooltip (interface_handlers.cc:10476-10479)"
    );
    assert_eq!(timing.shown_pass(), None);
}

#[test]
fn a_control_with_nothing_to_say_arms_no_timer_at_all() {
    let mut timing = TooltipTiming::default();
    let empty = TooltipResting { has_something_to_say: false, ..settled_on("view3d.region.background") };

    assert!(
        !timing.enter(empty, at(100.0, 100.0), 0.0),
        "with no field to show the reference's tooltip init returns nullptr and WM_tooltip_init clears the \
         state, so nothing opens (interface_region_tooltip.cc:1411, 1695-1718, wm_tooltip.cc:126-128)"
    );
    assert!(!timing.is_armed(), "nothing is rested on, so no pass can ever come due");
    assert_eq!(timing.settle(10.0), None, "waiting longer does not make an empty tooltip appear");
}

#[test]
fn turning_tooltips_off_arms_nothing_unless_the_control_forces_one() {
    let mut timing = TooltipTiming::default();
    let forced = TooltipResting { is_forced: true, ..settled_on("view3d.header.orientation") };

    timing.note_showing_tooltips(false);

    assert!(
        !timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0),
        "the reference arms the timer only when `U.flag & USER_TOOLTIPS` is set (interface_handlers.cc:9352)"
    );
    assert!(
        timing.enter(forced, at(100.0, 100.0), 0.0),
        "`data->tooltip_force` overrides the preference (interface_handlers.cc:9352)"
    );
    assert_eq!(timing.settle(0.5), Some(TooltipPass::Full));
}

#[test]
fn a_drag_in_progress_arms_nothing() {
    let mut timing = TooltipTiming::default();

    timing.note_dragging(true);

    assert!(
        !timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0),
        "the reference arms the timer only when the window manager holds no drag, `!wm->runtime->drags.first` \
         (interface_handlers.cc:9355)"
    );

    timing.note_dragging(false);

    assert!(timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 1.0));
}

#[test]
fn a_tooltip_already_seen_is_held_until_the_pointer_really_moves() {
    let mut timing = TooltipTiming::default();

    timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::Full, 0.5);
    timing.hold_until_movement(0.6);

    assert!(
        !timing.enter(settled_on("view3d.header.orientation"), at(100.0, 100.0), 0.7),
        "`blocks_set_tooltips(region, false)` disables the block's tooltips once one has been shown, and \
         `button_tooltip_timer_reset` then arms nothing (interface_handlers.cc:9286-9296, 9354, 9815)"
    );
    assert!(
        !timing.note_pointer(at(101.0, 100.0), 0.8),
        "motion within the drag threshold is not the movement that re-enables them \
         (interface_handlers.cc:10484-10491)"
    );
    assert!(!timing.enter(settled_on("view3d.header.orientation"), at(101.0, 100.0), 0.9));

    timing.note_pointer(at(140.0, 100.0), 1.0);

    assert!(
        timing.enter(settled_on("view3d.header.orientation"), at(140.0, 100.0), 1.0),
        "`blocks_set_tooltips(region, true)` re-enables them on the next real movement \
         (interface_handlers.cc:10488-10491)"
    );
    assert_eq!(timing.settle(1.5), Some(TooltipPass::Full));
}

#[test]
fn a_quick_tip_rearmed_while_it_is_showing_skips_the_label_pass() {
    let mut timing = TooltipTiming::default();
    let tall_quick = TooltipResting { is_tall_label: true, ..quick_settled_on("filebrowser.thumbnail") };

    timing.enter(tall_quick, at(100.0, 100.0), 0.0);
    timing.note_shown(TooltipPass::QuickLabel, 0.2);

    assert!(timing.note_pointer(at(160.0, 160.0), 0.3), "a tall label repositions its tooltip on movement");
    assert_eq!(
        timing.settle(0.49),
        None,
        "the restarted timer is UI_TOOLTIP_DELAY_QUICK again (interface_handlers.cc:9356-9359)"
    );
    assert_eq!(
        timing.settle(0.5),
        Some(TooltipPass::Full),
        "with a tooltip already on screen the quick tip's pass is set to 0, not 1, so the whole tip comes \
         back without a second label pass (interface_handlers.cc:9360-9364)"
    );
}
