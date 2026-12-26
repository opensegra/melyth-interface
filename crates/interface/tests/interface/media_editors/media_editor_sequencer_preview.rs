use melyth_foundation::data_block_store::Store;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionEvent};
use melyth_interface::layout::region_frame::PreviewPlacement;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::media_editors::clip_canvas_snapshot::{ClipCanvas, ClipEditorView};
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::{FrameTiming, MediaContent, MediaEditorSnapshot};
use melyth_interface::media_editors::sequencer_preview_snapshot::{
    GraticuleBlendShown, GraticuleLineShown, PreviewDisplayShown, PreviewFrameBox, PreviewGraticule, PreviewGuides,
    SequencerPreview, SequencerViewShown,
};
use melyth_interface::media_editors::sequencer_preview_view::PreviewView;
use melyth_interface::timeline::playback_state::PlaybackState;
use melyth_interface_draw::draw_list::{DrawItem, PictureId};
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const FRAME_PICTURE: PictureId = PictureId(7);

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn preview_of(display_mode: PreviewDisplayShown) -> SequencerPreview {
    SequencerPreview {
        display_mode,
        frame_width_pixels: 1920,
        frame_height_pixels: 1080,
        picture: Some(FRAME_PICTURE),
        overexposed: None,
        graticule: PreviewGraticule {
            lines: vec![GraticuleLineShown {
                from: [0.0, 0.5],
                to: [1.0, 0.5],
                colour: [1.0, 1.0, 1.0, 1.0],
                blend: GraticuleBlendShown::Additive,
            }],
            areas: Vec::new(),
            labels: Vec::new(),
        },
        guides: PreviewGuides {
            composition: vec![[[0.0, 0.3333], [1.0, 0.3333]]],
            composition_colour: [1.0, 0.0, 0.0, 1.0],
            safe_areas: vec![PreviewFrameBox { min: [0.1, 0.1], max: [0.9, 0.9] }],
        },
        cursor: Some([0.5, 0.5]),
        frame_overlay: None,
        zooms_to_fit: false,
        edits_text: false,
        text_marks: None,
        metadata: Default::default(),
    }
}

fn region_showing(view: SequencerViewShown, preview: Option<SequencerPreview>) -> MediaEditorRegion {
    let mut region = MediaEditorRegion::new();

    region.adopt(MediaEditorSnapshot {
        editor_icon: "SEQUENCE".to_owned(),
        content: MediaContent::Sequencer {
            timing: FrameTiming::default(),
            playback: PlaybackState::default(),
            strips: Store::new(),
            channels: Vec::new(),
            channel_edits_arrive: None,
            view,
            preview,
        },
        ..MediaEditorSnapshot::default()
    });

    region
}

fn region_laid_out(
    view: SequencerViewShown,
    preview: Option<SequencerPreview>,
) -> Result<MediaEditorRegion, Box<dyn std::error::Error>> {
    let mut atlas = load_system_atlas()?;
    let mut region = region_showing(view, preview);

    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok(region)
}

#[test]
fn the_preview_region_draws_the_frame_the_guides_the_graticule_and_the_cursor() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region =
        region_showing(SequencerViewShown::TimelineAndPreview, Some(preview_of(PreviewDisplayShown::Image)));
    let laid = region.laid_out(&REGION_VIEW, &mut atlas);
    let pictures: Vec<PictureId> = laid
        .draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Picture(shown) => Some(shown.picture),
            _ => None,
        })
        .collect();
    let lines = laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::Line(_))).count();

    assert!(pictures.contains(&FRAME_PICTURE), "the preview did not draw the rendered frame");
    assert!(lines >= 4, "the guides, the graticule and the cursor drew only {lines} lines");

    Ok(())
}

#[test]
fn the_preview_takes_two_fifths_of_the_editor_beside_the_timeline_and_all_of_it_alone() -> TestOutcome {
    let image = || Some(preview_of(PreviewDisplayShown::Image));
    let beside = region_laid_out(SequencerViewShown::TimelineAndPreview, image())?
        .preview_rect()
        .unwrap_or_else(|| panic!("no preview region beside the timeline"));
    let alone = region_laid_out(SequencerViewShown::Preview, image())?
        .preview_rect()
        .unwrap_or_else(|| panic!("no preview region on its own"));
    let timeline_only = region_laid_out(SequencerViewShown::Timeline, None)?.preview_rect();

    assert!(beside.height < alone.height, "the preview did not shrink beside the timeline");
    assert_eq!(beside.height.round(), (alone.height * 0.4).round());
    assert_eq!(timeline_only, None);

    Ok(())
}

