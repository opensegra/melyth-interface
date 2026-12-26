use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::actions_clip::clip_action::ClipAction;
use melyth_actions::actions_clip::clip_action_choices::ClipSelectMode;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::mask_overlay::mask_transform_modal::MaskModalKind;
use melyth_interface::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipEditorView, ClipGraphCanvas, ClipMarker, ClipTrack, ShownTransformCenters,
};
use melyth_interface::media_editors::clip_frame_strip::ClipFrameStrip;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_region::clip_canvas_presses::CanvasAnswer;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot, ShownRegions};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::TestOutcome;

fn region_showing(view: ClipEditorView, masking: bool) -> MediaEditorRegion {
    let marker = ClipMarker {
        position: [0.5, 0.5],
        offset_position: [0.5, 0.5],
        pattern_corners: [[-0.1, -0.1], [0.1, -0.1], [0.1, 0.1], [-0.1, 0.1]],
        ..ClipMarker::default()
    };
    let clip = ClipCanvas {
        width_pixels: 1000,
        height_pixels: 1000,
        masking,
        view,
        tracks: vec![ClipTrack {
            name: "Left".to_owned(),
            marker: Some(marker),
            selected: true,
            ..ClipTrack::default()
        }],
        marker_centers: ShownTransformCenters { median: Some([0.5, 0.5]), bounds_middle: Some([0.5, 0.5]) },
        graph: ClipGraphCanvas {
            frame_range: [0.0, 100.0],
            value_range: [-10.0, 10.0],
            shows_knots: true,
            ..ClipGraphCanvas::default()
        },
        frame_strip: ClipFrameStrip { scene_frames: [1, 100], current_frame: 1, ..ClipFrameStrip::default() },
        ..ClipCanvas::default()
    };
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        regions: ShownRegions { header: false, sidebar: false, ..ShownRegions::default() },
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    });
    region.respond(&RegionEvent::Resized { width_points: 1000.0, height_points: 500.0, pixels_per_point: 2.0 });

    region
}

fn clip_region() -> MediaEditorRegion {
    region_showing(ClipEditorView::Clip, false)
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

fn pressed(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    }
}

fn released(point: RegionPoint) -> RegionEvent {
    RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers: KeyModifiers::default() }
}

fn point_of(region: &MediaEditorRegion, place: [f32; 2]) -> Result<RegionPoint, Box<dyn std::error::Error>> {
    Ok(region.clip_view_transform().ok_or("no clip view")?.point_of_uv(place))
}

fn answer(region: &mut MediaEditorRegion, operator: OperatorId) -> Option<CanvasAnswer> {
    region.answer_clip_operator(operator, &OperatorChoice::default())
}

#[test]
fn a_press_on_the_canvas_reaches_the_keymap_and_one_in_mask_mode_stays() -> TestOutcome {
    let mut tracking = clip_region();
    let mut masking = region_showing(ClipEditorView::Clip, true);
    let point = point_of(&tracking, [0.2, 0.2])?;

    assert!(tracking.takes_pointer_at(point), "nothing is pressed yet");
    tracking.respond(&pressed(point));
    masking.respond(&pressed(point));

    assert!(!tracking.takes_pointer_at(point));
    assert!(masking.takes_pointer_at(point));

    tracking.respond(&released(point));

    assert!(tracking.takes_pointer_at(point));

    Ok(())
}

#[test]
fn a_click_selects_at_its_place_and_lets_the_next_row_run() -> TestOutcome {
    let mut region = clip_region();
    let point = point_of(&region, [0.25, 0.75])?;

    region.respond(&pressed(point));

    let Some(CanvasAnswer::Applied { actions, passes_on: true }) = answer(&mut region, OperatorId::CLIP_SELECT) else {
        return Err("the click selects and passes on".into());
    };
    let [Action::Clip(ClipAction::Select { location: Some([across, up]), extend: Some(false), .. })] =
        actions.as_slice()
    else {
        return Err(format!("one selection: {actions:?}").into());
    };

    assert!((across - 0.25).abs() < 1e-3 && (up - 0.75).abs() < 1e-3, "{across} {up}");

    Ok(())
}

#[test]
fn a_press_on_a_marker_slides_it_until_the_release() -> TestOutcome {
    let mut region = clip_region();
    let (from, to) = (point_of(&region, [0.5, 0.5])?, point_of(&region, [0.6, 0.5])?);

    region.respond(&pressed(from));

    assert_eq!(answer(&mut region, OperatorId::CLIP_SLIDE_MARKER), Some(CanvasAnswer::Taken));

    let steps = sent(&mut region, &moved(to));

    assert!(
        matches!(
            steps.as_slice(),
            [
                Action::Interface(InterfaceAction::BeginGesture { .. }),
                Action::Clip(ClipAction::SlideMarker { offset: Some([across, _]), .. }),
            ] if (across - 0.1).abs() < 1e-3
        ),
        "{steps:?}"
    );
    assert!(matches!(
        sent(&mut region, &released(to)).as_slice(),
        [Action::Interface(InterfaceAction::EndGesture { cancel: false, .. })]
    ));
    assert!(!region.holds_keys());

    Ok(())
}

#[test]
fn a_press_beside_every_marker_passes_the_slide_on() -> TestOutcome {
    let mut region = clip_region();
    let point = point_of(&region, [0.1, 0.9])?;

    region.respond(&pressed(point));

    assert_eq!(answer(&mut region, OperatorId::CLIP_SLIDE_MARKER), Some(CanvasAnswer::PassedOn));

    Ok(())
}

