use crate::data_browsers::asset_browser_settings::links_from;
use crate::data_browsers::asset_detail_edits::asset_details_of;
use crate::data_browsers::file_browser_commands::{BrowserBoxMode, BrowserWalkDirection};
use crate::data_browsers::file_browser_snapshot::{
    BrowserChoice, BrowserEntry, BrowserKind, BrowserPlace, BrowserPlaceSection, BrowserSortColumn, FileBrowserSnapshot,
};
use crate::view_state::asset_browser_view_state::{ALL_CATALOGUES, ALL_LIBRARIES, AssetBrowserViewState};
use melyth_action_values::asset_catalog::active_asset_browser::ActiveAssetBrowser;
use melyth_action_values::asset_catalog::active_asset_browser::browsed_asset_of_listed;
use melyth_action_values::asset_catalog::catalog_tree::{CatalogTree, CatalogTreeItem};
use melyth_action_values::asset_catalog::data_block::AssetIdType;
use melyth_action_values::asset_catalog::id::CatalogId;
use melyth_action_values::asset_catalog::library_choices::AssetLibraryChoices;
use melyth_action_values::asset_catalog::library_listing::AssetListEntry;
use melyth_action_values::asset_catalog::library_reference::AssetLibraryReference;
use melyth_action_values::asset_catalog::list_filter::{AssetListFilter, CatalogChoice};
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preview_subject::PreviewSubject;
use melyth_action_values::document::scene_id::SceneId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::file_browser_view::file_selection::{FileBoxMode, FileWalkDirection};
use melyth_foundation::names::natural_order;
use melyth_interface_draw::draw_list::PictureId;
use std::cmp::Ordering;
use std::sync::Arc;

pub const UNASSIGNED_CATALOGUE: &str = "UNASSIGNED";

pub const LOCAL_LIBRARY: &str = "LOCAL";

pub const ESSENTIALS_LIBRARY: &str = "ESSENTIALS";

pub const CUSTOM_LIBRARY_PREFIX: &str = "CUSTOM:";

pub const ALL_CATALOGUES_TITLE: &str = "All";

pub const UNASSIGNED_TITLE: &str = "Unassigned";

pub const ALL_CATALOGUES_ICON: &str = "ASSET_MANAGER";

pub const UNASSIGNED_ICON: &str = "FILE_HIDDEN";

pub const CATALOGUE_ICON: &str = "FILE_FOLDER";

pub const UNSAVED_CATALOGUE_MARK: &str = "* ";

pub const NO_ASSETS_NOTE: &str = "No assets in this library.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AssetBrowserOutcome {
    Unchanged,
    Changed,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListedAssets {
    pub assets: Vec<AssetListEntry>,
    pub catalog_tree: CatalogTree,
    pub warnings: Vec<String>,
    pub is_read_only: bool,
}

pub fn library_identifier(library: &AssetLibraryReference) -> String {
    match library {
        AssetLibraryReference::All => ALL_LIBRARIES.to_owned(),
        AssetLibraryReference::Local => LOCAL_LIBRARY.to_owned(),
        AssetLibraryReference::Essentials => ESSENTIALS_LIBRARY.to_owned(),
        AssetLibraryReference::Custom { name } => format!("{CUSTOM_LIBRARY_PREFIX}{name}"),
    }
}

pub fn parse_library_identifier(identifier: &str) -> AssetLibraryReference {
    match identifier {
        ALL_LIBRARIES => AssetLibraryReference::All,
        LOCAL_LIBRARY => AssetLibraryReference::Local,
        ESSENTIALS_LIBRARY => AssetLibraryReference::Essentials,
        named => match named.strip_prefix(CUSTOM_LIBRARY_PREFIX) {
            Some(name) => AssetLibraryReference::Custom { name: name.to_owned() },
            None => AssetLibraryReference::All,
        },
    }
}

pub fn catalogue_choice_of(identifier: &str) -> CatalogChoice {
    match identifier {
        ALL_CATALOGUES => CatalogChoice::All,
        UNASSIGNED_CATALOGUE => CatalogChoice::Unassigned,
        text => match CatalogId::parse(text) {
            Some(catalog_id) => CatalogChoice::Catalog { catalog_id },
            None => CatalogChoice::All,
        },
    }
}

