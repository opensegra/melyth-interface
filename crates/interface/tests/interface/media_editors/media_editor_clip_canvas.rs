use melyth_engine_session::render_slots_view::MetadataBoxes;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::media_editors::clip_canvas_snapshot::{
    ClipCanvas, ClipMarker, ClipMarkerDisplayShown, ClipPathPoint, ClipPlaneTrack, ClipTrack,
};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{
    ContentNotice, MediaContent, MediaEditorSnapshot, ShownRegions,
};
use melyth_interface_draw::draw_list::{DrawItem, PictureId};

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, point, region_with, target, texts_in};

#[test]
fn the_clip_canvas_shows_its_picture_and_its_notice() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let notice = ContentNotice {
        title: Some("Movie Clip Editor".to_owned()),
        body: "What this editor shows arrives with #159.".to_owned(),
    };
    let empty = MediaEditorSnapshot {
        editor_icon: "TRACKER".to_owned(),
        notice: Some(notice),
        content: MediaContent::Clip { clip: None },
        ..MediaEditorSnapshot::default()
    };
    let mut region = region_with(empty.clone(), &mut atlas);
    let texts = texts_in(&mut region, &mut atlas);

    assert!(texts.contains(&"Movie Clip Editor".to_owned()), "{texts:?}");
    assert!(region.clip_picture_rect().is_none());

    let clip = ClipCanvas {
        name: "shot".to_owned(),
        picture: Some(PictureId(7)),
        width_pixels: 1920,
        height_pixels: 1080,
        ..ClipCanvas::default()
    };

    region.adopt(MediaEditorSnapshot { notice: None, content: MediaContent::Clip { clip: Some(clip) }, ..empty });

    let picture = region.clip_picture_rect().ok_or("no picture")?;
    let centre = point(picture.x + 0.5 * picture.width, picture.y + 0.5 * picture.height);
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let topmost = laid.draw.items.iter().rev().find(|drawn| match drawn {
        DrawItem::RoundBox(shape) => shape.rect.contains(centre),
        DrawItem::Picture(mark) => mark.rect.contains(centre),
        _ => false,
    });

    assert!((picture.width / picture.height - 1920.0 / 1080.0).abs() < 0.02);
    assert!(
        matches!(topmost, Some(DrawItem::Picture(mark)) if mark.picture == PictureId(7) && mark.rect == picture),
        "the clip's picture is the topmost shape at its centre: {topmost:?}"
    );

    Ok(())
}

