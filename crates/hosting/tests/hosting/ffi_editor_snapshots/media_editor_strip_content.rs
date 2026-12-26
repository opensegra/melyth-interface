use crate::hosted_engine::engine_of;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::StripColorTag;
use melyth_action_values::sequencer::strip::id::StripId;
use melyth_action_values::sequencer::strip::kind::StripKind as EngineStripKind;
use melyth_action_values::sequencer::strip::retiming_key::RetimingKey;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::apply_media_editor_operator;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::media_editors::media_editor_operators::MediaEditorOperator;
use melyth_interface::media_editors::media_editor_snapshot::{
    MediaContent, SequencerChannel, SequencerStrip, ShownRegions, ShownStripKind, StripColourTag,
};
use melyth_interface::media_editors::melyth_media_editors_snapshot::media_editor_snapshot;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn with_two_strips() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    let mut editor = SequenceEditor::default();
    let mut first = Strip::new(StripId(1), EngineStripKind::Movie, 10, 1);
    let mut second = Strip::new(StripId(2), EngineStripKind::AlphaOver, 40, 3);

    first.name = "Shot".to_owned();
    first.content_length = 20;
    first.flags.selected = false;
    first.color_tag = StripColorTag::Color04;
    second.name = "Over".to_owned();
    second.content_length = 20;
    second.flags.selected = false;
    editor.strips = vec![first, second].into();
    editor.active_strip = Some(StripId(2));
    editor.channels.set_name(3, "Dialogue");
    editor.channels.set_muted(3, true);

    engine_of(&mut melyth)
        .execute(Command::SetSequenceEditor { editor: Some(Box::new(editor)) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    melyth
}

fn shown_strips(melyth: &mut MelythEngine) -> (Vec<SequencerStrip>, Vec<SequencerChannel>, bool) {
    let Some(snapshot) = media_editor_snapshot(
        &*melyth.engine.published_snapshot(),
        OtherEditor::Sequencer,
        ShownRegions::default(),
        "Layout#1",
    ) else {
        panic!("the sequencer has a snapshot")
    };

    let shows_notice = snapshot.notice.is_some();

    match snapshot.content {
        MediaContent::Sequencer { strips, channels, .. } => (strips.into_vec(), channels, shows_notice),
        other => panic!("the sequencer draws sequencer content, not {other:?}"),
    }
}

fn editor_of(melyth: &MelythEngine) -> &SequenceEditor {
    match hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.as_ref())
    {
        Some(editor) => editor,
        None => panic!("the scene keeps its sequence editor"),
    }
}

fn applied(melyth: &mut MelythEngine, operator: &MediaEditorOperator) -> bool {
    apply_media_editor_operator(melyth, operator.clone())
}

#[test]
fn the_snapshot_draws_the_scenes_strips_and_channels() {
    let mut melyth = with_two_strips();
    let (strips, channels, shows_notice) = shown_strips(&mut melyth);

    assert!(!shows_notice, "the \"Strips arrive with #159\" notice goes once the snapshot reads scene.sequence_editor");
    assert_eq!(strips.len(), 2, "both top-level strips are drawn: {strips:?}");

    let first = &strips[0];

    assert_eq!(first.id, "1");
    assert_eq!(first.name, "Shot");
    assert_eq!(first.kind, ShownStripKind::Movie);
    assert_eq!(first.colour_tag, StripColourTag::Colour04);
    assert_eq!(first.channel, 1);
    assert_eq!(
        (first.frame_start, first.frame_end),
        (10.0, 30.0),
        "the drawn range is the strip's handles, left_handle to right_handle \
         (source/melyth/sequencer/intern/strip_time.cc)"
    );
    assert!(!first.active, "the editor's active_strip is the second strip");

    let second = &strips[1];

    assert_eq!(
        second.kind,
        ShownStripKind::Effect,
        "ALPHAOVER takes TH_SEQ_EFFECT (sequencer_timeline_draw.cc:366-412)"
    );
    assert!(
        (second.hue_offset_turns - 0.16).abs() < f32::EPSILON,
        "ALPHAOVER's hue offset is 0.16 (sequencer_timeline_draw.cc:394-396)"
    );
    assert!(second.active, "the editor's active_strip is drawn active");

    assert_eq!(
        channels,
        vec![SequencerChannel { index: 3, name: "Dialogue".to_owned(), muted: true, locked: false }],
        "only the channels the editor stores differ from the default, and they carry their name, mute and lock \
         (sequencer/intern/channels.cc)"
    );
}

