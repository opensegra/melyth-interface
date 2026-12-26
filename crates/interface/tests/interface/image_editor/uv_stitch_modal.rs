use melyth_actions::operator_ids::Action;
use melyth_actions_core::uv::uv_action::{UvAction, UvStitchMode};
use melyth_engine_session::uv_layout::UvStitchPreview;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, RegionCommand, RegionEvent};
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use melyth_interface::image_editor::image_menu_item::ImageMenuItem;
use melyth_interface::image_editor_drawing::image_editor_colours::{
    stitch_active_colour, stitch_edge_colour, stitch_face_colour, stitch_stitchable_colour, stitch_unstitchable_colour,
};
use melyth_interface_draw::draw_list::DrawItem;

use super::image_editor_tools_behaviour::{
    REGION_VIEW, TestOutcome, load_system_atlas, plain, press, region_with, requests, uv_snapshot,
};

fn preview(vertex_mode: bool) -> UvStitchPreview {
    let square = |low: f32| vec![[low, low], [low + 0.2, low], [low + 0.2, low + 0.2], [low, low + 0.2]];

    UvStitchPreview {
        active_object_index: 0,
        static_island: 3,
        next_island: Some([1, 2]),
        vertex_mode,
        static_polygons: vec![square(0.1)],
        moved_polygons: vec![square(0.5)],
        stitchable: vec![[0.1, 0.1], [0.3, 0.1]],
        unstitchable: vec![[0.5, 0.5], [0.7, 0.5]],
    }
}

fn answered(region: &ImageEditorRegion, uv_stitch: Option<UvStitchPreview>) -> ImageEditorSnapshot {
    ImageEditorSnapshot { answered: region.snapshot_request(), uv_stitch, ..uv_snapshot() }
}

fn stitching(atlas: &mut GlyphAtlas, vertex_mode: bool) -> ImageEditorRegion {
    let mut region = region_with(true, uv_snapshot(), atlas);

    assert!(region.apply_menu_item(ImageMenuItem::UvStitch).is_empty(), "nothing is stitched before it is confirmed");

    let shown = answered(&region, Some(preview(vertex_mode)));

    region.adopt(shown);

    region
}

fn key(region: &mut ImageEditorRegion, key: &str, modifiers: KeyModifiers) -> Vec<RegionCommand> {
    region.respond(&RegionEvent::KeyPressed { key: key.to_owned(), modifiers }).commands
}

fn drawn(region: &mut ImageEditorRegion, atlas: &mut GlyphAtlas) -> Vec<DrawItem> {
    region.laid_out(&REGION_VIEW, atlas).draw.items.clone()
}

fn polygons_of(items: &[DrawItem], colour: Rgba) -> usize {
    items.iter().filter(|shown| matches!(shown, DrawItem::Polygon(face) if face.colour == colour)).count()
}

fn lines_of(items: &[DrawItem], colour: Rgba) -> usize {
    items.iter().filter(|shown| matches!(shown, DrawItem::Line(line) if line.colour == colour)).count()
}

fn dots_of(items: &[DrawItem], colour: Rgba) -> usize {
    items.iter().filter(|shown| matches!(shown, DrawItem::RoundBox(dot) if dot.fill_top == colour)).count()
}

#[test]
fn the_preview_is_drawn_with_the_stitch_colours_of_the_theme() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = stitching(&mut atlas, true);
    let vertices = drawn(&mut region, &mut atlas);

    assert_eq!(polygons_of(&vertices, stitch_active_colour()), 1);
    assert_eq!(polygons_of(&vertices, stitch_face_colour()), 1);
    assert_eq!(lines_of(&vertices, stitch_edge_colour()), 4);
    assert_eq!(dots_of(&vertices, stitch_stitchable_colour()), 2);
    assert_eq!(dots_of(&vertices, stitch_unstitchable_colour()), 2);

    let mut in_edges = stitching(&mut atlas, false);
    let edges = drawn(&mut in_edges, &mut atlas);

    assert_eq!(lines_of(&edges, stitch_stitchable_colour()), 1);
    assert_eq!(lines_of(&edges, stitch_unstitchable_colour()), 1);

    Ok(())
}

#[test]
fn the_keys_change_the_request_and_return_stitches_what_the_preview_shows() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = stitching(&mut atlas, true);
    let option = KeyModifiers { option: true, ..plain() };

    for pressed in ["l", "m", "s", "tab"] {
        assert!(key(&mut region, pressed, plain()).is_empty());
    }
    key(&mut region, "+", option);

    let request = region.stitch_request().ok_or("the modal goes on")?;

    assert!(request.use_limit && request.midpoint_snap && !request.snap_islands);
    assert_eq!(request.mode, Some(UvStitchMode::Edge));
    assert!((request.limit - 0.02).abs() < 1e-6);

    key(&mut region, "-", option);
    key(&mut region, "-", option);
    assert!((region.stitch_request().ok_or("still open")?.limit - 0.01).abs() < 1e-6, "the limit stays above zero");

    let stitched = requests(&key(&mut region, "return", plain()));

    assert!(
        matches!(
            stitched.as_slice(),
            [Action::Uv(UvAction::Stitch {
                use_limit: Some(true),
                snap_islands: Some(false),
                midpoint_snap: Some(true),
                static_island: Some(3),
                active_object_index: Some(0),
                mode: Some(UvStitchMode::Edge),
                ..
            })]
        ),
        "{stitched:?}"
    );
    assert_eq!(region.stitch_request(), None);

    Ok(())
}

#[test]
fn the_island_key_goes_to_the_next_island_and_a_click_confirms() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = stitching(&mut atlas, true);

    key(&mut region, "i", plain());

    let request = region.stitch_request().ok_or("the modal goes on")?;

    assert_eq!([request.active_object_index, request.static_island], [1, 2]);

    let point = region.view_transform().point_of_uv([0.5, 0.5]);

    assert_eq!(requests(&region.respond(&press(point)).commands).len(), 1);

    Ok(())
}

#[test]
fn escape_and_an_empty_preview_end_the_modal_without_stitching() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = stitching(&mut atlas, true);

    assert!(requests(&key(&mut region, "escape", plain())).is_empty());
    assert_eq!(region.stitch_request(), None);

    region.apply_menu_item(ImageMenuItem::UvStitch);

    let nothing = answered(&region, None);

    region.adopt(nothing);
    assert_eq!(region.stitch_request(), None);

    Ok(())
}