#[test]
fn the_clip_canvas_draws_its_markers_its_paths_and_its_plane_tracks() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let marker = ClipMarker {
        position: [0.5, 0.5],
        offset_position: [0.5, 0.5],
        pattern_corners: [[-0.05, -0.05], [0.05, -0.05], [0.05, 0.05], [-0.05, 0.05]],
        search_min: [-0.1, -0.1],
        search_max: [0.1, 0.1],
        disabled: false,
    };
    let track = ClipTrack {
        name: "Track".to_owned(),
        marker: Some(marker),
        path: vec![
            ClipPathPoint { position: [0.40, 0.40], keyframed: true },
            ClipPathPoint { position: [0.50, 0.50], keyframed: false },
            ClipPathPoint { position: [0.60, 0.60], keyframed: false },
        ],
        path_current_index: 1,
        selected: true,
        active: true,
        locked: false,
        custom_colour: None,
    };
    let plane_track = ClipPlaneTrack {
        name: "Plane".to_owned(),
        corners: [[0.1, 0.1], [0.3, 0.1], [0.3, 0.3], [0.1, 0.3]],
        selected: false,
        active: false,
    };
    let canvas = ClipCanvas {
        name: "shot".to_owned(),
        picture: Some(PictureId(7)),
        width_pixels: 1920,
        height_pixels: 1080,
        tracks: vec![track],
        plane_tracks: vec![plane_track],
        cursor: Some([0.25, 0.75]),
        display: ClipMarkerDisplayShown::default(),
        ..ClipCanvas::default()
    };
    let lines_in = |region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas| {
        region
            .laid_out(&REGION_VIEW, atlas)
            .draw
            .items
            .iter()
            .filter(|drawn| matches!(drawn, DrawItem::Line(_)))
            .count()
    };
    let clip_snapshot = |canvas: ClipCanvas| MediaEditorSnapshot {
        regions: ShownRegions { header: false, ..ShownRegions::default() },
        editor_icon: "TRACKER".to_owned(),
        notice: None,
        content: MediaContent::Clip { clip: Some(canvas) },
        ..MediaEditorSnapshot::default()
    };
    let mut drawn = region_with(clip_snapshot(canvas.clone()), &mut atlas);
    let with_everything = lines_in(&mut drawn, &mut atlas);
    let bare = ClipCanvas {
        display: ClipMarkerDisplayShown {
            show_marker_pattern: false,
            show_track_path: false,
            ..ClipMarkerDisplayShown::default()
        },
        plane_tracks: Vec::new(),
        cursor: None,
        ..canvas.clone()
    };
    let mut without = region_with(clip_snapshot(bare), &mut atlas);
    let without_overlays = lines_in(&mut without, &mut atlas);
    let searched = ClipCanvas {
        display: ClipMarkerDisplayShown { show_marker_search: true, ..ClipMarkerDisplayShown::default() },
        ..canvas.clone()
    };
    let mut with_search = region_with(clip_snapshot(searched), &mut atlas);
    let with_search_box = lines_in(&mut with_search, &mut atlas);
    let laid = drawn.laid_out(&REGION_VIEW, &mut atlas);
    let marker_target = target(&laid.hits.targets, "clip.track.Track").map(|target| target.rect);
    let plane_target = target(&laid.hits.targets, "clip.plane_track.Plane").map(|target| target.rect);

    assert!(
        with_everything > without_overlays + 8,
        "SC_SHOW_MARKER_PATTERN and SC_SHOW_TRACK_PATH draw the pattern loop, the path lines and the plane \
         track's loop (editors/space_clip/clip_draw.cc:844-882, :494-583, :1458-1473): {with_everything} \
         against {without_overlays}"
    );
    assert_eq!(
        with_search_box,
        with_everything + 4,
        "SC_SHOW_MARKER_SEARCH adds the search box on a selected track (clip_draw.cc:869-882)"
    );
    assert!(marker_target.is_some(), "a marker names its track on hover");
    assert!(plane_target.is_some(), "a plane track names itself on hover");

    Ok(())
}

#[test]
fn the_clip_s_metadata_stands_above_and_below_its_picture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let clip = ClipCanvas {
        name: "shot".to_owned(),
        picture: Some(PictureId(7)),
        width_pixels: 1920,
        height_pixels: 1080,
        metadata: MetadataBoxes {
            top_right: Some("Strip: A".to_owned()),
            top_lines: vec!["Date: today".to_owned()],
            bottom_lines: vec!["Lens: 50".to_owned(), "Stop: 2.8".to_owned()],
            bottom_row: vec!["Frame: 001".to_owned(), "Scene: Scene".to_owned()],
            ..MetadataBoxes::default()
        },
        ..ClipCanvas::default()
    };
    let snapshot = MediaEditorSnapshot {
        editor_icon: "TRACKER".to_owned(),
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    };
    let mut region = region_with(snapshot, &mut atlas);
    let picture = region.clip_picture_rect().ok_or("no picture")?;
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let place_of = |text: &str| {
        laid.draw.items.iter().find_map(|drawn| match drawn {
            DrawItem::StyledText(styled) if styled.run.text == text => Some(styled.run.baseline_origin),
            _ => None,
        })
    };
    let place = |text: &str| place_of(text).ok_or_else(|| format!("{text} is not drawn"));

    assert!(place("Strip: A")?.y < place("Date: today")?.y && place("Date: today")?.y < picture.y);
    assert!(place("Frame: 001")?.y > picture.max_y());
    assert!(place("Frame: 001")?.y < place("Stop: 2.8")?.y && place("Stop: 2.8")?.y < place("Lens: 50")?.y);
    assert_eq!(place("Frame: 001")?.y, place("Scene: Scene")?.y);
    assert!(place("Scene: Scene")?.x > place("Frame: 001")?.x);

    Ok(())
}