pub fn asset_type_icon(id_type: AssetIdType) -> &'static str {
    match id_type {
        AssetIdType::Brush => "BRUSH_DATA",
        AssetIdType::Material => "MATERIAL_DATA",
        AssetIdType::Collection => "GROUP",
        AssetIdType::Object => "OBJECT_DATA",
        AssetIdType::Action => "ACTION",
        AssetIdType::World => "WORLD_DATA",
        AssetIdType::NodeTree => "NODETREE",
        AssetIdType::Scene => "SCENE_DATA",
    }
}

pub fn asset_tooltip(entry: &AssetListEntry) -> String {
    let described = entry.metadata.description.trim();

    if described.is_empty() { entry.name.clone() } else { format!("{}: {described}", entry.name) }
}

pub fn asset_key(entry: &AssetListEntry) -> String {
    entry.weak_reference.relative_asset_identifier.clone()
}

pub fn listed_libraries(engine: &dyn SnapshotReads) -> Vec<BrowserChoice> {
    engine
        .asset_libraries()
        .libraries
        .iter()
        .map(|library| BrowserChoice {
            identifier: library_identifier(&library.library),
            title: library.name.clone(),
            arrives: None,
        })
        .collect()
}

pub fn listing_request(state: &AssetBrowserViewState) -> (AssetLibraryReference, AssetListFilter) {
    let filter = AssetListFilter {
        id_types: Vec::new(),
        catalog: catalogue_choice_of(&state.catalogue),
        search: state.search.clone(),
        required_true_properties: Vec::new(),
    };

    (parse_library_identifier(&state.library), filter)
}

fn catalogue_paths_into(entry: &CatalogTreeItem, parent: &str, paths: &mut Vec<(CatalogId, String)>) {
    let path = if parent.is_empty() { entry.name.clone() } else { format!("{parent}/{}", entry.name) };

    for child in entry.children.values() {
        catalogue_paths_into(child, &path, paths);
    }

    paths.push((entry.catalog_id, path));
}

pub fn catalogue_paths(tree: &CatalogTree) -> Vec<(CatalogId, String)> {
    let mut paths = Vec::new();

    for entry in tree.root_items.values() {
        catalogue_paths_into(entry, "", &mut paths);
    }

    paths
}

fn sort_assets(assets: &mut [AssetListEntry], sort: BrowserSortColumn, tree: &CatalogTree) {
    if sort != BrowserSortColumn::AssetCatalog {
        assets.sort_by(|first, second| natural_order(&first.name, &second.name));

        return;
    }

    let paths = catalogue_paths(tree);
    let path_of = |asset: &AssetListEntry| {
        paths.iter().find(|(id, _)| *id == asset.metadata.catalog_id && !id.is_nil()).map(|(_, path)| path.as_str())
    };

    assets.sort_by(|first, second| {
        let by_catalogue = match (path_of(first), path_of(second)) {
            (Some(first_path), Some(second_path)) => natural_order(first_path, second_path),
            (Some(_), None) => Ordering::Less,
            (None, Some(_)) => Ordering::Greater,
            (None, None) => Ordering::Equal,
        };

        by_catalogue.then_with(|| natural_order(&first.name, &second.name))
    });
}

pub fn listed_assets(engine: &dyn SnapshotReads, state: &AssetBrowserViewState) -> ListedAssets {
    let Some(listing) = engine.asset_listing(&listing_request(state)) else {
        return ListedAssets::default();
    };

    let mut assets: Vec<AssetListEntry> =
        listing.assets.iter().filter(|entry| state.settings.shows(entry)).cloned().collect();

    sort_assets(&mut assets, state.sort, &listing.catalog_tree);

    ListedAssets {
        assets,
        catalog_tree: listing.catalog_tree.clone(),
        warnings: listing.warnings.clone(),
        is_read_only: listing.is_read_only,
    }
}

