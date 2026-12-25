use crate::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipCoverage, ClipCoverageBand, ClipDopesheetCanvas, ClipDopesheetChannel, ClipDopesheetDisplayShown,
    ClipDopesheetStrip, ClipEditorView, ClipGraphCanvas, ClipGraphCurve, ClipGraphCurveKind, ClipGraphDisplayShown,
    ClipGraphKnot, ClipMarker, ClipMarkerDisplayShown, ClipPathPoint, ClipPlaneTrack, ClipTrack,
};
use crate::media_editors::media_editor_snapshot::ContentNotice;
use melyth_action_values::tracking::tracker::DopesheetSort;
use melyth_action_values::tracking::tracker::marker::TrackingMarker;
use melyth_action_values::tracking::tracker::track::TrackingTrack;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;
use melyth_interface_draw::draw_list::PictureId;
use melyth_operators::clip_graph_evaluation::{clip_dopesheet_layout, clip_graph_content, clip_solve_error_pixels};
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::{EngineSnapshot, ShownClipFrame};
use melyth_video_editing_core::tracking_tracker_core::clip_editor_state::ClipMarkerDisplay;
use melyth_video_editing_core::tracking_tracker_core::clip_graph_display::{ClipGraphDisplay, ClipGraphValueSource};
use melyth_video_editing_core::tracking_tracker_core::dopesheet_channels::Coverage;

const PICTURE_SEED: u64 = 0xcbf2_9ce4_8422_2325;
const PICTURE_PRIME: u64 = 0x100_0000_01b3;

pub struct ClipPicturePixels {
    pub picture: PictureId,
    pub revision: u64,
    pub rgba: Vec<u8>,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

fn picture_id_of(clip: MovieClipId, clip_frame: i32) -> PictureId {
    let mixed = (PICTURE_SEED ^ clip.0).wrapping_mul(PICTURE_PRIME);

    PictureId((mixed ^ (clip_frame as i64 as u64)).wrapping_mul(PICTURE_PRIME))
}

pub fn editors_clip(engine: &EngineSnapshot) -> Option<&MovieClip> {
    let wanted = engine.project().active_scene()?.active_clip?;

    engine.project().movie_clips().by_id(wanted)
}

fn current_clip_frame(engine: &EngineSnapshot, clip: &MovieClip) -> i32 {
    let scene_frame = engine
        .project()
        .scenes()
        .get(engine.project().active_scene_index())
        .map_or(1.0, |scene| scene.timing.frame())
        .round() as i32;

    clip.clip_frame_from_scene_frame(scene_frame)
}

fn shown_display(display: &ClipMarkerDisplay) -> ClipMarkerDisplayShown {
    ClipMarkerDisplayShown {
        show_marker_pattern: display.show_marker_pattern,
        show_marker_search: display.show_marker_search,
        show_track_path: display.show_track_path,
        show_tiny_markers: display.show_tiny_markers,
        show_names: display.show_names,
    }
}

fn is_marker_visible(track: &TrackingTrack, marker: &TrackingMarker, hide_disabled: bool, active: bool) -> bool {
    if track.hidden {
        return false;
    }
    if !marker.disabled || !hide_disabled {
        return true;
    }

    active
}

fn drawn_marker(track: &TrackingTrack, marker: &TrackingMarker) -> ClipMarker {
    let corners = marker.pattern_corners.map(|corner| [corner.x, corner.y]);

    ClipMarker {
        position: [marker.position.x, marker.position.y],
        offset_position: [marker.position.x + track.offset.x, marker.position.y + track.offset.y],
        pattern_corners: corners,
        search_min: [marker.search_min.x, marker.search_min.y],
        search_max: [marker.search_max.x, marker.search_max.y],
        disabled: marker.disabled,
    }
}

fn path_segment(track: &TrackingTrack, clip_frame: i32, step: i32, length: i32) -> Vec<ClipPathPoint> {
    let mut walked = Vec::new();
    let mut frame = clip_frame;

    for _ in 0..length.max(0) {
        let Some(marker) = track.exact_marker(frame) else { break };
        if marker.disabled {
            break;
        }

        walked.push(ClipPathPoint {
            position: [marker.position.x + track.offset.x, marker.position.y + track.offset.y],
            keyframed: !marker.tracked,
        });
        frame += step;
    }

    walked
}

fn drawn_path(track: &TrackingTrack, clip_frame: i32, length: i32) -> (Vec<ClipPathPoint>, usize) {
    let mut before = path_segment(track, clip_frame, -1, length);

    before.reverse();

    let after = path_segment(track, clip_frame, 1, length);
    if before.is_empty() && after.is_empty() {
        return (Vec::new(), 0);
    }

    let current = before.len().saturating_sub(1);
    let mut walked = before;

    walked.extend(after.into_iter().skip(1));

    (walked, current)
}

fn drawn_track(
    track: &TrackingTrack,
    marker: Option<&TrackingMarker>,
    active: bool,
    clip_frame: i32,
    display: &ClipMarkerDisplay,
) -> ClipTrack {
    let (path, path_current_index) = drawn_path(track, clip_frame, display.path_length_frames);

    ClipTrack {
        name: track.name.clone(),
        marker: marker.map(|marker| drawn_marker(track, marker)),
        path,
        path_current_index,
        selected: track.is_selected(),
        active,
        locked: track.locked,
        custom_colour: track.use_custom_color.then_some(track.color),
    }
}

fn drawn_tracks(object: &TrackingObject, clip_frame: i32, display: &ClipMarkerDisplay) -> Vec<ClipTrack> {
    object
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, track)| !track.hidden)
        .filter_map(|(index, track)| {
            let active = object.active_track == Some(index);
            let marker = track.marker(clip_frame);
            let shown = marker.is_some_and(|marker| is_marker_visible(track, marker, display.hide_disabled, active));

            shown.then(|| drawn_track(track, marker, active, clip_frame, display))
        })
        .collect()
}

