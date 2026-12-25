use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::melyth_shelf_spec::shelf_spec_of;
use crate::popup::shelf_view::ShelfView;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::select_core::paint_brush_edits::PaintBrushReads;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

pub fn brush_shelf_content(engine: &EngineSnapshot) -> Option<AssetShelfContent> {
    match engine.project().active_paint_mode()? {
        PaintMode::Sculpt => Some(AssetShelfContent::sculpt()),
        PaintMode::TexturePaint => Some(AssetShelfContent::texture_paint()),
        PaintMode::VertexPaint => Some(AssetShelfContent::vertex_paint()),
        PaintMode::WeightPaint => Some(AssetShelfContent::weight_paint()),
    }
}

pub fn brush_shelf_spec(engine: &EngineSnapshot, content: &AssetShelfContent, view: &ShelfView) -> AssetShelfSpec {
    let chosen = engine.project().active_paint_mode().and_then(|mode| engine.active_paint_brush(mode).bundled);

    shelf_spec_of(engine, content, chosen, view)
}
