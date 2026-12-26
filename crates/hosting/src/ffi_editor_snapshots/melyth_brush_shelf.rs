use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;
use melyth_actions::actions_asset::brush_asset_action::BrushAssetAction;
use melyth_actions::operator_ids::Action;
use melyth_interface::operations::shelf_pick::ShelfPick;
use melyth_interface::popup::shelf_listing::viewport_shelf_listing;
use melyth_interface::popup::shelf_view::ShelfView;

use crate::ffi_host::melyth_engine::HostedEngine;

pub fn prepare_viewport_shelf(engine: &mut HostedEngine) {
    let listing = viewport_shelf_listing(&*engine.published_snapshot());

    if let Some((library, filter)) = listing {
        engine.prepare_asset_listing(library, filter);
    }
}

fn activated_brush(asset: AssetWeakReference) -> Action {
    Action::BrushAsset(BrushAssetAction::ActivateBrushAsset {
        asset_library_type: Some(asset.asset_library_type),
        asset_library_identifier: Some(asset.asset_library_identifier),
        relative_asset_identifier: asset.relative_asset_identifier,
        use_toggle: None,
    })
}

pub fn apply_brush_shelf_command(engine: &mut HostedEngine, pick: &ShelfPick, view: &mut ShelfView) -> bool {
    match pick {
        ShelfPick::Brush(name) => engine.set_active_brush(name),
        ShelfPick::BrushAsset(asset) => engine.start_or_apply_action(activated_brush(asset.clone())).is_ok(),
        shown => view.adopt(shown),
    }
}
