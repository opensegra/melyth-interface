use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::mask_overlay::mask_canvas_shown::MaskCanvasShown;
use melyth_interface::mask_overlay::mask_transform_modal::MaskModalKind;
use melyth_interface::media_editors::clip_canvas_snapshot::ClipCanvas;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot, ShownRegions};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::TestOutcome;

fn masked_region(selection_median: Option<[f32; 2]>, masking: bool) -> MediaEditorRegion {
    let mask = MaskCanvasShown { selection_median, ..MaskCanvasShown::default() };
    let clip = ClipCanvas { width_pixels: 1000, height_pixels: 1000, masking, mask, ..ClipCanvas::default() };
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

fn moved(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }
}

fn pressed(point: RegionPoint, button: LogicalPointerButton) -> RegionEvent {
    RegionEvent::PointerPressed { point, button, modifiers: KeyModifiers::default(), clicks: 1 }
}

#[test]
fn scale_feather_follows_the_pointer_and_a_press_keeps_it() -> TestOutcome {
    let mut region = masked_region(Some([0.5, 0.5]), true);
    let view = region.clip_view_transform().ok_or("no clip view")?;
    let (near, far) = (view.point_of_uv([0.6, 0.5]), view.point_of_uv([0.7, 0.5]));

    region.respond(&moved(near));

    assert_eq!(region.start_canvas_transform(MaskModalKind::Feather), Some(true));

    let steps = sent(&mut region, &moved(far));
    let [
        Action::Interface(InterfaceAction::BeginGesture { gesture }),
        Action::Mask(MaskAction::Transform { feather: Some(feather), gesture: Some(sent_gesture), .. }),
    ] = steps.as_slice()
    else {
        return Err(format!("a gesture begins with one step: {steps:?}").into());
    };

    assert_eq!(gesture, sent_gesture);
    assert!((feather - 2.0).abs() < 1e-3, "{feather}");

    let release = RegionEvent::PointerReleased {
        point: far,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    };

    assert!(sent(&mut region, &release).is_empty(), "the button's own release leaves it open");
    assert!(matches!(
        sent(&mut region, &pressed(far, LogicalPointerButton::Primary)).as_slice(),
        [Action::Interface(InterfaceAction::EndGesture { cancel: false, .. })]
    ));

    Ok(())
}

#[test]
fn the_move_key_starts_over_the_clip_and_a_secondary_press_undoes_it() -> TestOutcome {
    let mut region = masked_region(Some([0.5, 0.5]), true);
    let view = region.clip_view_transform().ok_or("no clip view")?;
    let (from, to) = (view.point_of_uv([0.4, 0.5]), view.point_of_uv([0.5, 0.75]));

    region.respond(&moved(from));
    region.respond(&RegionEvent::KeyPressed { key: "g".to_owned(), modifiers: KeyModifiers::default() });

    let steps = sent(&mut region, &moved(to));
    let Some(Action::Mask(MaskAction::Transform { translate: Some([across, up]), .. })) = steps.last() else {
        return Err(format!("the points move: {steps:?}").into());
    };

    assert!((across - 0.1).abs() < 1e-3 && (up - 0.25).abs() < 1e-3, "{across} {up}");
    assert!(matches!(
        sent(&mut region, &pressed(to, LogicalPointerButton::Secondary)).as_slice(),
        [Action::Interface(InterfaceAction::EndGesture { cancel: true, .. })]
    ));

    Ok(())
}

#[test]
fn nothing_starts_without_a_selected_point_or_outside_mask_mode() {
    assert_eq!(masked_region(None, true).start_canvas_transform(MaskModalKind::Move), Some(false));
    assert_eq!(masked_region(Some([0.5, 0.5]), false).start_canvas_transform(MaskModalKind::Move), Some(false));
}
