use glam::{Affine2, Vec2};
use melyth_engine_session::clip_lens_view::{ClipLensView, ClipStableFrame, ReprojectedTrack};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::media_editors::clip_canvas_snapshot::ClipCanvas;
use melyth_interface::media_editors::media_editor_snapshot::{MediaContent, MediaEditorSnapshot};
use melyth_interface_draw::draw_list::DrawItem;

use crate::laid_out_media_region::{REGION_VIEW, TestOutcome, load_system_atlas, region_with};

fn line_and_box_counts(lens: ClipLensView, atlas: &mut GlyphAtlas) -> (usize, usize) {
    let clip = ClipCanvas { width_pixels: 1920, height_pixels: 1080, lens, ..ClipCanvas::default() };
    let shown = MediaEditorSnapshot {
        editor_icon: "TRACKER".to_owned(),
        content: MediaContent::Clip { clip: Some(clip) },
        ..MediaEditorSnapshot::default()
    };
    let mut region = region_with(shown, atlas);
    let items = region.laid_out(&REGION_VIEW, atlas).draw.items;
    let lines = items.iter().filter(|drawn| matches!(drawn, DrawItem::Line(_))).count();
    let boxes = items.iter().filter(|drawn| matches!(drawn, DrawItem::RoundBox(_))).count();

    (lines, boxes)
}

#[test]
fn the_lens_view_draws_its_grid_its_solved_tracks_and_the_stable_edge() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let (plain_lines, plain_boxes) = line_and_box_counts(ClipLensView::default(), &mut atlas);
    let grid = ClipLensView { grid_lines: vec![vec![[0.0, 0.0], [0.5, 0.1], [1.0, 0.0]]], ..ClipLensView::default() };
    let solved = ClipLensView {
        reprojected_tracks: vec![ReprojectedTrack { position: [0.5, 0.5], is_close: true }],
        ..ClipLensView::default()
    };
    let to_stable = Affine2::from_translation(Vec2::new(0.1, 0.0));
    let stable = ClipLensView { stable_frame: Some(ClipStableFrame { to_stable }), ..ClipLensView::default() };

    assert_eq!(line_and_box_counts(grid, &mut atlas).0, plain_lines + 2);
    assert_eq!(line_and_box_counts(solved, &mut atlas).1, plain_boxes + 1);
    assert!(line_and_box_counts(stable, &mut atlas).0 > plain_lines + 4);

    Ok(())
}

#[test]
fn a_place_on_the_stable_picture_leads_back_to_the_stored_place() {
    let to_stable = Affine2::from_scale_angle_translation(Vec2::splat(1.2), 0.3, Vec2::new(0.1, -0.2));
    let lens = ClipLensView { stable_frame: Some(ClipStableFrame { to_stable }), ..ClipLensView::default() };
    let clip = ClipCanvas { lens, ..ClipCanvas::default() };
    let returned = clip.stored_position(clip.stable_position([0.3, 0.7]));

    assert!(Vec2::from_array(returned).distance(Vec2::new(0.3, 0.7)) < 1e-5);
}
