use melyth_action_values::grease_pencil::annotation::{AnnotationOwnerKind, AnnotationSpace};
use melyth_actions::annotation_action::{AnnotateMode, AnnotationAction};
use melyth_actions::operator_ids::Action;
use melyth_foundation::data_block_store::Store;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView, ClipMarker, ClipTrack};
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, ShownRegions, ToolButton,
};
use melyth_interface::media_editors::sequencer_preview_snapshot::{SequencerPreview, SequencerViewShown};
use melyth_interface::region::annotation_canvas::AnnotationCanvasShown;
use melyth_interface::region::annotation_rows::AnnotationSubject;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target};

fn clip_region(view: ClipEditorView, subject: AnnotationSubject) -> MediaEditorRegion {
    let track = ClipTrack {
        marker: Some(ClipMarker { position: [0.25, 0.5], ..ClipMarker::default() }),
        active: true,
        ..ClipTrack::default()
    };
    let clip =
        ClipCanvas { width_pixels: 1920, height_pixels: 1080, tracks: vec![track], view, ..ClipCanvas::default() };
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        regions: ShownRegions { header: false, sidebar: false, ..ShownRegions::default() },
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    });
    region.respond(&RegionEvent::Resized { width_points: 1000.0, height_points: 500.0, pixels_per_point: 2.0 });
    region.adopt_annotation(AnnotationCanvasShown { subject: Some(subject), ..AnnotationCanvasShown::default() });

    region
}

fn dragged(region: &mut MediaEditorRegion, from: RegionPoint, to: RegionPoint) -> Vec<Action> {
    let modifiers = KeyModifiers::default();
    let button = LogicalPointerButton::Primary;
    let events = [
        RegionEvent::PointerPressed { point: from, button, modifiers, clicks: 1 },
        RegionEvent::PointerMoved { point: to, modifiers },
        RegionEvent::PointerReleased { point: to, button, modifiers },
    ];

    events
        .iter()
        .flat_map(|event| region.respond(event).commands)
        .filter_map(|command| match command {
            RegionCommand::RunOperator {
                operation: PressedOperation::MediaEditor(MediaEditorOperator::Annotate { action }),
            } => Some(*action),
            _ => None,
        })
        .collect()
}

#[test]
fn an_armed_line_draws_once_and_a_track_keeps_it_relative_to_its_marker() -> TestOutcome {
    let mut region = clip_region(ClipEditorView::Clip, AnnotationSubject::Track(8));
    let view = region.clip_view_transform().ok_or("no clip view")?;
    let (from, to) = (view.point_of_uv([0.25, 0.5]), view.point_of_uv([0.5, 0.75]));

    assert!(dragged(&mut region, from, to).is_empty(), "nothing is armed yet");
    assert!(region.arm_annotation(AnnotateMode::DrawStraight));

    let drawn = dragged(&mut region, from, to);
    let [Action::Annotation(AnnotationAction::Annotate { owner, owner_id, points: Some(points), .. })] =
        drawn.as_slice()
    else {
        return Err(format!("one stroke is sent: {drawn:?}").into());
    };

    assert_eq!((*owner, *owner_id), (Some(AnnotationOwnerKind::Track), Some(8)));
    assert!(points[0][0].abs() < 1e-4 && points[0][1].abs() < 1e-4, "{points:?}");
    assert!((points[1][0] - 0.25).abs() < 1e-4 && (points[1][1] - 0.25).abs() < 1e-4, "{points:?}");
    assert!(dragged(&mut region, from, to).is_empty(), "the button arms one stroke");

    Ok(())
}

#[test]
fn only_the_clip_view_can_be_annotated() {
    let mut region = clip_region(ClipEditorView::Graph, AnnotationSubject::Clip(8));

    assert!(!region.arm_annotation(AnnotateMode::Draw));
}

#[test]
fn the_preview_s_annotate_tool_draws_in_pixels_from_the_frame_s_centre() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let preview =
        SequencerPreview { frame_width_pixels: 1920, frame_height_pixels: 1080, ..SequencerPreview::default() };
    let tool = |title: &str, arrives: Option<&str>| ToolButton {
        title: title.to_owned(),
        icon: "ops.gpencil.draw".to_owned(),
        arrives: arrives.map(str::to_owned),
    };
    let snapshot = MediaEditorSnapshot {
        editor_icon: "SEQUENCE".to_owned(),
        regions: ShownRegions { toolbar: true, ..ShownRegions::default() },
        tools: vec![tool("Move", Some("#159")), tool("Annotate Line", None)],
        content: MediaContent::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: Store::new(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::Preview,
            preview: Some(preview),
        },
        ..MediaEditorSnapshot::default()
    };
    let mut region = region_with(snapshot, &mut atlas);

    region.adopt_annotation(AnnotationCanvasShown {
        subject: Some(AnnotationSubject::Scene),
        ..AnnotationCanvasShown::default()
    });

    let targets = region.laid_out(&REGION_VIEW, &mut atlas).hits.targets.clone();
    let button = target(&targets, "tool.Annotate Line").ok_or("no annotate tool")?;
    let centre = point(button.rect.x + 0.5 * button.rect.width, button.rect.y + 0.5 * button.rect.height);

    assert!(button.enabled);
    assert!(!target(&targets, "tool.Move").ok_or("no move tool")?.enabled);
    assert!(dragged(&mut region, centre, centre).is_empty());

    let area = region.preview_rect().ok_or("no preview")?;
    let frame = region.preview_view().ok_or("no preview view")?.frame_rect_in(area);
    let middle = point(frame.x + 0.5 * frame.width, frame.y + 0.5 * frame.height);
    let right = point(frame.x + 0.75 * frame.width, middle.y);
    let drawn = dragged(&mut region, middle, right);

    let [Action::Annotation(AnnotationAction::Annotate { space, points: Some(points), .. })] = drawn.as_slice() else {
        return Err(format!("one stroke is sent: {drawn:?}").into());
    };

    assert_eq!(*space, Some(AnnotationSpace::Image));
    assert!(points[0][0].abs() < 0.1 && points[0][1].abs() < 0.1, "{points:?}");
    assert!((points[1][0] - 480.0).abs() < 0.1, "{points:?}");

    Ok(())
}
