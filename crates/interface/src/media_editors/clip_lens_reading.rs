use melyth_action_values::grease_pencil::annotation::AnnotationSpace;
use melyth_action_values::video_editing::tracking::movie_clip::MovieClipId;
use melyth_engine_session::annotation_facts::AnnotationStrokeShown;
use melyth_engine_session::clip_lens_view::ClipLensWanted;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::media_editors::media_area_settings::{MediaAreaFlag, MediaAreaSettings};
use crate::region::annotation_canvas::AnnotationCanvasShown;
use crate::region::annotation_rows::AnnotationSubject;

pub fn shown_lens_parts(settings: &MediaAreaSettings<'_>, clip_frame: i32, shows_overlays: bool) -> ClipLensWanted {
    ClipLensWanted {
        clip_frame,
        stable_frame: settings.shows(MediaAreaFlag::StablePicture),
        distortion_grid: shows_overlays && settings.shows(MediaAreaFlag::DistortionGrid),
        reprojected_tracks: shows_overlays && settings.shows(MediaAreaFlag::SolvedMarkers),
        hides_disabled_markers: !settings.shows(MediaAreaFlag::DisabledMarkers),
        calibration_strokes: Vec::new(),
    }
}

fn outline_of(stroke: &AnnotationStrokeShown) -> Vec<[f32; 2]> {
    let mut outline: Vec<[f32; 2]> = stroke.points.iter().map(|[x, y, _]| [*x, *y]).collect();

    if stroke.closes && outline.len() > 2 {
        outline.push(outline[0]);
    }

    outline
}

fn bent_stroke(stroke: AnnotationStrokeShown, bent: Vec<[f32; 2]>) -> AnnotationStrokeShown {
    if stroke.space != AnnotationSpace::Image {
        return stroke;
    }

    AnnotationStrokeShown { points: bent.into_iter().map(|[x, y]| [x, y, 0.0]).collect(), closes: false, ..stroke }
}

pub fn calibrated_annotation(
    engine: &dyn SnapshotReads,
    settings: &MediaAreaSettings<'_>,
    mut canvas: AnnotationCanvasShown,
) -> AnnotationCanvasShown {
    let Some(AnnotationSubject::Clip(clip)) = canvas.subject else { return canvas };

    if canvas.strokes.is_empty() || !settings.shows(MediaAreaFlag::LensCalibration) {
        return canvas;
    }

    let wanted = ClipLensWanted {
        calibration_strokes: canvas.strokes.iter().map(outline_of).collect(),
        ..ClipLensWanted::default()
    };
    let bent = engine.clip_lens_view(MovieClipId(clip), &wanted).calibration_strokes;

    if bent.len() == canvas.strokes.len() {
        canvas.strokes = canvas.strokes.into_iter().zip(bent).map(|(stroke, bent)| bent_stroke(stroke, bent)).collect();
    }

    canvas
}
