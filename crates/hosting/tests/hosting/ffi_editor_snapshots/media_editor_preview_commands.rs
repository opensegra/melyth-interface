use crate::hosted_engine::engine_of;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sequencer::strip::Strip;
use melyth_action_values::sequencer::strip::effect::EffectSettings;
use melyth_action_values::sequencer::strip::effect::TextSettings;
use melyth_action_values::sequencer::strip::id::StripId;
use melyth_action_values::sequencer::strip::kind::StripKind;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::sequencer::strip::view::OverlayFrameType;
use melyth_action_values::sequencer::strip::view::PreviewChannels;
use melyth_action_values::sequencer::strip::view::PreviewDisplayMode;
use melyth_action_values::sequencer::strip::view::ProxyRenderSize;
use melyth_action_values::sequencer::strip::view::SequencerViewSettings;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_editor_snapshots::melyth_media_editors_snapshot::apply_media_editor_action;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::media_editors::media_editor_snapshot::ShownRegions;
use melyth_interface::media_editors::media_header_rows::header_rows;
use melyth_interface::media_editors::melyth_media_editors_snapshot::media_editor_snapshot;
use melyth_interface::media_editors::melyth_media_editors_snapshot::parse_sequencer_preview_action;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn with_a_sequencer() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    engine_of(&mut melyth)
        .execute(Command::SetSequenceEditor { editor: Some(Box::new(SequenceEditor::default())) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    melyth
}

fn with_a_text_strip() -> MelythEngine {
    let mut melyth = with_a_sequencer();
    let mut strip = Strip::new(StripId(1), StripKind::Text, 1, 1);
    let text = TextSettings { text: "Hello".to_owned(), location: [0.5, 0.5], ..TextSettings::default() };

    strip.name = "Title".to_owned();
    strip.content_length = 25;
    strip.effect = EffectSettings::Text(Box::new(text));

    let edited = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.clone());

    if let Some(mut editor) = edited {
        editor.strips = vec![strip].into();
        editor.active_strip = Some(StripId(1));
        engine_of(&mut melyth)
            .execute(Command::SetSequenceEditor { editor: Some(Box::new(editor)) }, Source::User, None)
            .unwrap_or_else(|error| panic!("{error}"));
    }

    melyth
}

fn view_of(melyth: &MelythEngine) -> SequencerViewSettings {
    match hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.as_ref())
    {
        Some(editor) => editor.view,
        None => panic!("the scene keeps its sequence editor"),
    }
}

fn header_menus(melyth: &mut MelythEngine) -> Vec<String> {
    let Some(snapshot) =
        media_editor_snapshot(&*melyth.engine.published_snapshot(), OtherEditor::Sequencer, ShownRegions::default())
    else {
        panic!("the sequencer has a snapshot")
    };

    menu_titles_of(&header_rows(&snapshot, true))
}

fn menu_titles_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation: PressedOperation::Menu { .. }, label, .. } => vec![label.clone()],
            other => menu_titles_of(other.child_rows()),
        })
        .collect()
}

fn applied_preview_id(melyth: &mut MelythEngine, id: &str) -> bool {
    let Some(action) = parse_sequencer_preview_action(id) else { return false };

    apply_media_editor_action(melyth, action)
}

#[test]
fn the_view_type_picker_applies_one_action_and_changes_the_header_menus() {
    let mut melyth = with_a_sequencer();

    assert_eq!(
        header_menus(&mut melyth),
        vec!["View", "Select", "Marker", "Add", "Strip", "Image"],
        "the Sequencer view draws Marker, Add and Image (space_sequencer.py:150-171)"
    );

    assert!(
        applied_preview_id(&mut melyth, "sequencer.view_properties:view_type=PREVIEW"),
        "the picker's command runs"
    );
    assert_eq!(view_of(&melyth).view_type, SequencerViewType::Preview);
    assert_eq!(
        header_menus(&mut melyth),
        vec!["View", "Select", "Strip", "Image"],
        "the Preview view draws neither Marker nor Add, because it edits no strip timeline"
    );

    assert!(applied_preview_id(&mut melyth, "sequencer.view_properties:view_type=SEQUENCER_PREVIEW"));
    assert_eq!(
        header_menus(&mut melyth),
        vec!["View", "Select", "Marker", "Add", "Strip"],
        "and Sequencer & Preview draws no Image menu (space_sequencer.py:169-170)"
    );
}

