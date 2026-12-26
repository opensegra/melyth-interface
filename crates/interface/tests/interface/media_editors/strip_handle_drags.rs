use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_editor_operators::{MediaEditorOperator, STRIP_CONTROL_PREFIX};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, SequencerStrip,
};
use melyth_interface::media_editors::sequencer_preview_snapshot::SequencerViewShown;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target};

fn one_strip() -> MediaEditorSnapshot {
    let strip = SequencerStrip {
        id: "7".to_owned(),
        channel: 1,
        frame_start: 1.0,
        frame_end: 51.0,
        takes_handles: true,
        ..SequencerStrip::default()
    };

    MediaEditorSnapshot {
        content: MediaContent::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: vec![strip].into(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view: SequencerViewShown::Timeline,
            preview: None,
        },
        ..MediaEditorSnapshot::default()
    }
}

fn answered(region: &mut MediaEditorRegion, event: &RegionEvent) -> Vec<MediaEditorOperator> {
    region
        .respond(event)
        .commands
        .into_iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::MediaEditor(operator) } => Some(operator),
            _ => None,
        })
        .collect()
}

fn pressed(at: RegionPoint) -> RegionEvent {
    let button = LogicalPointerButton::Primary;

    RegionEvent::PointerPressed { point: at, button, modifiers: KeyModifiers::default(), clicks: 1 }
}

#[test]
fn dragging_an_end_of_a_strip_selects_its_handle_and_moves_only_that_end() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(one_strip(), &mut atlas);
    let control = format!("{STRIP_CONTROL_PREFIX}7");
    let mut drawn = |region: &mut MediaEditorRegion| -> Option<PointRect> {
        let laid = region.laid_out(&REGION_VIEW, &mut atlas);

        target(&laid.hits.targets, &control).map(|target| target.rect)
    };
    let before = drawn(&mut region).ok_or("no strip")?;
    let on_end = point(before.max_x() - 2.0, before.y + 0.5 * before.height);
    let dragged = point(on_end.x - 60.0, on_end.y);
    let selects = MediaEditorOperator::SelectHandle {
        strip: "7".to_owned(),
        side: StripSide::Right,
        with_neighbour: false,
        extend: false,
    };

    assert_eq!(answered(&mut region, &pressed(on_end)), [selects]);

    let moved =
        answered(&mut region, &RegionEvent::PointerMoved { point: dragged, modifiers: KeyModifiers::default() });
    let after = drawn(&mut region).ok_or("no strip")?;

    assert!(matches!(moved[..], [MediaEditorOperator::PreviewHandles { frames: Some(frames) }] if frames < 0));
    assert!((after.x - before.x).abs() < 0.01 && after.width < before.width, "{before:?} then {after:?}");

    let released = answered(
        &mut region,
        &RegionEvent::PointerReleased {
            point: dragged,
            button: LogicalPointerButton::Primary,
            modifiers: KeyModifiers::default(),
        },
    );

    assert!(matches!(
        released[..],
        [
            MediaEditorOperator::PreviewHandles { frames: None },
            MediaEditorOperator::MoveStrips { frames, channels: 0 }
        ] if frames < 0
    ));

    Ok(())
}
