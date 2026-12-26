use melyth_engine_session::preview_pictures::StripTextEditMarks;
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_colours::{
    RETIMING_SEGMENT, RETIMING_SEGMENT_SELECTED, preview_metadata_back, preview_metadata_text, retiming_key_border,
    text_strip_cursor, text_strip_selection,
};
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditorSnapshot, SequencerStrip, ShownStripKind,
};
use melyth_interface::media_editors::media_widget_press::MediaWidgetPress;
use melyth_interface::media_editors::retiming_keys::{RetimingKeyShown, RetimingSegmentShown, StripRetiming};
use melyth_interface::media_editors::sequencer_preview_snapshot::{SequencerPreview, SequencerViewShown};
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, region_with, target, texts_in};

fn sequencer(view: SequencerViewShown, preview: Option<SequencerPreview>) -> MediaEditorSnapshot {
    let retiming = StripRetiming {
        keys: vec![
            RetimingKeyShown { frame: 21, selected: false, ..RetimingKeyShown::default() },
            RetimingKeyShown { frame: 61, selected: true, ..RetimingKeyShown::default() },
        ],
        segments: vec![
            RetimingSegmentShown { from: 1, to: 21, selected: false, speed: "100%".to_owned() },
            RetimingSegmentShown { from: 21, to: 61, selected: true, speed: "50%".to_owned() },
        ],
    };
    let strip = SequencerStrip {
        id: "1".to_owned(),
        kind: ShownStripKind::Movie,
        channel: 1,
        frame_start: 1.0,
        frame_end: 81.0,
        retiming: Some(retiming),
        ..SequencerStrip::default()
    };

    MediaEditorSnapshot {
        content: MediaContent::Sequencer {
            timing: FrameTiming { frame_start: 1, frame_end: 101, ..FrameTiming::default() },
            playback: PlaybackState::default(),
            strips: vec![strip].into(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view,
            preview,
        },
        ..MediaEditorSnapshot::default()
    }
}

fn polygons_of(items: &[DrawItem], colour: Rgba) -> usize {
    items.iter().filter(|shown| matches!(shown, DrawItem::Polygon(face) if face.colour == colour)).count()
}

fn boxes_of(items: &[DrawItem], fill: Rgba) -> usize {
    items.iter().filter(|shown| matches!(shown, DrawItem::RoundBox(shape) if shape.fill_top == fill)).count()
}

fn operators_in(commands: &[RegionCommand]) -> Vec<MediaEditorOperator> {
    commands
        .iter()
        .filter_map(|command| match command.run_operation() {
            Some(PressedOperation::MediaEditor(operator)) => Some(operator.clone()),
            _ => None,
        })
        .collect()
}

fn pressed(region: &mut MediaEditorRegion, at: RegionPoint) -> Vec<MediaEditorOperator> {
    let event = RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    };

    operators_in(&region.respond(&event).commands)
}

fn released(region: &mut MediaEditorRegion, at: RegionPoint) -> Vec<MediaEditorOperator> {
    let event = RegionEvent::PointerReleased {
        point: at,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    };

    operators_in(&region.respond(&event).commands)
}

#[test]
fn a_strip_draws_its_retiming_keys_segments_and_speeds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer(SequencerViewShown::Timeline, None), &mut atlas);
    let items = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.clone();

    assert_eq!(polygons_of(&items, retiming_key_border(false)), 1);
    assert_eq!(polygons_of(&items, retiming_key_border(true)), 1);
    assert_eq!(boxes_of(&items, RETIMING_SEGMENT), 1);
    assert_eq!(boxes_of(&items, RETIMING_SEGMENT_SELECTED), 1);

    let texts = texts_in(&mut region, &mut atlas);

    assert!(texts.iter().any(|text| text == "100%") && texts.iter().any(|text| text == "50%"), "{texts:?}");

    Ok(())
}

#[test]
fn a_retiming_key_is_selected_by_a_press_and_moved_by_a_drag() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(sequencer(SequencerViewShown::Timeline, None), &mut atlas);
    let targets = region.laid_out(&REGION_VIEW, &mut atlas).hits.targets.clone();
    let centre_of = |frame: i32| {
        let control_id = MediaWidgetPress::RetimingKey { strip: "1".to_owned(), frame }.control_id();
        let rect = target(&targets, &control_id).map(|found| found.rect).ok_or(control_id)?;

        Ok::<_, String>(RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height })
    };
    let (plain, selected) = (centre_of(21)?, centre_of(61)?);

    assert_eq!(
        pressed(&mut region, plain),
        [MediaEditorOperator::SelectRetimingKey { strip: "1".to_owned(), frame: 21, extend: false }]
    );
    assert!(released(&mut region, plain).is_empty());

    region.laid_out(&REGION_VIEW, &mut atlas);
    assert!(pressed(&mut region, selected).is_empty(), "a selected key stays selected until the release");

    let points_per_frame = (selected.x - plain.x) / 40.0;
    let end = RegionPoint { x: selected.x + 10.0 * points_per_frame, y: selected.y };

    region.respond(&RegionEvent::PointerMoved { point: end, modifiers: KeyModifiers::default() });
    assert_eq!(released(&mut region, end), [MediaEditorOperator::MoveRetimingKeys { frames: 10 }]);

    Ok(())
}

#[test]
fn the_preview_draws_the_metadata_and_the_marks_of_a_text_edit() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let corners = |low: f32| [[low, 0.4], [low + 0.1, 0.4], [low + 0.1, 0.6], [low, 0.6]];
    let preview = SequencerPreview {
        frame_width_pixels: 1920,
        frame_height_pixels: 1080,
        text_marks: Some(StripTextEditMarks {
            cursor: Some(corners(0.2)),
            selection: vec![corners(0.4), corners(0.6)],
        }),
        metadata: MetadataBoxes { top_lines: vec!["File: shot.png".to_owned()], ..MetadataBoxes::default() },
        ..SequencerPreview::default()
    };
    let mut region = region_with(sequencer(SequencerViewShown::Preview, Some(preview)), &mut atlas);
    let items = region.laid_out(&REGION_VIEW, &mut atlas).draw.items.clone();
    let written = items.iter().any(|shown| {
        matches!(shown, DrawItem::Text(run) if run.text == "File: shot.png" && run.colour == preview_metadata_text())
    });

    assert_eq!(polygons_of(&items, text_strip_cursor()), 1);
    assert_eq!(polygons_of(&items, text_strip_selection()), 2);
    assert!(boxes_of(&items, preview_metadata_back()) >= 1, "the box behind the lines");
    assert!(written, "the line in the theme's text colour");

    Ok(())
}
