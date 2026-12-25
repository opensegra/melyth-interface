use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sequencer::strip::sequence_editor::SequenceEditor;
use melyth_action_values::video_editing::clip_editor_kinds::ClipEditorMode;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipsEdit;
use melyth_action_values::video_editing::tracking::movie_clip::SceneActiveClipEdit;
use melyth_application::engine_connection::connect_application_engine;
use melyth_document_tools::history::execute::Source;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::media_editors::media_editor_snapshot::ShownRegions;
use melyth_interface::media_editors::media_header_rows::header_rows;
use melyth_interface::media_editors::melyth_media_editors_snapshot::media_editor_snapshot;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn menu_titles(engine: &mut Engine, editor: OtherEditor) -> Vec<String> {
    media_editor_snapshot(&*engine.published_snapshot(), editor, ShownRegions::default(), "Layout#1")
        .map(|snapshot| menu_titles_of(&header_rows(&snapshot, true)))
        .unwrap_or_default()
}

fn menu_titles_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation: PressedOperation::Menu { .. }, label, .. } => vec![label.clone()],
            other => menu_titles_of(other.child_rows()),
        })
        .collect()
}

fn load_a_clip(engine: &mut Engine) {
    let mut clips = engine.document.project.movie_clips().iter().cloned().collect::<Vec<_>>();

    clips.push(MovieClip { id: MovieClipId(1), ..MovieClip::default() });
    engine
        .execute(Command::SetMovieClips(MovieClipsEdit { clips }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine
        .execute(Command::SetSceneActiveClip(SceneActiveClipEdit { clip: Some(MovieClipId(1)) }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn the_sequencers_add_menu_waits_for_a_sequencer_scene() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    assert_eq!(
        menu_titles(&mut engine, OtherEditor::Sequencer),
        ["View", "Select", "Strip", "Image"],
        "SEQUENCER_MT_editor_menus draws Marker and Add only inside `if has_sequencer and \
         context.sequencer_scene` (scripts/startup/mel_ui/space_sequencer.py:150-171), and a scene with no \
         sequence editor is no sequencer scene"
    );

    engine
        .execute(Command::SetSequenceEditor { editor: Some(Box::new(SequenceEditor::default())) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        menu_titles(&mut engine, OtherEditor::Sequencer),
        ["View", "Select", "Marker", "Add", "Strip", "Image"],
        "a sequencer scene brings Marker, which show_markers defaults on, and Add \
         (space_sequencer.py:162-166)"
    );
}

#[test]
fn the_clip_editors_menus_follow_its_clip_and_its_mode() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    assert_eq!(
        menu_titles(&mut engine, OtherEditor::Clip),
        ["View", "Clip"],
        "with no clip CLIP_MT_tracking_editor_menus draws View and Clip only \
         (scripts/startup/mel_ui/space_clip.py:273-284)"
    );

    load_a_clip(&mut engine);

    assert_eq!(
        menu_titles(&mut engine, OtherEditor::Clip),
        ["View", "Select", "Clip", "Track", "Reconstruction"],
        "with a clip in Tracking mode the reference draws Select, Clip, Track and Reconstruction \
         (space_clip.py:275-282)"
    );

    engine.view.clip_editor.mode = ClipEditorMode::Mask;

    assert_eq!(
        menu_titles(&mut engine, OtherEditor::Clip),
        ["View", "Select", "Clip", "Add", "Mask"],
        "with a clip, CLIP_MT_masking_editor_menus draws View, MASK_MT_select, Clip, MASK_MT_add and \
         MASK_MT_mask (space_clip.py:287-306), never the tracking menus"
    );
}
