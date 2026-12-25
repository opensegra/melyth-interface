use crate::popup::asset_shelf_spec::{AssetShelfSpec, ShelfEntry, ShelfLibrary};
use crate::popup::shelf_view::ShelfView;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::asset_shelf_content::AssetShelfContent;

const ALL_LIBRARIES: &str = "all";
const LISTED_LIBRARIES_ARRIVE: &str = "#156";
const SHELF_LIBRARIES: [(&str, &str); 4] = [
    (ALL_LIBRARIES, "All Libraries"),
    ("local", "Current File"),
    ("essentials", "Essentials"),
    ("online", "Online Essentials"),
];

pub fn shelf_libraries(engine: &EngineSnapshot) -> Vec<ShelfLibrary> {
    let fixed = SHELF_LIBRARIES.iter().map(|(identifier, label)| ShelfLibrary {
        identifier: (*identifier).to_owned(),
        label: (*label).to_owned(),
        arrives: None,
    });
    let listed = engine.services().asset_system.preferences.usable_libraries().map(|library| ShelfLibrary {
        identifier: library.name.clone(),
        label: library.name.clone(),
        arrives: Some(LISTED_LIBRARIES_ARRIVE.to_owned()),
    });

    fixed.chain(listed).collect()
}

pub fn starting_shelf_view(content: &AssetShelfContent) -> ShelfView {
    ShelfView::starting(content.default_preview_size as f32, true)
}

pub fn shelf_spec_of(
    engine: &EngineSnapshot,
    content: &AssetShelfContent,
    chosen: Option<String>,
    view: &ShelfView,
) -> AssetShelfSpec {
    let entries = content
        .entries
        .iter()
        .map(|entry| ShelfEntry {
            name: entry.name.clone(),
            icon: entry.icon().to_owned(),
            catalog: entry.top_catalog(),
            picture: None,
            enabled: entry.arrives.is_none(),
            tooltip: entry.arrives.as_ref().map(|arrives| format!("{} arrives with {arrives}", entry.name)),
            drag_payload: entry.drag_payload(content.drag_prefix.as_deref()),
        })
        .collect();
    let mut spec = AssetShelfSpec {
        entries,
        catalogs: content.catalogs(),
        libraries: shelf_libraries(engine),
        library: ALL_LIBRARIES.to_owned(),
        hidden_catalogs: Vec::new(),
        tab: String::new(),
        preview_points: content.default_preview_size as f32,
        shows_names: true,
        chosen: chosen.or_else(|| content.active_name.clone()),
        width_points: 0.0,
        height_points: 0.0,
        docked: true,
        shelf: Some(content.id.clone()),
    };

    spec.adopt_view(view);

    spec
}
