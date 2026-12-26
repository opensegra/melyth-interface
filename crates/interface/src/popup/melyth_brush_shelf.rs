use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::melyth_shelf_spec::shelf_spec_of;
use crate::popup::shelf_listing::listed_shelf_entries;
use crate::popup::shelf_view::ShelfView;
use crate::popup::stroke_brush_shelf::stroke_shelf_content;
use crate::region::stroke_brush_owner::stroke_brush_name;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

pub fn brush_shelf_content(engine: &dyn SnapshotReads) -> Option<AssetShelfContent> {
    if let Some(mode) = engine.mode_facts().grease_pencil_mode {
        return stroke_shelf_content(mode);
    }

    match engine.active_paint_mode()? {
        PaintMode::Sculpt => Some(AssetShelfContent::sculpt()),
        PaintMode::TexturePaint => Some(AssetShelfContent::texture_paint()),
        PaintMode::VertexPaint => Some(AssetShelfContent::vertex_paint()),
        PaintMode::WeightPaint => Some(AssetShelfContent::weight_paint()),
        PaintMode::SculptCurves => Some(AssetShelfContent::sculpt_curves()),
    }
}

pub fn brush_shelf_spec(engine: &dyn SnapshotReads, content: &AssetShelfContent, view: &ShelfView) -> AssetShelfSpec {
    if let Some(mode) = engine.mode_facts().grease_pencil_mode {
        return shelf_spec_of(engine, content, stroke_brush_name(engine, mode), view);
    }

    let chosen = engine
        .active_paint_mode()
        .and_then(|mode| engine.active_brush(mode))
        .map(|brush| brush.bundled.unwrap_or(brush.name));
    let mut spec = shelf_spec_of(engine, content, chosen, view);

    spec.list_assets(listed_shelf_entries(engine));

    spec
}
