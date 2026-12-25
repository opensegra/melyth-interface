use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView, ClipMarker, ClipTrack};
use melyth_interface::media_editors::clip_view_navigation::ClipViewNavigation;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot, ShownRegions};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::laid_out_media_region::{TestOutcome, point};

fn track_at(position: [f32; 2], selected: bool) -> ClipTrack {
    ClipTrack {
        marker: Some(ClipMarker { position, offset_position: position, ..ClipMarker::default() }),
        selected,
        ..ClipTrack::default()
    }
}

fn region_showing(clip: ClipCanvas) -> MediaEditorRegion {
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        regions: ShownRegions { header: false, sidebar: false, ..ShownRegions::default() },
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    });
    region.respond(&RegionEvent::Resized { width_points: 1000.0, height_points: 500.0, pixels_per_point: 2.0 });

    region
}

fn clip() -> ClipCanvas {
    ClipCanvas { width_pixels: 1920, height_pixels: 1080, ..ClipCanvas::default() }
}

fn zoom_of(region: &MediaEditorRegion) -> Result<f64, &'static str> {
    region.clip_view_transform().map(|view| view.zoom).ok_or("no clip view")
}

fn uv_under(region: &MediaEditorRegion, at: RegionPoint) -> Result<[f32; 2], &'static str> {
    region.clip_view_transform().map(|view| view.uv_at(at)).ok_or("no clip view")
}

#[test]
fn clip_view_rows_read_as_one_closed_list() {
    let read = |operator, choice| ClipViewNavigation::of_operation(&PressedOperation::of_choice(operator, choice));
    let ratio = OperatorChoice::of_parts(vec![ChoicePart::Number { word: ChoiceWord::Ratio, number: 0.25 }]);

    assert_eq!(read(OperatorId::CLIP_VIEW_ALL, OperatorChoice::default()), Some(ClipViewNavigation::FrameAll));
    assert_eq!(
        read(OperatorId::CLIP_VIEW_ALL, OperatorChoice::of_word(ChoiceWord::FitView)),
        Some(ClipViewNavigation::ZoomToFit)
    );
    assert_eq!(read(OperatorId::CLIP_VIEW_ZOOM_RATIO, ratio), Some(ClipViewNavigation::ZoomRatio { ratio: 0.25 }));
    assert_eq!(read(OperatorId::CLIP_GRAPH_VIEW_ALL, OperatorChoice::default()), None);
}

#[test]
fn framing_uses_powers_of_two_and_fitting_keeps_a_margin() -> TestOutcome {
    let mut region = region_showing(clip());

    assert!(region.navigate_clip_view(ClipViewNavigation::ZoomToFit));
    assert!((zoom_of(&region)? - 1000.0 / 1090.0).abs() < 1e-9);
    assert!(region.navigate_clip_view(ClipViewNavigation::FrameAll));
    assert_eq!(zoom_of(&region)?, 0.5);

    Ok(())
}

#[test]
fn three_zoom_steps_double_and_a_ratio_sets_the_zoom() -> TestOutcome {
    let mut region = region_showing(clip());

    region.navigate_clip_view(ClipViewNavigation::ZoomRatio { ratio: 1.0 });

    for _ in 0..3 {
        region.navigate_clip_view(ClipViewNavigation::ZoomIn);
    }

    assert!((zoom_of(&region)? - 2.0).abs() < 1e-9);

    region.navigate_clip_view(ClipViewNavigation::ZoomRatio { ratio: 0.0 });

    assert!((zoom_of(&region)? - 2.0).abs() < 1e-9, "a zoom that hides the picture is refused");

    Ok(())
}

#[test]
fn frame_selected_centres_the_selected_markers() -> TestOutcome {
    let tracks = vec![track_at([0.2, 0.2], true), track_at([0.4, 0.6], true), track_at([0.9, 0.9], false)];
    let mut region = region_showing(ClipCanvas { tracks, ..clip() });

    assert!(region.navigate_clip_view(ClipViewNavigation::FrameSelected));

    let middle = uv_under(&region, point(500.0, 250.0))?;

    assert!((middle[0] - 0.3).abs() < 1e-3 && (middle[1] - 0.4).abs() < 1e-3, "{middle:?}");
    assert_eq!(zoom_of(&region)?, 2.0);

    let mut unselected = region_showing(ClipCanvas { tracks: vec![track_at([0.5, 0.5], false)], ..clip() });

    assert!(!unselected.navigate_clip_view(ClipViewNavigation::FrameSelected));

    Ok(())
}

#[test]
fn the_cursor_is_centred_only_when_it_is_shown() -> TestOutcome {
    let mut region = region_showing(ClipCanvas { masking: true, cursor: Some([0.25, 0.75]), ..clip() });

    assert!(region.navigate_clip_view(ClipViewNavigation::CentreCursor));

    let middle = uv_under(&region, point(500.0, 250.0))?;

    assert!((middle[0] - 0.25).abs() < 1e-3 && (middle[1] - 0.75).abs() < 1e-3, "{middle:?}");
    assert!(!region_showing(clip()).navigate_clip_view(ClipViewNavigation::CentreCursor));

    Ok(())
}

#[test]
fn pinching_keeps_the_pixel_under_the_pointer_and_dragging_moves_the_picture() -> TestOutcome {
    let mut region = region_showing(clip());
    let at = point(420.0, 180.0);
    let held = uv_under(&region, at)?;

    region.respond(&RegionEvent::Magnified { point: at, scale_delta: 0.5 });

    let kept = uv_under(&region, at)?;

    assert!((held[0] - kept[0]).abs() < 1e-3 && (held[1] - kept[1]).abs() < 1e-3);
    assert!((zoom_of(&region)? - 0.75).abs() < 1e-6);

    let before = region.clip_picture_rect().ok_or("no picture")?;

    region.respond(&RegionEvent::PointerPressed {
        point: at,
        button: LogicalPointerButton::Middle,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    region.respond(&RegionEvent::PointerMoved { point: point(450.0, 170.0), modifiers: KeyModifiers::default() });

    let after = region.clip_picture_rect().ok_or("no picture")?;

    assert!((after.x - before.x - 30.0).abs() < 1e-2 && (after.y - before.y + 10.0).abs() < 1e-2);

    Ok(())
}

#[test]
fn the_graph_view_has_no_picture_to_place() {
    let mut region = region_showing(ClipCanvas { view: ClipEditorView::Graph, ..clip() });

    assert!(!region.navigate_clip_view(ClipViewNavigation::FrameAll));
}