fn drawn_plane_tracks(object: &TrackingObject, clip_frame: i32) -> Vec<ClipPlaneTrack> {
    object
        .plane_tracks
        .iter()
        .enumerate()
        .filter(|(_, plane_track)| !plane_track.hidden)
        .filter_map(|(index, plane_track)| {
            let marker = plane_track.marker(clip_frame)?;

            Some(ClipPlaneTrack {
                name: plane_track.name.clone(),
                corners: marker.corners.map(|corner| [corner.x, corner.y]),
                selected: plane_track.selected,
                active: object.active_plane_track == Some(index),
            })
        })
        .collect()
}

fn display_byte(channel: f32) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn published_clip_frame<'snapshot>(
    engine: &'snapshot EngineSnapshot,
    clip: &MovieClip,
    clip_frame: i32,
) -> Option<&'snapshot ShownClipFrame> {
    engine
        .evaluated_views
        .shown_clip_frame
        .as_ref()
        .filter(|shown| shown.clip == clip.id && shown.clip_frame == clip_frame)
}

pub fn clip_picture_pixels(engine: &EngineSnapshot) -> Option<ClipPicturePixels> {
    let clip = editors_clip(engine)?;
    let shown_clip_frame = current_clip_frame(engine, clip);
    let loaded = published_clip_frame(engine, clip, shown_clip_frame)?.decoded.as_ref().ok()?;
    let picture = picture_id_of(clip.id, shown_clip_frame);
    let row_values = loaded.width.max(1) * 4;
    let rgba = loaded.rgba.chunks_exact(row_values).rev().flatten().copied().map(display_byte).collect();

    Some(ClipPicturePixels {
        picture,
        revision: picture.0,
        rgba,
        width_pixels: loaded.width as u32,
        height_pixels: loaded.height as u32,
    })
}

pub fn shown_view(view_type: ClipEditorViewType) -> ClipEditorView {
    match view_type {
        ClipEditorViewType::Clip => ClipEditorView::Clip,
        ClipEditorViewType::Graph => ClipEditorView::Graph,
        ClipEditorViewType::DopeSheet => ClipEditorView::DopeSheet,
    }
}

fn shown_graph_display(display: &ClipGraphDisplay) -> ClipGraphDisplayShown {
    ClipGraphDisplayShown {
        show_tracks_motion: display.show_tracks_motion,
        show_tracks_error: display.show_tracks_error,
        show_frames: display.show_frames,
        show_only_selected: display.show_only_selected,
        show_hidden: display.show_hidden,
    }
}

fn shown_curve_kind(source: ClipGraphValueSource) -> ClipGraphCurveKind {
    match source {
        ClipGraphValueSource::SpeedX => ClipGraphCurveKind::SpeedX,
        ClipGraphValueSource::SpeedY => ClipGraphCurveKind::SpeedY,
        ClipGraphValueSource::ReprojectionError => ClipGraphCurveKind::ReprojectionError,
    }
}

fn drawn_graph(engine: &EngineSnapshot) -> ClipGraphCanvas {
    let Some(content) = clip_graph_content(engine, None) else { return ClipGraphCanvas::default() };

    let graph_view = engine.view().clip_editor.graph_view;
    let mut curves: Vec<ClipGraphCurve> = content
        .segments
        .iter()
        .map(|segment| ClipGraphCurve {
            track_name: segment.track_name.clone(),
            kind: shown_curve_kind(segment.source),
            active: segment.active,
            knots: segment
                .knots
                .iter()
                .map(|knot| ClipGraphKnot {
                    frame: knot.scene_frame as f32,
                    value: knot.value,
                    selected: knot.selected,
                })
                .collect(),
        })
        .collect();

    curves.extend(content.frame_error_segments.iter().map(|segment| {
        ClipGraphCurve {
            track_name: String::new(),
            kind: ClipGraphCurveKind::FrameError,
            active: false,
            knots: segment
                .knots
                .iter()
                .map(|knot| ClipGraphKnot {
                    frame: knot.scene_frame as f32,
                    value: knot.value,
                    selected: knot.selected,
                })
                .collect(),
        }
    }));

    ClipGraphCanvas {
        curves,
        frame_range: [graph_view.frame_min, graph_view.frame_max],
        value_range: [graph_view.value_min, graph_view.value_max],
        shows_knots: engine.view().clip_editor.graph_display.show_tracks_motion,
    }
}

