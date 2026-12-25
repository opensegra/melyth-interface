use melyth_interface::popup::popup_geometry::PopupPlacement;
use melyth_interface::popup::popup_region::REPORT_LEAVE_DISTANCE_POINTS;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_stack::PopupStack;
use melyth_interface::popup::text_bubble_region::TextBubbleSpec;

use crate::support::{TestOutcome, at, load_system_atlas, moved, open_in, spec_of};

#[test]
fn a_report_wraps_and_goes_once_the_pointer_moves_away() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut stack = PopupStack::new();
    let report = PopupContent::Report(TextBubbleSpec {
        lines: vec![
            "Melyth could not apply the modifier because the mesh has no faces. Add faces first and try again."
                .to_owned(),
        ],
        icon: Some("xmark.octagon.fill".to_owned()),
        icon_tint: Some(0xff4d_4dff),
        max_width_points: Some(240.0),
    });

    open_in(&mut stack, &mut atlas, spec_of(report, at(500.0, 500.0), PopupPlacement::HangingFromAnchor))?;

    let rect = stack.popups().first().ok_or("no report")?.rect;
    let near = stack.respond(&moved(500.0 + REPORT_LEAVE_DISTANCE_POINTS - 1.0, 500.0), 0.0, &mut atlas);
    let far = stack.respond(&moved(500.0 + REPORT_LEAVE_DISTANCE_POINTS + 1.0, 500.0), 0.0, &mut atlas);

    assert!(rect.width <= 240.0 + 0.01 && rect.height > 30.0, "wrapped into {rect:?}");
    assert!((rect.y - 500.0).abs() < 0.01);
    assert!(near.closed.is_empty() && far.closed.len() == 1 && !far.consumed);

    Ok(())
}
