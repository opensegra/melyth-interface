use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::clip_canvas_snapshot::ClipCanvas;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot, ShownRegions};
use melyth_interface::region::canvas_answer::CanvasAnswer;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::TestOutcome;

fn masked_region() -> MediaEditorRegion {
    let clip = ClipCanvas { width_pixels: 1000, height_pixels: 1000, masking: true, ..ClipCanvas::default() };
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        regions: ShownRegions { header: false, sidebar: false, ..ShownRegions::default() },
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    });
    region.respond(&RegionEvent::Resized { width_points: 1000.0, height_points: 500.0, pixels_per_point: 2.0 });

    region
}

fn sent(region: &mut MediaEditorRegion, event: &RegionEvent) -> Vec<Action> {
    region
        .respond(event)
        .commands
        .into_iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator {
                operation: PressedOperation::MediaEditor(MediaEditorOperator::EditCanvas { action }),
            } => Some(*action),
            _ => None,
        })
        .collect()
}

fn pressed(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn moved(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }
}

fn released(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn answer(region: &mut MediaEditorRegion, operator: OperatorId) -> Option<CanvasAnswer> {
    region.answer_clip_operator(operator, &OperatorChoice::default())
}

#[test]
fn a_slide_is_tried_at_the_press_and_follows_until_the_release() -> TestOutcome {
    let mut region = masked_region();
    let view = region.clip_view_transform().ok_or("no clip view")?;
    let (from, to) = (view.point_of_uv([0.4, 0.5]), view.point_of_uv([0.6, 0.5]));

    region.respond(&pressed(from));

    let Some(CanvasAnswer::Tried { slide }) = answer(&mut region, OperatorId::MASK_SLIDE_POINT) else {
        return Err("the slide waits for the engine's answer".into());
    };
    let gesture = slide.gesture;

    assert!(!region.holds_keys(), "nothing is held before the engine finds a point");
    region.hold_mask_slide(slide);

    let steps = sent(&mut region, &moved(to));
    let [Action::Mask(MaskAction::SlidePoint { location: Some(start), to: Some(end), gesture: held, .. })] =
        steps.as_slice()
    else {
        return Err(format!("one step: {steps:?}").into());
    };

    assert!((end[0] - start[0] - 0.2).abs() < 1e-3, "{start:?} {end:?}");
    assert_eq!(*held, Some(gesture));
    assert!(matches!(
        sent(&mut region, &released(to)).as_slice(),
        [Action::Interface(InterfaceAction::EndGesture { cancel: false, .. })]
    ));

    Ok(())
}

#[test]
fn box_select_in_mask_mode_selects_mask_points() -> TestOutcome {
    let mut region = masked_region();
    let view = region.clip_view_transform().ok_or("no clip view")?;
    let (from, to) = (view.point_of_uv([0.2, 0.2]), view.point_of_uv([0.6, 0.6]));

    region.respond(&moved(from));
    assert_eq!(answer(&mut region, OperatorId::MASK_SELECT_BOX), Some(CanvasAnswer::Taken));
    region.respond(&pressed(from));
    region.respond(&moved(to));

    assert!(matches!(sent(&mut region, &released(to)).as_slice(), [Action::Mask(MaskAction::SelectBox { .. })]));

    Ok(())
}

#[test]
fn the_tracking_operators_pass_on_in_mask_mode() -> TestOutcome {
    let mut region = masked_region();
    let point = region.clip_view_transform().ok_or("no clip view")?.point_of_uv([0.5, 0.5]);

    region.respond(&pressed(point));

    for operator in [OperatorId::CLIP_SLIDE_MARKER, OperatorId::CLIP_SELECT_BOX, OperatorId::UV_CURSOR_SET] {
        assert_eq!(answer(&mut region, operator), Some(CanvasAnswer::PassedOn), "{operator:?}");
    }

    Ok(())
}

#[test]
fn the_frame_view_carries_the_clip_size_and_its_zoom() -> TestOutcome {
    let region = masked_region();
    let shown = region.mask_frame_view().ok_or("no frame view")?;

    assert_eq!(shown.frame_size, [1000.0, 1000.0]);
    assert!(shown.zoom[0] > 0.0 && (shown.zoom[0] - shown.zoom[1]).abs() < 1e-4, "{:?}", shown.zoom);

    Ok(())
}
