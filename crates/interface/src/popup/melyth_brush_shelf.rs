use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::melyth_shelf_spec::shelf_spec_of;
use crate::popup::shelf_view::ShelfView;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

pub fn brush_shelf_content(engine: &dyn SnapshotReads) -> Option<AssetShelfContent> {
    match engine.active_paint_mode()? {
        PaintMode::Sculpt => Some(AssetShelfContent::sculpt()),
        PaintMode::TexturePaint => Some(AssetShelfContent::texture_paint()),
        PaintMode::VertexPaint => Some(AssetShelfContent::vertex_paint()),
        PaintMode::WeightPaint => Some(AssetShelfContent::weight_paint()),
        PaintMode::SculptCurves => Some(AssetShelfContent::sculpt_curves()),
    }
}

pub fn brush_shelf_spec(engine: &dyn SnapshotReads, content: &AssetShelfContent, view: &ShelfView) -> AssetShelfSpec {
    let chosen = engine.active_paint_mode().and_then(|mode| engine.active_brush(mode)?.bundled);

    shelf_spec_of(engine, content, chosen, view)
}