pub fn catalogue_place(entry: &CatalogTreeItem, depth: usize, chosen: &str) -> BrowserPlace {
    let identifier = entry.catalog_id.to_string();
    let title =
        if entry.has_unsaved_changes { format!("{UNSAVED_CATALOGUE_MARK}{}", entry.name) } else { entry.name.clone() };

    BrowserPlace {
        title,
        icon: CATALOGUE_ICON.to_owned(),
        current: identifier == chosen,
        path: identifier,
        enabled: !entry.catalog_id.is_nil(),
        depth,
    }
}

pub fn catalogue_places_into(entry: &CatalogTreeItem, depth: usize, chosen: &str, rows: &mut Vec<BrowserPlace>) {
    rows.push(catalogue_place(entry, depth, chosen));

    for child in entry.children.values() {
        catalogue_places_into(child, depth + 1, chosen, rows);
    }
}

pub fn catalogue_places(tree: &CatalogTree, chosen: &str) -> Vec<BrowserPlaceSection> {
    let mut rows = vec![BrowserPlace {
        title: ALL_CATALOGUES_TITLE.to_owned(),
        icon: ALL_CATALOGUES_ICON.to_owned(),
        path: ALL_CATALOGUES.to_owned(),
        current: chosen == ALL_CATALOGUES,
        enabled: true,
        depth: 0,
    }];

    for entry in tree.root_items.values() {
        catalogue_places_into(entry, 1, chosen, &mut rows);
    }

    rows.push(BrowserPlace {
        title: UNASSIGNED_TITLE.to_owned(),
        icon: UNASSIGNED_ICON.to_owned(),
        path: UNASSIGNED_CATALOGUE.to_owned(),
        current: chosen == UNASSIGNED_CATALOGUE,
        enabled: true,
        depth: 0,
    });

    vec![BrowserPlaceSection { title: String::new(), places: rows, adds_bookmark: false }]
}

pub fn asset_preview_subject(engine: &dyn SnapshotReads, entry: &AssetListEntry) -> Option<PreviewSubject> {
    let block = entry.local_data_block.as_ref()?;

    match block.id_type {
        AssetIdType::Material => {
            let found = engine.material(MaterialId(block.id))?;

            Some(PreviewSubject::Material { material: found.id, shape: found.preview_render_type })
        }
        AssetIdType::Object => Some(PreviewSubject::Object { part: PartId(block.id) }),
        AssetIdType::Collection => Some(PreviewSubject::Collection { collection: CollectionId(block.id) }),
        AssetIdType::Scene => Some(PreviewSubject::Scene { scene: SceneId(block.id) }),
        AssetIdType::Brush | AssetIdType::Action | AssetIdType::World | AssetIdType::NodeTree => None,
    }
}

pub fn browser_entry(
    engine: &dyn SnapshotReads,
    (entry, libraries): (&AssetListEntry, &AssetLibraryChoices),
    index: usize,
    state: &mut AssetBrowserViewState,
) -> BrowserEntry {
    let thumbnail = asset_preview_subject(engine, entry).map(|subject| {
        let picture = PictureId(state.next_picture);

        state.next_picture += 1;
        state.preview_sources.push((picture, subject));

        picture
    });

    BrowserEntry {
        path: asset_key(entry),
        name: entry.name.clone(),
        icon: asset_type_icon(entry.id_type).to_owned(),
        is_directory: false,
        is_hidden: false,
        size_text: String::new(),
        date_text: String::new(),
        tooltip: asset_tooltip(entry),
        selected: state.selection.contains(index),
        thumbnail,
        dragged: state.settings.dragged_asset(entry, libraries).map(Arc::new),
    }
}

