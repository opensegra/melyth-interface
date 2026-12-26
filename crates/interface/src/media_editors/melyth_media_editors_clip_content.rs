use crate::mask_overlay::mask_pivot::CURSOR_PIVOT;
use crate::media_editors::clip_canvas_snapshot::ClipSceneClock;
use crate::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipCoverage, ClipCoverageBand, ClipDopesheetCanvas, ClipDopesheetChannel, ClipDopesheetDisplayShown,
    ClipDopesheetStrip, ClipEditorView, ClipGraphCanvas, ClipGraphCurve, ClipGraphCurveKind, ClipGraphDisplayShown,
    ClipGraphKnot, ClipMarker, ClipMarkerDisplayShown, ClipPathPoint, ClipPlaneTrack, ClipTrack, ShownTransformCenters,
};
use crate::media_editors::clip_frame_strip::ClipFrameStrip;
use crate::media_editors::clip_lens_reading::shown_lens_parts;
use crate::media_editors::clip_stable_picture::{FramePixels, StableSampling, stabilized_pixels};
use crate::media_editors::media_area_settings::{ClipPictureLook, MediaAreaFlag, MediaAreaSettings};
use crate::media_editors::media_editor_snapshot::ContentNotice;
use crate::region::clip_marker_rows::current_clip_frame;
use crate::region::frame_clock::FrameClock;
use melyth_action_values::tracking::tracker::DopesheetSort;
use melyth_action_values::tracking::tracker::marker::TrackingMarker;
use melyth_action_values::tracking::tracker::track::TrackingTrack;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_action_values::video_editing::clip_editor_state::ClipMarkerDisplay;
use melyth_action_values::video_editing::clip_graph_display::{ClipGraphDisplay, ClipGraphValueSource};
use melyth_action_values::video_editing::clip_transform_centers::{marker_transform_centers, speed_transform_centers};
use melyth_action_values::video_editing::dopesheet_rows::Coverage;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClip;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_action_values::video_editing::tracking_tracker_movie_clip_object::TrackingObject;
use melyth_engine_session::clip_lens_view::ClipLensView;
use melyth_engine_session::metadata_picture::MetadataPicture;
use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::draw_list::PictureId;

const PICTURE_SEED: u64 = 0xcbf2_9ce4_8422_2325;
const LUMINANCE_WEIGHTS: [f32; 3] = [0.2126, 0.7152, 0.0722];
const PICTURE_PRIME: u64 = 0x100_0000_01b3;

