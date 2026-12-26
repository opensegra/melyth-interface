use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;

#[derive(Clone, Debug, PartialEq)]
pub enum ShelfPick {
    Brush(String),
    BrushAsset(AssetWeakReference),
    Tab(String),
    Library(String),
    Catalog(String),
    Names,
    PreviewSize { points: f32 },
}

impl ShelfPick {
    pub fn key(&self) -> String {
        match self {
            ShelfPick::Brush(name) => format!("choose:{name}"),
            ShelfPick::BrushAsset(asset) => {
                format!("choose:{}/{}", asset.asset_library_identifier, asset.relative_asset_identifier)
            }
            ShelfPick::Tab(catalog) => format!("tab:{catalog}"),
            ShelfPick::Library(library) => format!("catalogs:library.{library}"),
            ShelfPick::Catalog(catalog) => format!("catalogs:catalog.{catalog}"),
            ShelfPick::Names => "display:names".to_owned(),
            ShelfPick::PreviewSize { points } => format!("display:size.{}", *points as u32),
        }
    }
}
