use crate::hosted_engine::engine_of;
use glam::Vec2;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::tracking::tracker::marker::TrackingMarker;
use melyth_action_values::tracking::tracker::track::TrackingTrack;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipsEdit;
use melyth_action_values::video_editing::tracking::movie_clip::SceneActiveClipEdit;
use melyth_action_values::video_editing::tracking::tracker_movie_clip_plane_track::PlaneMarker;
use melyth_action_values::video_editing::tracking::tracker_movie_clip_plane_track::PlaneTrack;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::hosted_project_of;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::media_editors::clip_canvas_snapshot::ClipCanvas;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, ShownRegions};
use melyth_interface::media_editors::melyth_media_editors_snapshot::media_editor_snapshot;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

fn tracked_marker(frame: i32, position: Vec2, tracked: bool) -> TrackingMarker {
    TrackingMarker { tracked, ..TrackingMarker::with_sizes(frame, position, Vec2::splat(0.05), Vec2::splat(0.1)) }
}

fn with_a_tracked_clip() -> MelythEngine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    let mut clip = MovieClip { id: MovieClipId(1), size: [1920, 1080], frame_duration: 50, ..MovieClip::default() };
    let mut track = TrackingTrack { name: "Track".to_owned(), ..TrackingTrack::default() };
    let hidden = TrackingTrack { name: "Hidden".to_owned(), hidden: true, ..TrackingTrack::default() };
    let plane_track = PlaneTrack {
        name: "Plane".to_owned(),
        markers: vec![PlaneMarker {
            frame: 1,
            corners: [Vec2::new(0.1, 0.1), Vec2::new(0.4, 0.1), Vec2::new(0.4, 0.5), Vec2::new(0.1, 0.5)],
            disabled: false,
            tracked: false,
        }],
        ..PlaneTrack::default()
    };

    track.selected = true;
    track.markers = vec![
        tracked_marker(1, Vec2::new(0.30, 0.50), false),
        tracked_marker(2, Vec2::new(0.32, 0.52), true),
        tracked_marker(3, Vec2::new(0.34, 0.54), true),
    ];

    if let Some(object) = clip.tracking.active_object_mut() {
        object.tracks = vec![track, hidden];
        object.plane_tracks = vec![plane_track];
        object.active_track = Some(0);
    }

    let mut clips = hosted_project_of(melyth.engine.as_ref())
        .expect("the host holds an engine")
        .movie_clips()
        .iter()
        .cloned()
        .collect::<Vec<_>>();

    clips.push(clip);
    engine_of(&mut melyth)
        .execute(Command::SetMovieClips(MovieClipsEdit { clips }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine_of(&mut melyth)
        .execute(Command::SetSceneActiveClip(SceneActiveClipEdit { clip: Some(MovieClipId(1)) }), Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine_of(&mut melyth)
        .execute(Command::SetFrame { frame: 2, subframe: 0.0 }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));

    melyth
}

fn shown_canvas(melyth: &mut MelythEngine) -> Option<ClipCanvas> {
    let Some(snapshot) = media_editor_snapshot(
        &*melyth.engine.published_snapshot(),
        OtherEditor::Clip,
        ShownRegions::default(),
        "Layout#1",
    ) else {
        panic!("the clip editor has a snapshot")
    };

    match snapshot.content {
        MediaContent::Clip { clip } => clip,
        other => panic!("the clip editor draws clip content, not {other:?}"),
    }
}

#[test]
fn the_clip_canvas_carries_the_editors_clip_its_markers_and_its_plane_tracks() {
    let mut melyth = with_a_tracked_clip();
    let canvas = shown_canvas(&mut melyth).expect("the editor's clip is drawn");

    assert_eq!(canvas.name, "Clip");
    assert_eq!(
        (canvas.width_pixels, canvas.height_pixels),
        (1920, 1080),
        "clip_draw_main draws the tracks whenever the clip has a width and a height, decoded or not \
         (editors/space_clip/clip_draw.cc:1984-1991)"
    );
    assert_eq!(
        canvas.tracks.len(),
        1,
        "a hidden track draws nothing (ED_space_clip_marker_is_visible, editors/space_clip/clip_intern.hh:266-284)"
    );

    let track = &canvas.tracks[0];
    let marker = track.marker.expect("the track has a marker at the current frame");

    assert!(track.active, "the object's active_track is drawn active");
    assert_eq!(
        marker.position,
        [0.32, 0.52],
        "BKE_tracking_marker_get takes the marker at or before the frame (clip_draw.cc:1578)"
    );
    assert!(
        marker.pattern_corners.iter().any(|corner| corner[0] != 0.0),
        "the pattern corners are drawn relative to the marker (clip_draw.cc:844-867): {marker:?}"
    );
    assert_eq!(
        track.path.len(),
        3,
        "track_to_path_segment walks the contiguous exact markers either side of the frame \
         (clip_draw.cc:416-445)"
    );
    assert_eq!(track.path_current_index, 1, "the path's centre point is the current frame's marker");
    assert!(
        track.path[0].keyframed && !track.path[1].keyframed,
        "a marker that was not tracked is a keyframe point (clip_draw.cc:408-414): {:?}",
        track.path
    );
    assert_eq!(canvas.plane_tracks.len(), 1, "the plane track's marker corners are drawn (clip_draw.cc:1458-1473)");
    assert_eq!(canvas.plane_tracks[0].corners[2], [0.4, 0.5]);
    assert!(
        canvas.cursor.is_none(),
        "the 2D cursor draws in Mask mode or with the pivot point at the cursor \
         (editors/space_clip/space_clip.cc:750-752)"
    );
}

#[test]
fn the_2d_cursor_draws_in_mask_mode() {
    let mut melyth = with_a_tracked_clip();

    engine_of(&mut melyth).view.clip_editor.mode = ClipEditorMode::Mask;
    engine_of(&mut melyth).view.clip_editor.cursor = Vec2::new(0.25, 0.75);

    let canvas = shown_canvas(&mut melyth).expect("the editor's clip is drawn");

    assert_eq!(canvas.cursor, Some([0.25, 0.75]), "show_cursor |= sc->mode == SC_MODE_MASKEDIT (space_clip.cc:750)");
}

#[test]
fn the_graph_and_dope_sheet_views_draw_their_own_curves_and_no_clip_picture() {
    for view in [ClipEditorViewType::Graph, ClipEditorViewType::DopeSheet] {
        let mut melyth = with_a_tracked_clip();

        engine_of(&mut melyth).view.clip_editor.view_type = view;

        let canvas = shown_canvas(&mut melyth).expect("the editor's clip is drawn");

        assert_eq!(canvas.picture, None, "the clip picture is drawn only in the CLIP view (space_clip.cc:652, :1067)");
        assert!(
            !canvas.graph.curves.is_empty() || !canvas.dopesheet.channels.is_empty(),
            "the view the editor shows carries its own curves, not the clip's picture"
        );
    }
}

#[test]
fn a_clip_whose_footage_will_not_decode_says_so_and_still_draws_its_tracks() {
    let mut melyth = with_a_tracked_clip();
    let snapshot = media_editor_snapshot(
        &*melyth.engine.published_snapshot(),
        OtherEditor::Clip,
        ShownRegions::default(),
        "Layout#1",
    )
    .expect("the clip editor has a snapshot");
    let notice = snapshot.notice.clone().expect("a clip with no readable file says why");

    assert_eq!(notice.title.as_deref(), Some("Clip"));
    assert!(!notice.body.is_empty(), "the notice carries the typed error's own sentence");

    let MediaContent::Clip { clip: Some(canvas) } = snapshot.content else { panic!("the clip is still drawn") };

    assert!(!canvas.has_pixels(), "no frame decoded, so there is no picture to draw");
    assert_eq!(canvas.tracks.len(), 1, "the markers draw over the empty frame all the same");
}
