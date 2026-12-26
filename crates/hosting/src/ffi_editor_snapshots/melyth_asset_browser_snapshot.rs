use melyth_action_values::asset_catalog::data_block::{AssetDataBlock, AssetIdType};
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::operator_ids::Action;
use melyth_foundation::file_browser_view::file_selection::FileSelectionAllAction;
use melyth_interface::data_browsers::asset_detail_edits::{AssetDetailEdit, toggle_details_panel};
use melyth_interface::data_browsers::file_browser_commands::FileBrowserCommand;
use melyth_interface::data_browsers::file_browser_snapshot::FileBrowserSnapshot;
use melyth_interface::data_browsers::melyth_asset_browser_snapshot::{
    AssetBrowserOutcome, SnapshotAssetBrowserFacts, adopt_asset_browser_facts, box_mode_of, built_asset_browser,
    listing_request, parse_library_identifier, walk_direction_of,
};
use melyth_interface::hit_path::region_event::RegionCommand;
use melyth_interface::outliner::outliner_press_plans::rename_data_block_plan;
use melyth_interface::view_state::asset_browser_view_state::{ALL_CATALOGUES, AssetBrowserViewState};

use crate::ffi_host::melyth_engine::HostedEngine;

fn performed(engine: &mut HostedEngine, action: Action) -> bool {
    engine.start_or_apply_action(action).is_ok()
}

pub fn prepare_asset_browser(engine: &mut HostedEngine, state: &AssetBrowserViewState) {
    let (library, filter) = listing_request(state);

    engine.prepare_asset_listing(library, filter);
}

pub fn adopt_asset_browser_read(
    engine: &mut HostedEngine,
    state: &mut AssetBrowserViewState,
    facts: SnapshotAssetBrowserFacts,
) {
    adopt_asset_browser_facts(state, &facts);
    state.active_block = facts.active.active_data_block();
    state.active_asset = facts.active.asset.clone();
    engine.note_active_asset_browser(facts.active);
}

pub fn shown_asset_browser(engine: &mut HostedEngine, state: &mut AssetBrowserViewState) -> FileBrowserSnapshot {
    prepare_asset_browser(engine, state);

    let (snapshot, facts) = built_asset_browser(&*engine.published_snapshot(), state);

    adopt_asset_browser_read(engine, state, facts);

    snapshot
}

fn refresh_library(engine: &mut HostedEngine, state: &AssetBrowserViewState) {
    let action = Action::Asset(AssetAction::RefreshAssetLibrary {
        library: parse_library_identifier(&state.library),
        use_remote_listing: None,
    });

    performed(engine, action);
}

fn renaming_key(block: AssetDataBlock) -> DataBlockKey {
    let kind = match block.id_type {
        AssetIdType::Brush => DataBlockKind::Brush,
        AssetIdType::Material => DataBlockKind::Material,
        AssetIdType::Collection => DataBlockKind::Collection,
        AssetIdType::Object => DataBlockKind::Object,
        AssetIdType::Action => DataBlockKind::Action,
        AssetIdType::World => DataBlockKind::World,
        AssetIdType::NodeTree => DataBlockKind::NodeTree,
        AssetIdType::Scene => DataBlockKind::Scene,
    };

    DataBlockKey { kind, id: block.id }
}

fn applied_detail_edit(engine: &mut HostedEngine, block: AssetDataBlock, edit: AssetDetailEdit) -> bool {
    match edit {
        AssetDetailEdit::Metadata(change) => {
            performed(engine, Action::Asset(AssetAction::EditAssetMetadata { data_block: block, change }))
        }
        AssetDetailEdit::Rename(name) => {
            let plan = rename_data_block_plan(&*engine.published_snapshot(), renaming_key(block), &name);

            engine.perform_press_plan(plan)
        }
    }
}

pub fn apply_asset_browser_command(
    engine: &mut HostedEngine,
    state: &mut AssetBrowserViewState,
    command: &RegionCommand,
) -> AssetBrowserOutcome {
    if let RegionCommand::TogglePanel { id } = command {
        toggle_details_panel(state, id);

        return AssetBrowserOutcome::Changed;
    }

    if let Some(edit) = AssetDetailEdit::of_command(command) {
        return match state.active_block.is_some_and(|block| applied_detail_edit(engine, block, edit)) {
            true => AssetBrowserOutcome::Changed,
            false => AssetBrowserOutcome::Unchanged,
        };
    }

    let Some(command) = FileBrowserCommand::of_region_command(command) else {
        return AssetBrowserOutcome::Unchanged;
    };

    let count = state.listed_keys.len();

    match command {
        FileBrowserCommand::GoTo { path } => state.catalogue = path,
        FileBrowserCommand::SetAssetLibrary(identifier) => {
            state.library = identifier;
            state.catalogue = ALL_CATALOGUES.to_owned();
            state.selection.reset();
        }
        FileBrowserCommand::SetSearch(text) => state.search = text,
        FileBrowserCommand::SetDisplayMode(mode) => state.display_mode = mode,
        FileBrowserCommand::SetDisplaySizePoints(points) => state.thumbnail_points = points as f32,
        FileBrowserCommand::SetSortMethod(sort) => state.sort = sort,
        FileBrowserCommand::SetAssetSetting(change) => state.settings.adopt(change),
        FileBrowserCommand::SetShowsPlaces(shown) => state.shows_places = shown,
        FileBrowserCommand::Select { index, extend, fill } => {
            state.selection.click(Some(index), extend, fill, count);
        }
        FileBrowserCommand::SelectNone => state.selection.all(FileSelectionAllAction::Deselect, count),
        FileBrowserCommand::BoxSelect { indices, mode } => {
            state.selection.box_select(&indices, box_mode_of(mode));
        }
        FileBrowserCommand::Walk(walk) => state.selection.walk(
            walk_direction_of(walk.direction),
            walk.columns as i64,
            walk.rows_are_columns,
            walk.extend,
            walk.fill,
            count,
        ),
        FileBrowserCommand::Refresh => refresh_library(engine, state),
        _ => return AssetBrowserOutcome::Unchanged,
    }

    AssetBrowserOutcome::Changed
}