pub fn active_asset_browser(state: &AssetBrowserViewState, listed: &[AssetListEntry]) -> ActiveAssetBrowser {
    let browsed = |index: &usize| listed.get(*index).map(browsed_asset_of_listed);

    ActiveAssetBrowser {
        active_catalog_id: match catalogue_choice_of(&state.catalogue) {
            CatalogChoice::Catalog { catalog_id } => Some(catalog_id.to_string()),
            CatalogChoice::All | CatalogChoice::Unassigned => None,
        },
        asset: state.selection.active().as_ref().and_then(browsed),
        selected_assets: state.selection.selected().iter().filter_map(browsed).collect(),
        ..ActiveAssetBrowser::showing(parse_library_identifier(&state.library))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SnapshotAssetBrowserFacts {
    pub listed_keys: Vec<String>,
    pub preview_sources: Vec<(PictureId, PreviewSubject)>,
    pub next_picture: u64,
    pub active: ActiveAssetBrowser,
}

pub fn built_asset_browser(
    engine: &dyn SnapshotReads,
    state: &AssetBrowserViewState,
) -> (FileBrowserSnapshot, SnapshotAssetBrowserFacts) {
    let mut shown = state.clone();
    let libraries = listed_libraries(engine);
    let listed = listed_assets(engine, &shown);

    shown.follow_listing(listed.assets.iter().map(asset_key).collect());
    shown.preview_sources.clear();

    let active = active_asset_browser(&shown, &listed.assets);
    let choices = engine.asset_libraries();
    let links_assets = links_from(&parse_library_identifier(&shown.library), &choices);
    let entries: Vec<BrowserEntry> = listed
        .assets
        .iter()
        .enumerate()
        .map(|(index, entry)| browser_entry(engine, (entry, &choices), index, &mut shown))
        .collect();
    let shown_asset = shown.selection.active().and_then(|index| Some((listed.assets.get(index)?, entries.get(index)?)));
    let asset_details = shown_asset.map(|(asset, entry)| asset_details_of(asset, entry, &shown));
    let snapshot = FileBrowserSnapshot {
        kind: BrowserKind::Assets,
        asset_details,
        search: shown.search.clone(),
        display_mode: shown.display_mode,
        thumbnail_points: shown.thumbnail_points,
        shows_places: shown.shows_places,
        shows_path_bar: true,
        places: catalogue_places(&listed.catalog_tree, &shown.catalogue),
        entries,
        active: shown.selection.active(),
        empty_note: NO_ASSETS_NOTE.to_owned(),
        libraries,
        library: shown.library.clone(),
        library_is_editable: !listed.is_read_only,
        sort: shown.sort,
        asset_settings: shown.settings.clone(),
        links_assets,
        warning: listed.warnings.first().cloned(),
        ..FileBrowserSnapshot::default()
    };
    let facts = SnapshotAssetBrowserFacts {
        listed_keys: shown.listed_keys,
        preview_sources: shown.preview_sources,
        next_picture: shown.next_picture,
        active,
    };

    (snapshot, facts)
}

pub fn asset_popover_snapshot(engine: &dyn SnapshotReads, state: &AssetBrowserViewState) -> FileBrowserSnapshot {
    FileBrowserSnapshot {
        kind: BrowserKind::Assets,
        display_mode: state.display_mode,
        thumbnail_points: state.thumbnail_points,
        sort: state.sort,
        asset_settings: state.settings.clone(),
        links_assets: links_from(&parse_library_identifier(&state.library), &engine.asset_libraries()),
        ..FileBrowserSnapshot::default()
    }
}

pub fn adopt_asset_browser_facts(state: &mut AssetBrowserViewState, facts: &SnapshotAssetBrowserFacts) {
    state.follow_listing(facts.listed_keys.clone());
    state.preview_sources = facts.preview_sources.clone();
    state.next_picture = state.next_picture.max(facts.next_picture);
}

pub fn asset_browser_preview_sources(state: &AssetBrowserViewState) -> Vec<(PictureId, PreviewSubject)> {
    state.preview_sources.clone()
}

pub fn box_mode_of(mode: BrowserBoxMode) -> FileBoxMode {
    match mode {
        BrowserBoxMode::Set => FileBoxMode::Set,
        BrowserBoxMode::Add => FileBoxMode::Add,
        BrowserBoxMode::Subtract => FileBoxMode::Subtract,
    }
}

pub fn walk_direction_of(direction: BrowserWalkDirection) -> FileWalkDirection {
    match direction {
        BrowserWalkDirection::Up => FileWalkDirection::Up,
        BrowserWalkDirection::Down => FileWalkDirection::Down,
        BrowserWalkDirection::Left => FileWalkDirection::Left,
        BrowserWalkDirection::Right => FileWalkDirection::Right,
    }
}