#[test]
fn the_view_settings_rows_each_write_through_their_action() {
    let mut melyth = with_a_sequencer();

    for (command, check) in [
        ("sequencer.view_properties:display_mode=HISTOGRAM", "display mode"),
        ("sequencer.view_properties:proxy_render_size=PROXY_50", "proxy render size"),
        ("sequencer.view_properties:uses_proxies=true", "use proxies"),
        ("sequencer.view_properties:displayed_channel=4", "channel"),
        ("sequencer.view_properties:overexposed_percent=80", "show overexposed"),
        ("sequencer.view_properties:preview_channels=COLOR", "preview channels"),
        ("sequencer.view_properties:overlay_frame_type=CURRENT", "frame overlay type"),
        ("sequencer.view_properties:shows_markers=false", "show markers"),
        ("sequencer.preview_overlay_properties:shows_safe_margins=true", "safe areas"),
        ("sequencer.preview_overlay_properties:shows_thirds=true", "composition guides"),
        ("sequencer.view_ghost_border:0.1:0.2:0.8:0.9", "set overlay region"),
    ] {
        assert!(applied_preview_id(&mut melyth, command), "{check} runs its action, from {command}");
    }

    let view = view_of(&melyth);

    assert_eq!(view.display_mode, PreviewDisplayMode::Histogram);
    assert_eq!(view.proxy_render_size, ProxyRenderSize::Proxy50);
    assert!(view.uses_proxies);
    assert_eq!(view.displayed_channel, 4);
    assert_eq!(view.overexposed_percent, 80);
    assert_eq!(view.preview_channels, PreviewChannels::Color);
    assert_eq!(view.overlay_frame_type, OverlayFrameType::Current);
    assert!(!view.shows_markers);
    assert!(view.preview_overlay.shows_safe_margins);
    assert!(view.preview_overlay.composition_guides.shows_thirds);

    let rect = match hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.as_ref())
    {
        Some(editor) => editor.overlay_frame_rect,
        None => panic!("the scene keeps its sequence editor"),
    };

    assert_eq!(rect, [0.1, 0.2, 0.8, 0.9], "Set Overlay Region writes the frame's 0 to 1 shares");
}

#[test]
fn an_unknown_view_setting_or_value_runs_nothing() {
    let mut melyth = with_a_sequencer();

    assert!(
        !applied_preview_id(&mut melyth, "sequencer.view_properties:display_mode=SPECTROGRAM"),
        "a value the reference has no identifier for is refused, not applied as a default"
    );
    assert!(!applied_preview_id(&mut melyth, "sequencer.view_properties:show_everything=true"));
    assert!(!applied_preview_id(&mut melyth, "sequencer.view_properties"));
    assert_eq!(view_of(&melyth).display_mode, PreviewDisplayMode::Image, "and the display mode is untouched");
}

#[test]
fn each_view_setting_is_one_undo_step() {
    let mut melyth = with_a_sequencer();
    let before = engine_of(&mut melyth).history.undo_history.steps_recorded();

    assert!(applied_preview_id(&mut melyth, "sequencer.view_properties:display_mode=WAVEFORM"));
    assert!(applied_preview_id(&mut melyth, "sequencer.view_properties:displayed_channel=2"));

    assert_eq!(
        engine_of(&mut melyth).history.undo_history.steps_recorded() - before,
        2,
        "two rows written, two undo steps recorded"
    );
}

#[test]
fn clicking_in_the_preview_puts_the_text_cursor_at_the_nearest_character() {
    let mut melyth = with_a_text_strip();

    assert!(
        applied_preview_id(&mut melyth, "sequencer.text_cursor_set:0.0:0.0"),
        "a click at the frame's corner reaches Set Cursor"
    );

    let cursor_at_start = text_cursor_of(&melyth);

    assert!(applied_preview_id(&mut melyth, "sequencer.text_cursor_set:1.0:1.0"));

    let cursor_at_end = text_cursor_of(&melyth);

    assert_ne!(
        cursor_at_start, cursor_at_end,
        "the cursor follows the clicked point, as find_closest_cursor_offset does \
         (editors/space_sequencer/sequencer_text_edit.cc:843-860)"
    );
    assert!(cursor_at_end <= "Hello".len(), "and never leaves the text");
}

fn text_cursor_of(melyth: &MelythEngine) -> usize {
    let editor = match hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .active_scene()
        .and_then(|scene| scene.sequence_editor.as_ref())
    {
        Some(editor) => editor,
        None => panic!("the scene keeps its sequence editor"),
    };
    let Some(text) = editor.active().and_then(|strip| strip.effect.text()) else {
        panic!("the active strip is a text strip")
    };

    text.cursor_offset
}
