use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitTarget;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::media_editors::media_editor_region::MediaEditorRegion;
use melyth_interface::media_editors::media_editor_snapshot::MediaEditorSnapshot;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

pub const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };

pub type TestOutcome = Result<(), Box<dyn std::error::Error>>;

pub fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

pub fn region_with(snapshot: MediaEditorSnapshot, atlas: &mut GlyphAtlas) -> MediaEditorRegion {
    let mut region = MediaEditorRegion::new();

    region.adopt(snapshot);
    region.laid_out(&REGION_VIEW, atlas);

    region
}

pub fn point(x: f32, y: f32) -> RegionPoint {
    RegionPoint { x, y }
}

pub fn target<'laid>(targets: &'laid [HitTarget], control_id: &str) -> Option<&'laid HitTarget> {
    targets.iter().find(|target| target.control_id == control_id)
}

pub fn texts_in(region: &mut MediaEditorRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    let laid = region.laid_out(&REGION_VIEW, atlas);

    laid.draw
        .items
        .iter()
        .filter_map(|drawn| match drawn {
            DrawItem::Text(run) => Some(run.text.clone()),
            _ => None,
        })
        .collect()
}
