use crate::hosted_engine::engine_of;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::id::StripId;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::sequencer::strip::view::PreviewDisplayMode;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_action_values::video_editing::clip_editor_kinds::ClipEditorViewType;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::apply_media_editor_operator;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::melyth_media_editors_preview_content::{
    preview_content_of, sequencer_preview_pixels,
};
use melyth_interface::media_editors::melyth_media_editors_snapshot::{preview_region_shown, sequencer_view_type_of};
use melyth_interface::media_editors::sequencer_preview_snapshot::PreviewDisplayShown;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn with_a_colour_strip(view_type: SequencerViewType, display_mode: PreviewDisplayMode) -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    let mut editor = SequenceEditor::default();
    let mut strip = Strip::new(StripId(1), StripKind::Color, 1, 1);

    strip.content_length = 10;
    editor.strips = vec![strip].into();
    editor.active_strip = Some(StripId(1));
    editor.view.view_type = view_type;
    editor.view.display_mode = display_mode;

    engine_of(&mut melyth)
        .execute(Command::SetSequenceEditor { editor: Some(Box::new(editor)) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    melyth
}

#[test]
fn the_preview_carries_the_rendered_frame_and_its_pixels() {
    let mut melyth = with_a_colour_strip(SequencerViewType::SequencerPreview, PreviewDisplayMode::Image);
    let content =
        preview_content_of(&*melyth.engine.published_snapshot()).unwrap_or_else(|| panic!("no preview content"));

    assert_eq!(content.shown.display_mode, PreviewDisplayShown::Image);
    assert!(content.shown.frame_width_pixels > 0 && content.shown.frame_height_pixels > 0);
    assert!(content.shown.picture.is_some(), "the preview carried no rendered frame");

    let pictures = sequencer_preview_pixels(&*melyth.engine.published_snapshot());
    let frame = pictures.first().unwrap_or_else(|| panic!("no uploaded preview pixels"));

    assert_eq!(frame.rgba.len() as u32, frame.width_pixels * frame.height_pixels * 4);
    assert!(frame.rgba.iter().any(|byte| *byte > 0), "the preview's pixels were all empty");
}

#[test]
fn a_scope_display_carries_its_graticule_and_no_image_mode() {
    let mut melyth = with_a_colour_strip(SequencerViewType::Preview, PreviewDisplayMode::VectorScope);
    let content =
        preview_content_of(&*melyth.engine.published_snapshot()).unwrap_or_else(|| panic!("no preview content"));

    assert_eq!(content.shown.display_mode, PreviewDisplayShown::VectorScope);
    assert!(content.shown.display_mode.is_a_scope());
    assert!(!content.shown.graticule.is_empty(), "the vectorscope drew no graticule");
}

#[test]
fn the_timeline_alone_carries_no_preview() {
    let mut melyth = with_a_colour_strip(SequencerViewType::Sequencer, PreviewDisplayMode::Image);

    assert!(preview_content_of(&*melyth.engine.published_snapshot()).is_none());
    assert!(sequencer_preview_pixels(&*melyth.engine.published_snapshot()).is_empty());
}

#[test]
fn choosing_each_sequencer_view_publishes_its_mode_and_preview_state() {
    let mut melyth = with_a_colour_strip(SequencerViewType::Sequencer, PreviewDisplayMode::Image);
    let cases = [
        (SequencerViewType::Preview, true),
        (SequencerViewType::SequencerPreview, true),
        (SequencerViewType::Sequencer, false),
    ];

    for (view_type, shows_preview) in cases {
        assert!(apply_media_editor_operator(&mut melyth, MediaEditorOperator::SetViewType { view_type }));

        let snapshot = melyth.engine.published_snapshot();

        assert_eq!(sequencer_view_type_of(&*snapshot), view_type);
        assert_eq!(preview_content_of(&*snapshot).is_some(), shows_preview);
    }
}

#[test]
fn changing_the_sequencer_view_type_shows_and_hides_the_preview_frame() {
    let mut melyth = with_a_colour_strip(SequencerViewType::Sequencer, PreviewDisplayMode::Image);

    assert!(!preview_region_shown(&*melyth.engine.published_snapshot(), OtherEditor::Sequencer));

    for (view_type, shown) in [
        (SequencerViewType::Preview, true),
        (SequencerViewType::SequencerPreview, true),
        (SequencerViewType::Sequencer, false),
    ] {
        assert!(apply_media_editor_operator(&mut melyth, MediaEditorOperator::SetViewType { view_type }));
        assert_eq!(preview_region_shown(&*melyth.engine.published_snapshot(), OtherEditor::Sequencer), shown);
    }
}

#[test]
fn changing_the_clip_view_type_shows_the_preview_frame_for_graph_and_dope_sheet_only() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    for (view_type, shown) in [
        (ClipEditorViewType::Clip, false),
        (ClipEditorViewType::Graph, true),
        (ClipEditorViewType::DopeSheet, true),
        (ClipEditorViewType::Clip, false),
    ] {
        engine_of(&mut melyth).view.clip_editor.view_type = view_type;

        assert_eq!(preview_region_shown(&*melyth.engine.published_snapshot(), OtherEditor::Clip), shown);
    }
}
