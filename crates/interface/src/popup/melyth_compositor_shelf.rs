use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::melyth_shelf_spec::{shelf_spec_of, starting_shelf_view};
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

pub fn compositor_shelf_spec(engine: &EngineSnapshot) -> AssetShelfSpec {
    let content = AssetShelfContent::compositor();
    let view = starting_shelf_view(&content);

    shelf_spec_of(engine, &content, None, &view)
}
