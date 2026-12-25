use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::sequencer::strip::view::{PreviewDisplayMode, SequencerViewType};
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipsEdit;
use melyth_action_values::video_editing::tracking::movie_clip::SceneActiveClipEdit;
use melyth_application::engine_connection::connect_application_engine;
use melyth_document_tools::history::execute::Source;
use melyth_interface::media_editors::media_editor_snapshot::{ShownRegions, SidebarTab};
use melyth_interface::media_editors::melyth_media_editors_sidebar::{
    clip_sidebar_tabs, clip_toolbar_tabs, sequencer_sidebar_tabs, shows_the_sequencer_picture,
};
use melyth_interface::media_editors::melyth_media_editors_snapshot::media_editor_snapshot;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn tab_titles(engine: &mut Engine, editor: OtherEditor) -> Vec<String> {
    media_editor_snapshot(&*engine.published_snapshot(), editor, ShownRegions::default(), "Layout#1")
        .map(|snapshot| snapshot.sidebar_tabs.into_iter().map(|tab| tab.title).collect())
        .unwrap_or_default()
}

fn titles_of(tabs: Vec<SidebarTab>) -> Vec<String> {
    tabs.into_iter().map(|tab| tab.title).collect()
}

fn show_the_clip(engine: &mut Engine) {
    engine
        .execute(Command::SetSceneActiveClip(SceneActiveClipEdit { clip: Some(MovieClipId(1)) }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
}

fn load_a_clip(engine: &mut Engine) {
    let mut clips = engine.document.project.movie_clips().iter().cloned().collect::<Vec<_>>();

    clips.push(MovieClip { id: MovieClipId(1), ..MovieClip::default() });
    engine
        .execute(Command::SetMovieClips(MovieClipsEdit { clips }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    show_the_clip(engine);
}

#[test]
fn the_sequencer_sidebar_lists_proxy_and_cache_with_a_timeline_and_a_sequence() {
    let without_a_sequence = titles_of(sequencer_sidebar_tabs(false, false));
    let with_a_sequence = titles_of(sequencer_sidebar_tabs(true, false));

    assert_eq!(without_a_sequence, ["Tool", "View"]);
    assert_eq!(
        with_a_sequence,
        ["Tool", "Proxy", "Cache", "View"],
        "Cache Settings and Proxy Settings have their own poll, which asks for no active strip"
    );
}

#[test]
fn the_sequencer_metadata_tab_needs_the_preview_picture() {
    let image = PreviewDisplayMode::Image;

    assert!(shows_the_sequencer_picture(SequencerViewType::Preview, image));
    assert!(shows_the_sequencer_picture(SequencerViewType::SequencerPreview, image));
    assert!(!shows_the_sequencer_picture(SequencerViewType::Sequencer, image));
    assert!(!shows_the_sequencer_picture(SequencerViewType::Preview, PreviewDisplayMode::Histogram));
    assert_eq!(titles_of(sequencer_sidebar_tabs(false, true)), ["Tool", "View", "Metadata"]);
}

#[test]
fn the_clip_sidebar_tabs_follow_the_editors_own_clip() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    assert_eq!(
        titles_of(clip_sidebar_tabs(&*engine.published_snapshot())),
        ["Footage"],
        "every clip poll reads sc.clip (scripts/startup/mel_ui/space_clip.py:308-336), so with no clip \
         assigned to the editor only Footage stands"
    );

    let mut clips = engine.document.project.movie_clips().iter().cloned().collect::<Vec<_>>();

    clips.push(MovieClip { id: MovieClipId(1), ..MovieClip::default() });
    engine
        .execute(Command::SetMovieClips(MovieClipsEdit { clips }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(
        titles_of(clip_sidebar_tabs(&*engine.published_snapshot())),
        ["Footage"],
        "a clip in the project that the editor does not show is not sc.clip, so the tabs stay hidden"
    );

    show_the_clip(&mut engine);

    assert_eq!(
        titles_of(clip_sidebar_tabs(&*engine.published_snapshot())),
        ["Track", "Stabilization", "View", "Footage"],
        "the editor's own clip brings the tracking tabs with it"
    );

    engine.view.clip_editor.mode = ClipEditorMode::Mask;

    assert_eq!(
        titles_of(clip_sidebar_tabs(&*engine.published_snapshot())),
        ["Mask", "Stabilization", "View", "Footage"],
        "CLIP_PT_stabilization derives from CLIP_PT_reconstruction_panel, whose poll is clip and view == CLIP \
         (space_clip.py:328-336) and tests no mode, so Mask mode keeps Stabilization while \
         CLIP_PT_tracking_panel (:318-326) drops the Track tab for the five CLIP_PT_mask panels' Mask tab \
         (:2063-2067)"
    );

    engine.view.clip_editor.mode = ClipEditorMode::Tracking;
    engine.view.clip_editor.view_type = ClipEditorViewType::Graph;

    assert_eq!(
        titles_of(clip_sidebar_tabs(&*engine.published_snapshot())),
        Vec::<String>::new(),
        "every one of the four polls reads sc.view, three for CLIP and CLIP_PT_footage through \
         CLIP_PT_clip_view_panel (space_clip.py:308-336), so the Graph view lists no clip tab"
    );
}

#[test]
fn the_clip_sidebar_has_a_mask_tab_only_in_mask_mode() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    load_a_clip(&mut engine);
    assert!(
        !tab_titles(&mut engine, OtherEditor::Clip).contains(&"Mask".to_owned()),
        "Tracking mode does not show the Mask tab"
    );

    engine.view.clip_editor.mode = ClipEditorMode::Mask;

    assert!(
        tab_titles(&mut engine, OtherEditor::Clip).contains(&"Mask".to_owned()),
        "the five CLIP_PT_mask panels (space_clip.py:2063-2067) are in Melyth's inventory, so Mask mode shows \
         their tab"
    );

    engine.view.clip_editor.mode = ClipEditorMode::Tracking;

    assert!(
        !tab_titles(&mut engine, OtherEditor::Clip).contains(&"Mask".to_owned()),
        "the mask panels poll the Mask mode, so Tracking mode hides the tab"
    );
}

#[test]
fn the_clip_toolbar_tabs_follow_the_mode_and_the_editors_own_clip() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::new();

    assert_eq!(
        titles_of(clip_toolbar_tabs(&*engine.published_snapshot())),
        ["Annotation"],
        "without a clip only the annotation panel, which has no poll, stands"
    );

    let clips = vec![MovieClip { id: MovieClipId(1), ..MovieClip::default() }];

    engine
        .execute(Command::SetMovieClips(MovieClipsEdit { clips }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    show_the_clip(&mut engine);

    assert_eq!(titles_of(clip_toolbar_tabs(&*engine.published_snapshot())), ["Track", "Solve", "Annotation"]);

    engine.view.clip_editor.mode = ClipEditorMode::Mask;

    assert_eq!(
        titles_of(clip_toolbar_tabs(&*engine.published_snapshot())),
        ["Annotation"],
        "MASK_PT_tools asks for a mask, and none is shown"
    );

    engine.view.clip_editor.view_type = ClipEditorViewType::Graph;

    assert_eq!(titles_of(clip_toolbar_tabs(&*engine.published_snapshot())), Vec::<String>::new());
}