#[test]
fn a_fitted_preview_shows_the_whole_frame_and_a_zoom_ratio_shows_it_pixel_for_pixel() -> TestOutcome {
    let region = region_laid_out(SequencerViewShown::Preview, Some(preview_of(PreviewDisplayShown::Image)))?;
    let area = region.preview_rect().unwrap_or_else(|| panic!("no preview region"));
    let fitted = region.preview_view().unwrap_or_else(|| panic!("no preview view"));
    let preview = preview_of(PreviewDisplayShown::Image);
    let doubled = fitted.zoomed_to_ratio(area, &preview, 2.0);

    assert!(fitted.width() >= 1.0 && fitted.height() >= 1.0, "the fitted view cropped the frame");
    assert!((fitted.centre()[0] - 0.5).abs() < 1.0e-5);
    assert!(doubled.width() < fitted.width(), "a 2:1 zoom did not come closer than the fit");
    assert!((doubled.width() - area.width / (2.0 * 1920.0)).abs() < 1.0e-4);

    Ok(())
}

#[test]
fn fitting_the_preview_in_the_window_answers_the_reference_s_own_shortcut() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_showing(SequencerViewShown::Preview, Some(preview_of(PreviewDisplayShown::Image)));

    region.laid_out(&REGION_VIEW, &mut atlas);

    let area = region.preview_rect().unwrap_or_else(|| panic!("no preview region"));
    let preview = preview_of(PreviewDisplayShown::Image);

    let inside = RegionPoint { x: area.x + 10.0, y: area.y + 10.0 };

    region.respond(&RegionEvent::PointerMoved { point: inside, modifiers: KeyModifiers::default() });
    region.respond(&RegionEvent::Scrolled { point: inside, delta_x_points: 0.0, delta_y_points: 40.0 });

    let scrolled = region.preview_view().unwrap_or_else(|| panic!("no preview view"));

    assert_ne!(scrolled, PreviewView::fitted_to(area, &preview), "scrolling did not move the preview");

    region.respond(&RegionEvent::KeyPressed { key: "\u{f729}".to_owned(), modifiers: KeyModifiers::default() });

    let fitted = region.preview_view().unwrap_or_else(|| panic!("no preview view"));

    assert_eq!(fitted, PreviewView::fitted_to(area, &preview), "Home did not fit the preview in the window");

    Ok(())
}

#[test]
fn preview_o_starts_the_ghost_border_gesture() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_showing(SequencerViewShown::Preview, Some(preview_of(PreviewDisplayShown::Image)));

    region.laid_out(&REGION_VIEW, &mut atlas);

    let reply = region.respond(&RegionEvent::KeyPressed { key: "o".to_owned(), modifiers: KeyModifiers::default() });

    assert!(reply.redraw, "pressing O in Preview redraws to show the ghost border gesture");

    Ok(())
}

#[test]
fn the_view_type_places_the_preview_frame_as_the_reference_polls_it() {
    let sequencer = [
        (SequencerViewShown::Timeline, PreviewPlacement::Hidden),
        (SequencerViewShown::Preview, PreviewPlacement::Whole),
        (SequencerViewShown::TimelineAndPreview, PreviewPlacement::AboveMain),
    ];

    for (view, placement) in sequencer {
        assert_eq!(region_showing(view, None).snapshot().preview_placement(), placement, "{view:?}");
    }

    let clip = [
        (ClipEditorView::Clip, PreviewPlacement::Hidden),
        (ClipEditorView::Graph, PreviewPlacement::Whole),
        (ClipEditorView::DopeSheet, PreviewPlacement::Whole),
    ];

    for (view, placement) in clip {
        let snapshot = MediaEditorSnapshot {
            content: MediaContent::Clip { clip: Some(ClipCanvas { view, ..ClipCanvas::default() }) },
            ..MediaEditorSnapshot::default()
        };

        assert_eq!(snapshot.preview_placement(), placement, "{view:?}");
    }

    let without_clip =
        MediaEditorSnapshot { content: MediaContent::Clip { clip: None }, ..MediaEditorSnapshot::default() };

    assert_eq!(without_clip.preview_placement(), PreviewPlacement::Hidden);
}