fn shown_sort_method(sort_method: DopesheetSort) -> &'static str {
    match sort_method {
        DopesheetSort::Name => "NAME",
        DopesheetSort::Longest => "LONGEST",
        DopesheetSort::Total => "TOTAL",
        DopesheetSort::AverageError => "AVERAGE_ERROR",
        DopesheetSort::Start => "START",
        DopesheetSort::End => "END",
    }
}

fn drawn_dopesheet(engine: &EngineSnapshot, clip: &MovieClip) -> ClipDopesheetCanvas {
    let settings = &clip.tracking.dopesheet;
    let display = ClipDopesheetDisplayShown {
        sort_method: shown_sort_method(settings.sort_method),
        use_invert_sort: settings.use_invert_sort,
        show_only_selected: settings.show_only_selected,
        show_hidden: settings.show_hidden,
    };
    let Some(layout) = clip_dopesheet_layout(engine, None) else {
        return ClipDopesheetCanvas { display, ..ClipDopesheetCanvas::default() };
    };

    let frames = engine.view().clip_editor.dopesheet_frames;
    let channels = layout
        .rows
        .iter()
        .map(|row| ClipDopesheetChannel {
            name: row.name.clone(),
            average_error: row.average_error,
            selected: row.selected,
            locked: row.locked,
            custom_colour: row.custom_colour,
            strips: row
                .strips
                .iter()
                .map(|strip| ClipDopesheetStrip {
                    start_frame: strip.start_scene_frame,
                    end_frame: strip.end_scene_frame,
                })
                .collect(),
            keyframe_frames: row.keyframe_scene_frames.clone(),
        })
        .collect();
    let coverage_bands = layout
        .coverage_bands
        .iter()
        .filter_map(|band| {
            let coverage = match band.coverage {
                Coverage::Bad => ClipCoverage::Bad,
                Coverage::Acceptable => ClipCoverage::Acceptable,
                Coverage::Ok => return None,
            };

            Some(ClipCoverageBand { coverage, start_frame: band.start_scene_frame, end_frame: band.end_scene_frame })
        })
        .collect();

    ClipDopesheetCanvas { channels, coverage_bands, frame_range: [frames.0, frames.1], display }
}

fn shown_aspect(clip: &MovieClip) -> Option<[f32; 2]> {
    let [across, up] = clip.display_aspect;
    let height = up / across / clip.tracking.camera.pixel_aspect;

    if !height.is_finite() || height <= 0.0 {
        return None;
    }

    Some(if height > 1.0 { [1.0, height] } else { [1.0 / height, 1.0] })
}

pub fn clip_canvas_of(engine: &EngineSnapshot) -> (Option<ClipCanvas>, Option<ContentNotice>) {
    let Some(clip) = editors_clip(engine).cloned() else {
        return (None, Some(ContentNotice { title: None, body: "No movie clip is open.".to_owned() }));
    };

    let shown_clip_frame = current_clip_frame(engine, &clip);
    let display = engine.view().clip_editor.marker_display;
    let masks = engine.view().clip_editor.mode == ClipEditorMode::Mask;
    let cursor = masks.then_some([engine.view().clip_editor.cursor.x, engine.view().clip_editor.cursor.y]);
    let view = shown_view(engine.view().clip_editor.view_type);
    let draws_picture = view == ClipEditorView::Clip;
    let loaded = draws_picture.then(|| published_clip_frame(engine, &clip, shown_clip_frame)).flatten();
    let notice = loaded
        .and_then(|loaded| loaded.decoded.as_ref().err())
        .map(|error| ContentNotice { title: Some(clip.name.clone()), body: error.to_string() });
    let decoded = loaded.and_then(|loaded| loaded.decoded.as_ref().ok());
    let picture = decoded.is_some().then(|| picture_id_of(clip.id, shown_clip_frame));
    let (width_pixels, height_pixels) = match decoded {
        Some(frame) => (frame.width as u32, frame.height as u32),
        None => (clip.size[0], clip.size[1]),
    };
    let object = clip.tracking.active_object();
    let tracks = object.map(|object| drawn_tracks(object, shown_clip_frame, &display)).unwrap_or_default();
    let plane_tracks = object.map(|object| drawn_plane_tracks(object, shown_clip_frame)).unwrap_or_default();

    let canvas = ClipCanvas {
        name: clip.name.clone(),
        picture,
        width_pixels,
        height_pixels,
        display_aspect: shown_aspect(&clip),
        tracks,
        plane_tracks,
        cursor,
        display: shown_display(&display),
        masking: masks,
        view,
        graph: drawn_graph(engine),
        dopesheet: drawn_dopesheet(engine, &clip),
        graph_display: shown_graph_display(&engine.view().clip_editor.graph_display),
        solve_error_pixels: clip_solve_error_pixels(&clip),
    };

    (Some(canvas), notice)
}