#[test]
fn a_strip_click_a_shift_click_and_a_background_click_each_apply_one_undoable_action() {
    let mut melyth = with_two_strips();
    let before = engine_of(&mut melyth).history.undo_history.steps_recorded();

    assert!(applied(&mut melyth, &MediaEditorOperator::SelectStrip { strip: "1".to_owned(), extend: false }));

    let selected: Vec<bool> = editor_of(&melyth).strips.iter().map(|strip| strip.flags.selected).collect();

    assert_eq!(
        selected,
        vec![true, false],
        "sequencer.select with deselect_all selects the clicked strip alone (sequencer_select.cc:1393)"
    );
    assert_eq!(engine_of(&mut melyth).history.undo_history.steps_recorded() - before, 1, "the click is one undo step");

    assert!(applied(&mut melyth, &MediaEditorOperator::SelectStrip { strip: "2".to_owned(), extend: true }));

    let extended: Vec<bool> = editor_of(&melyth).strips.iter().map(|strip| strip.flags.selected).collect();

    assert_eq!(extended, vec![true, true], "a shift-click toggles the strip without clearing the selection");

    assert!(applied(&mut melyth, &MediaEditorOperator::DeselectAllStrips));

    let cleared: Vec<bool> = editor_of(&melyth).strips.iter().map(|strip| strip.flags.selected).collect();

    assert_eq!(cleared, vec![false, false], "a background click deselects every strip (sequencer_select.cc:476)");
    assert_eq!(
        engine_of(&mut melyth).history.undo_history.steps_recorded() - before,
        3,
        "each of the three interactions is one undo step"
    );
}

#[test]
fn a_strip_drag_moves_the_selected_strips_by_frames_and_channels() {
    let mut melyth = with_two_strips();

    assert!(applied(&mut melyth, &MediaEditorOperator::SelectStrip { strip: "1".to_owned(), extend: false }));

    let before = engine_of(&mut melyth).history.undo_history.steps_recorded();

    assert!(applied(&mut melyth, &MediaEditorOperator::MoveStrips { frames: 5, channels: 1 }));

    let moved = editor_of(&melyth).strip(StripId(1)).expect("the moved strip stays").clone();
    let still = editor_of(&melyth).strip(StripId(2)).expect("the other strip stays").clone();

    assert_eq!(
        (moved.left_handle(), moved.channel),
        (15, 2),
        "transform.seq_slide translates the selected strip and sets its channel \
         (editors/transform/transform_convert_sequencer.cc:700-707)"
    );
    assert_eq!((still.left_handle(), still.channel), (40, 3), "an unselected strip does not move");
    assert_eq!(engine_of(&mut melyth).history.undo_history.steps_recorded() - before, 1, "the drag is one undo step");
}

#[test]
fn a_moved_strip_that_lands_on_another_is_shuffled_out_of_the_overlap() {
    let mut melyth = with_two_strips();

    let edited = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.clone());

    if let Some(mut editor) = edited {
        editor.strips[1].kind = EngineStripKind::Movie;
        editor.strips[1].channel = 1;
        engine_of(&mut melyth)
            .execute(Command::SetSequenceEditor { editor: Some(Box::new(editor)) }, Source::User, None)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    assert!(applied(&mut melyth, &MediaEditorOperator::SelectStrip { strip: "1".to_owned(), extend: false }));
    assert!(applied(&mut melyth, &MediaEditorOperator::MoveStrips { frames: 30, channels: 0 }));

    let moved = editor_of(&melyth).strip(StripId(1)).expect("the moved strip stays").clone();
    let landed_on = editor_of(&melyth).strip(StripId(2)).expect("the other strip stays").clone();
    let moved_range = (moved.left_handle(), moved.left_handle() + moved.content_length);
    let other_range = (landed_on.left_handle(), landed_on.left_handle() + landed_on.content_length);
    let disjoint = moved_range.1 <= other_range.0 || other_range.1 <= moved_range.0;

    assert!(
        moved.channel != landed_on.channel || disjoint,
        "transform_handle_overlap resolves the overlap the move makes by the editor's Overlap Mode, SHUFFLE by \
         default (sequencer/intern/strip_transform.cc:522-560): {moved_range:?} against {other_range:?}"
    );
}

#[test]
fn a_channel_widget_sets_the_channels_mute_and_lock() {
    let mut melyth = with_two_strips();

    assert!(applied(&mut melyth, &MediaEditorOperator::SetChannelMute { channel: 3, muted: false }));
    assert!(applied(&mut melyth, &MediaEditorOperator::SetChannelLock { channel: 1, locked: true }));

    let channels = editor_of(&melyth).channels.clone();

    assert!(!channels.is_muted(3), "the mute widget unmutes a muted channel");
    assert!(channels.is_locked(1), "the lock widget locks an unlocked channel");
}

#[test]
fn a_strip_that_shows_retiming_brings_its_keys_and_segments() {
    let mut melyth = with_two_strips();
    let mut editor = editor_of(&melyth).clone();
    let key = |strip_frame_index: f64, retiming_factor: f32, selected: bool| RetimingKey {
        strip_frame_index,
        retiming_factor,
        selected,
        ..RetimingKey::default()
    };
    let mut strips = editor.strips.into_vec();

    strips[0].flags.show_retiming = true;
    strips[0].retiming_keys = vec![key(0.0, 0.0, false), key(10.0, 0.5, true)];
    editor.strips = strips.into();

    engine_of(&mut melyth)
        .execute(Command::SetSequenceEditor { editor: Some(Box::new(editor)) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    let (shown, _, _) = shown_strips(&mut melyth);
    let retiming = shown[0].retiming.as_ref().unwrap_or_else(|| panic!("the first strip shows its retiming"));

    assert!(retiming.keys.iter().any(|key| key.frame == 20 && key.selected), "{:?}", retiming.keys);
    assert!(retiming.segments.iter().any(|segment| (segment.from, segment.to) == (10, 20) && segment.selected));
    assert_eq!(shown[1].retiming, None, "an effect that hides its keys has none");
}
