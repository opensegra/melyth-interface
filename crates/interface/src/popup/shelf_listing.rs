use crate::data_browsers::melyth_asset_browser_snapshot::{asset_tooltip, asset_type_icon, catalogue_paths};
use crate::popup::asset_shelf_spec::ShelfEntry;
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::library_listing::AssetListEntry;
use melyth_action_values::asset_catalog::library_reference::AssetLibraryReference;
use melyth_action_values::asset_catalog::list_filter::AssetListFilter;
use melyth_action_values::asset_catalog::weak_reference::AssetLibraryType;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::names::natural_order;

pub type ShelfListing = (AssetLibraryReference, AssetListFilter);

fn listing_of(id_type: AssetIdType, required_true_properties: Vec<String>) -> ShelfListing {
    let filter = AssetListFilter { id_types: vec![id_type], required_true_properties, ..AssetListFilter::default() };

    (AssetLibraryReference::All, filter)
}

fn brush_mode_property(mode: PaintMode) -> &'static str {
    match mode {
        PaintMode::Sculpt => "use_paint_sculpt",
        PaintMode::VertexPaint => "use_paint_vertex",
        PaintMode::WeightPaint => "use_paint_weight",
        PaintMode::TexturePaint => "use_paint_image",
        PaintMode::SculptCurves => "use_paint_sculpt_curves",
    }
}

pub fn pose_listing() -> ShelfListing {
    listing_of(AssetIdType::Action, Vec::new())
}

pub fn viewport_shelf_listing(engine: &dyn SnapshotReads) -> Option<ShelfListing> {
    let facts = engine.mode_facts();

    if facts.grease_pencil_mode.is_some() {
        return None;
    }
    if facts.mode == ObjectMode::Pose {
        return Some(pose_listing());
    }

    let property = brush_mode_property(engine.active_paint_mode()?);

    Some(listing_of(AssetIdType::Brush, vec![property.to_owned()]))
}

fn entry_of(asset: &AssetListEntry, catalog: String) -> ShelfEntry {
    ShelfEntry {
        name: asset.name.clone(),
        icon: asset_type_icon(asset.id_type).to_owned(),
        catalog,
        picture: None,
        enabled: true,
        tooltip: Some(asset_tooltip(asset)),
        drag_payload: None,
        asset: Some(asset.weak_reference.clone()),
    }
}

fn is_built_in_brush(asset: &AssetListEntry) -> bool {
    asset.id_type == AssetIdType::Brush && asset.weak_reference.asset_library_type == AssetLibraryType::Essentials
}

pub fn listed_shelf_entries(engine: &dyn SnapshotReads) -> Vec<ShelfEntry> {
    let Some(listing) = viewport_shelf_listing(engine).and_then(|request| engine.asset_listing(&request)) else {
        return Vec::new();
    };

    let paths = catalogue_paths(&listing.catalog_tree);
    let top_catalog = |asset: &AssetListEntry| {
        let id = asset.metadata.catalog_id;

        paths
            .iter()
            .find(|(listed, _)| *listed == id && !id.is_nil())
            .and_then(|(_, path)| path.split('/').next())
            .unwrap_or_default()
            .to_owned()
    };
    let mut entries: Vec<ShelfEntry> = listing
        .assets
        .iter()
        .filter(|asset| !is_built_in_brush(asset))
        .map(|asset| entry_of(asset, top_catalog(asset)))
        .collect();

    entries.sort_by(|first, second| natural_order(&first.name, &second.name));

    entries
}