#[test]
fn escape_undoes_an_open_move_and_the_region_keeps_its_keys_meanwhile() -> TestOutcome {
    let mut region = clip_region();
    let (from, to) = (point_of(&region, [0.4, 0.5])?, point_of(&region, [0.5, 0.75])?);

    region.respond(&moved(from));

    assert_eq!(region.start_canvas_transform(MaskModalKind::Move), Some(true));
    assert!(region.holds_keys());

    let steps = sent(&mut region, &moved(to));
    let Some(Action::Clip(ClipAction::TransformMarkers { transform, .. })) = steps.last() else {
        return Err(format!("the tracks move: {steps:?}").into());
    };
    let [across, up] = transform.translate.ok_or("the step is a move")?;

    assert!((across - 0.1).abs() < 1e-3 && (up - 0.25).abs() < 1e-3, "{across} {up}");

    let escape = RegionEvent::KeyPressed { key: "escape".to_owned(), modifiers: KeyModifiers::default() };

    assert!(matches!(
        sent(&mut region, &escape).as_slice(),
        [Action::Interface(InterfaceAction::EndGesture { cancel: true, .. })]
    ));

    Ok(())
}

#[test]
fn box_select_waits_for_a_press_and_selects_on_release() -> TestOutcome {
    let mut region = clip_region();
    let (from, to) = (point_of(&region, [0.6, 0.7])?, point_of(&region, [0.2, 0.3])?);

    assert_eq!(answer(&mut region, OperatorId::CLIP_SELECT_BOX), Some(CanvasAnswer::Taken));
    region.respond(&pressed(from));
    region.respond(&moved(to));

    let selected = sent(&mut region, &released(to));
    let [Action::Clip(ClipAction::SelectBox { xmin: Some(left), xmax: Some(right), mode: Some(mode), .. })] =
        selected.as_slice()
    else {
        return Err(format!("one box: {selected:?}").into());
    };

    assert!((left - 0.2).abs() < 1e-3 && (right - 0.6).abs() < 1e-3, "{left} {right}");
    assert_eq!(*mode, ClipSelectMode::Set);

    Ok(())
}

#[test]
fn circle_select_paints_in_one_undo_group_and_stays_open() -> TestOutcome {
    let mut region = clip_region();
    let (from, to) = (point_of(&region, [0.4, 0.4])?, point_of(&region, [0.5, 0.5])?);

    answer(&mut region, OperatorId::CLIP_SELECT_CIRCLE);

    let first = sent(&mut region, &pressed(from));
    let second = sent(&mut region, &moved(to));
    let last = sent(&mut region, &released(to));

    assert!(matches!(
        first.as_slice(),
        [
            Action::Interface(InterfaceAction::BeginUndoGroup),
            Action::Clip(ClipAction::SelectCircle { mode: Some(ClipSelectMode::Set), .. }),
        ]
    ));
    assert!(matches!(
        second.as_slice(),
        [Action::Clip(ClipAction::SelectCircle { mode: Some(ClipSelectMode::Add), .. })]
    ));
    assert!(matches!(last.as_slice(), [Action::Interface(InterfaceAction::EndUndoGroup)]));
    assert!(region.holds_keys());

    Ok(())
}

#[test]
fn a_lasso_from_a_press_selects_the_drawn_path() -> TestOutcome {
    let mut region = clip_region();
    let corners = [point_of(&region, [0.2, 0.2])?, point_of(&region, [0.8, 0.2])?, point_of(&region, [0.5, 0.8])?];

    region.respond(&pressed(corners[0]));
    answer(&mut region, OperatorId::CLIP_SELECT_LASSO);
    region.respond(&moved(corners[1]));
    region.respond(&moved(corners[2]));

    let selected = sent(&mut region, &released(corners[2]));

    assert!(
        matches!(selected.as_slice(), [Action::Clip(ClipAction::SelectLasso { path: Some(path), .. })] if path.len() == 3),
        "{selected:?}"
    );

    Ok(())
}

#[test]
fn the_frame_strip_sets_the_frame_and_the_rest_of_the_canvas_does_not() {
    let mut region = clip_region();
    let on_strip = RegionPoint { x: 500.0, y: 498.0 };
    let above = RegionPoint { x: 500.0, y: 200.0 };

    region.respond(&pressed(above));
    assert_eq!(answer(&mut region, OperatorId::CLIP_CHANGE_FRAME), Some(CanvasAnswer::PassedOn));

    region.respond(&pressed(on_strip));
    assert!(matches!(
        answer(&mut region, OperatorId::CLIP_CHANGE_FRAME),
        Some(CanvasAnswer::Applied { actions, passes_on: false })
            if matches!(actions.as_slice(), [Action::Clip(ClipAction::ChangeFrame { frame: Some(51) })])
    ));
    assert!(matches!(
        sent(&mut region, &moved(RegionPoint { x: 105.0, y: 498.0 })).as_slice(),
        [Action::Clip(ClipAction::ChangeFrame { frame: Some(11) })]
    ));
}

#[test]
fn the_graph_view_selects_by_frame_and_speed_and_refuses_the_canvas_operators() {
    let mut region = region_showing(ClipEditorView::Graph, false);
    let point = RegionPoint { x: 250.0, y: 125.0 };

    region.respond(&pressed(point));

    let Some(CanvasAnswer::Applied { actions, .. }) = answer(&mut region, OperatorId::CLIP_GRAPH_SELECT) else {
        panic!("the graph selects")
    };

    assert!(
        matches!(
            actions.as_slice(),
            [Action::Clip(ClipAction::GraphSelect { location: Some([frame, speed]), .. })]
                if (frame - 25.0).abs() < 1e-3 && (speed - 5.0).abs() < 1e-3
        ),
        "{actions:?}"
    );
    assert_eq!(answer(&mut region, OperatorId::CLIP_SELECT), Some(CanvasAnswer::PassedOn));
}