pub struct ClipPicturePixels {
    pub picture: PictureId,
    pub revision: u64,
    pub rgba: Vec<u8>,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

fn look_code(look: ClipPictureLook) -> u64 {
    let hidden = look.channels.iter().rev().fold(0, |code, shown| (code << 1) | u64::from(!shown));

    (hidden << 1) | u64::from(look.grayscale)
}

fn picture_id_of(clip: MovieClipId, (clip_frame, load): (i32, u64), look: ClipPictureLook) -> PictureId {
    let mixed = (PICTURE_SEED ^ clip.0).wrapping_mul(PICTURE_PRIME);
    let framed = (mixed ^ (clip_frame as i64 as u64)).wrapping_mul(PICTURE_PRIME);

    let loaded = (framed ^ load).wrapping_mul(PICTURE_PRIME);

    PictureId((loaded ^ look_code(look)).wrapping_mul(PICTURE_PRIME))
}

fn stable_picture_id(picture: PictureId, stable: Option<StableSampling>) -> PictureId {
    let Some(sampling) = stable else { return picture };

    let mixed =
        sampling.code_bits().into_iter().fold(picture.0, |code, bits| (code ^ bits).wrapping_mul(PICTURE_PRIME));

    PictureId(mixed)
}

fn shown_display(display: &ClipMarkerDisplay) -> ClipMarkerDisplayShown {
    ClipMarkerDisplayShown {
        show_marker_pattern: display.show_marker_pattern,
        show_marker_search: display.show_marker_search,
        show_track_path: display.show_track_path,
        show_tiny_markers: display.show_tiny_markers,
        show_names: display.show_names,
        hides_disabled: display.hide_disabled,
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
        selected: display.shows_selection(track),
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

pub fn display_byte(channel: f32) -> u8 {
    (channel.clamp(0.0, 1.0) * 255.0).round() as u8
}

pub fn pixel_in_look(pixel: &[f32], look: ClipPictureLook) -> [f32; 4] {
    let shown = |channel: usize| if look.channels[channel] { pixel[channel] } else { 0.0 };
    let [red, green, blue] = [shown(0), shown(1), shown(2)];

    if !look.grayscale {
        return [red, green, blue, pixel[3]];
    }

    let shown_weight: f32 =
        LUMINANCE_WEIGHTS.iter().zip(look.channels).filter(|(_, shown)| *shown).map(|(weight, _)| weight).sum();
    if shown_weight <= 0.0 {
        return [0.0, 0.0, 0.0, pixel[3]];
    }

    let weighed = LUMINANCE_WEIGHTS[0] * red + LUMINANCE_WEIGHTS[1] * green + LUMINANCE_WEIGHTS[2] * blue;
    let gray = weighed / shown_weight;

    [gray, gray, gray, pixel[3]]
}

pub fn clip_picture_pixels(
    engine: &dyn SnapshotReads,
    look: ClipPictureLook,
    lens: &ClipLensView,
    is_uploaded: impl Fn(PictureId) -> bool,
) -> Option<ClipPicturePixels> {
    if look.muted {
        return None;
    }

    let clip = engine.editors_movie_clip()?;
    let shown_clip_frame = current_clip_frame(engine, clip);
    let loaded = engine.clip_picture(clip.id, shown_clip_frame)?.ok()?;
    let stable = StableSampling::of(clip, lens);
    let picture = stable_picture_id(picture_id_of(clip.id, (shown_clip_frame, loaded.load), look), stable);

    if is_uploaded(picture) {
        return None;
    }

    let source = FramePixels { rgba: loaded.rgba, width: loaded.width, height: loaded.height };
    let stabilized = stable.map(|sampling| stabilized_pixels(source, sampling));
    let row_values = loaded.width.max(1) * 4;
    let rgba = stabilized
        .as_deref()
        .unwrap_or(loaded.rgba)
        .chunks_exact(row_values)
        .rev()
        .flat_map(|row| row.chunks_exact(4))
        .flat_map(|pixel| pixel_in_look(pixel, look).map(display_byte))
        .collect();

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

fn drawn_graph(engine: &dyn SnapshotReads) -> ClipGraphCanvas {
    let Some(content) = engine.clip_graph() else { return ClipGraphCanvas::default() };

    let graph_view = engine.clip_editor().graph_view;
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
        shows_knots: engine.clip_editor().graph_display.show_tracks_motion,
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

fn drawn_dopesheet(engine: &dyn SnapshotReads, clip: &MovieClip) -> ClipDopesheetCanvas {
    let settings = &clip.tracking.dopesheet;
    let display = ClipDopesheetDisplayShown {
        sort_method: shown_sort_method(settings.sort_method),
        use_invert_sort: settings.use_invert_sort,
        show_only_selected: settings.show_only_selected,
        show_hidden: settings.show_hidden,
    };
    let Some(layout) = engine.clip_dopesheet() else {
        return ClipDopesheetCanvas { display, ..ClipDopesheetCanvas::default() };
    };

    let frames = engine.clip_editor().dopesheet_frames;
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

pub fn clip_canvas_of(
    engine: &dyn SnapshotReads,
    settings: &MediaAreaSettings<'_>,
) -> (Option<ClipCanvas>, Option<ContentNotice>) {
    let Some(clip) = engine.editors_movie_clip() else {
        return (None, Some(ContentNotice { title: None, body: "No movie clip is open.".to_owned() }));
    };

    let shown_clip_frame = current_clip_frame(engine, clip);
    let clip_editor = engine.clip_editor();
    let display = settings.marker_display();
    let look = settings.picture_look();
    let shows_overlays = settings.shows(MediaAreaFlag::ClipOverlays);
    let masks = clip_editor.mode == ClipEditorMode::Mask;
    let pivot = settings.pivot();
    let places_cursor = masks || pivot == CURSOR_PIVOT;
    let shows_cursor = places_cursor && shows_overlays && settings.shows(MediaAreaFlag::ClipCursor);
    let cursor = shows_cursor.then_some([clip_editor.cursor.x, clip_editor.cursor.y]);
    let view = shown_view(clip_editor.view_type);
    let draws_picture = view == ClipEditorView::Clip;
    let loaded = draws_picture.then(|| engine.clip_picture(clip.id, shown_clip_frame)).flatten();
    let notice = loaded
        .as_ref()
        .and_then(|loaded| loaded.as_ref().err())
        .map(|error| ContentNotice { title: Some(clip.name.clone()), body: error.clone() });
    let decoded = loaded.and_then(Result::ok);
    let lens = if draws_picture {
        engine.clip_lens_view(clip.id, &shown_lens_parts(settings, shown_clip_frame, shows_overlays))
    } else {
        ClipLensView::default()
    };
    let stable = StableSampling::of(clip, &lens);
    let picture = decoded
        .as_ref()
        .filter(|_| !look.muted)
        .map(|frame| stable_picture_id(picture_id_of(clip.id, (shown_clip_frame, frame.load), look), stable));
    let (width_pixels, height_pixels) = match decoded {
        Some(frame) => (frame.width as u32, frame.height as u32),
        None => (clip.size[0], clip.size[1]),
    };
    let display_aspect = shown_aspect(clip);
    let mask_frame = (masks && draws_picture && shows_overlays).then(|| {
        let [across, up] = display_aspect.unwrap_or([1.0, 1.0]);

        [(width_pixels as f32 * across).round() as u32, (height_pixels as f32 * up).round() as u32]
    });
    let object = clip.tracking.active_object().filter(|_| shows_overlays);
    let tracks = object.map(|object| drawn_tracks(object, shown_clip_frame, &display)).unwrap_or_default();
    let plane_tracks = object.map(|object| drawn_plane_tracks(object, shown_clip_frame)).unwrap_or_default();

    let shows_metadata = picture.is_some() && settings.shows(MediaAreaFlag::ClipMetadata);
    let metadata =
        if shows_metadata { engine.metadata_boxes(MetadataPicture::ClipFrame) } else { MetadataBoxes::default() };

    let timing = engine.scene_timing();
    let scene_frames = timing.map_or([1, 1], |timing| [timing.frame_start, timing.frame_end]);
    let current_frame = timing.map_or(1, |timing| timing.frame().floor() as i32);

    let canvas = ClipCanvas {
        metadata,
        marker_centers: ShownTransformCenters::of_centers(marker_transform_centers(clip, &display, shown_clip_frame)),
        speed_centers: ShownTransformCenters::of_centers(speed_transform_centers(clip, &display)),
        frames_before_clip: clip.scene_frame_from_clip_frame(0) as f32,
        frame_strip: ClipFrameStrip::of_clip(clip, scene_frames, current_frame),
        name: clip.name.clone(),
        picture,
        width_pixels,
        height_pixels,
        display_aspect,
        tracks,
        plane_tracks,
        cursor,
        cursor_place: [clip_editor.cursor.x, clip_editor.cursor.y],
        pivot,
        display: shown_display(&display),
        masking: masks,
        mask: mask_canvas_shown(engine, mask_frame),
        view,
        graph: drawn_graph(engine),
        dopesheet: drawn_dopesheet(engine, clip),
        graph_display: shown_graph_display(&clip_editor.graph_display),
        solve_error_pixels: clip.solve_error_pixels(),
        lens,
        scene_clock: timing.map(|timing| ClipSceneClock {
            clock: FrameClock::of_scene(engine, settings.shows(MediaAreaFlag::ClipTimecode)),
            current_frame: timing.frame(),
        }),
    };

    (Some(canvas), notice)
}

#[cfg(test)]
mod tests {
    use super::*;

    const PIXEL: [f32; 4] = [0.8, 0.4, 0.2, 1.0];

    #[test]
    fn a_hidden_channel_is_black() {
        let look = ClipPictureLook { channels: [true, false, true], ..ClipPictureLook::default() };

        assert_eq!(pixel_in_look(&PIXEL, look), [0.8, 0.0, 0.2, 1.0]);
    }

    #[test]
    fn a_gray_picture_of_one_channel_keeps_that_channel_s_brightness() {
        let look = ClipPictureLook { channels: [false, false, true], grayscale: true, muted: false };
        let [red, green, blue, _] = pixel_in_look(&PIXEL, look);

        assert!((red - 0.2).abs() < 1e-6 && red == green && green == blue);
    }

    #[test]
    fn each_look_and_each_load_of_a_frame_is_its_own_picture() {
        let gray = ClipPictureLook { grayscale: true, ..ClipPictureLook::default() };
        let picture_in = |look| picture_id_of(MovieClipId(3), (10, 1), look);

        assert_ne!(picture_in(gray), picture_in(ClipPictureLook::default()));
        assert_ne!(picture_in(gray), picture_id_of(MovieClipId(3), (10, 2), gray));
    }
}
