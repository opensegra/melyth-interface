use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::outliner_drops::DroppedRow;
use melyth_action_values::rigging::part_selection::{OutlinerRowElement, RegionSelect};
use melyth_actions::data::data_actions::data_reads::OutlinerRead;
use melyth_actions::data::{CollectionAction, DataAction};
use melyth_actions::outliner_view::OutlinerShownRow;
use melyth_actions::outliner_view::outliner_data_blocks::OutlinerDataBlockKind;
use melyth_actions::outliner_view::outliner_drop::OutlinerDropModifiers;
use melyth_actions::outliner_view::outliner_element::OutlinerElement;
use melyth_actions::outliner_view::outliner_settings::OutlinerViewRequest;
use melyth_actions::production::production_action::{OutlinerSelectAllAction, ProductionAction};
use melyth_actions::press_plan::PressPlan;
use melyth_actions::actions_library::library_action::LibraryAction;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::session_outliner_core::outliner_action_answers::{OutlinerAnswer, answer_outliner_read};
use melyth_operators::session_production_core::outliner_selection_application::outliner_selected_ids;

use crate::outliner::outliner_actions::object_data_block;
use crate::outliner::outliner_commands::{
    restrict_collection_plan, restrict_object_plan, restriction_column_of, row_element, scene_of_path, toggle_lock_plan,
};
use crate::outliner::outliner_file_rows::listed_block_of;
use crate::outliner::outliner_library_commands::override_targets;
use crate::outliner::outliner_only_commands::{box_mode_of, dropped_row};
use crate::outliner::outliner_operator::{
    ActivateFlags, BoxSelectMode, OutlinerColumn, OutlinerOperator, RestrictionSpread,
};
use crate::outliner::outliner_own_selection::OutlinerOwnSelection;
use crate::outliner::outliner_row_targets::{RowTarget, parse_row_target};
use crate::region::property_press::property_action_of;

pub struct OwnSelectionDrop {
    pub dragged: String,
    pub over: Option<String>,
    pub fraction: f64,
    pub modifiers: OutlinerDropModifiers,
}

pub enum OutlinerPress {
    Plan(PressPlan),
    DropOwnSelection(OwnSelectionDrop),
}

pub fn outliner_own_selection(engine: &(impl EngineReads + ?Sized), area: &str) -> OutlinerOwnSelection {
    let selected = outliner_selected_ids(engine, area);

    OutlinerOwnSelection {
        uses_sync_select: selected.use_sync_select,
        objects: selected.selected_ids.iter().filter_map(|listed| listed.object_id()).collect(),
        collections: selected.selected_ids.iter().filter_map(|listed| listed.collection_id()).collect(),
        active_object: match selected.active {
            Some(OutlinerElement::Object { id }) => Some(id),
            _ => None,
        },
        active_collection: match selected.active {
            Some(OutlinerElement::Collection { id }) => Some(id),
            _ => None,
        },
    }
}

fn shown_rows(engine: &EngineSnapshot, view: &OutlinerViewRequest) -> Vec<OutlinerShownRow> {
    match answer_outliner_read(engine, OutlinerRead::OutlinerView { view: view.clone() }) {
        OutlinerAnswer::View(shown) => shown.rows,
        _ => Vec::new(),
    }
}

pub fn own_selection_drop_activation(
    engine: &EngineSnapshot,
    area: &str,
    view: &OutlinerViewRequest,
    drop: &OwnSelectionDrop,
) -> Option<PressPlan> {
    let own_selection = outliner_own_selection(engine, area);
    let rows = shown_rows(engine, view);
    let drags_selection =
        rows.iter().find(|row| row.path == drop.dragged).is_some_and(|row| dropped_row(row, &own_selection).is_some());

    (!drags_selection).then(|| outliner_activation(area, view, Some(&drop.dragged), [false; 3]))
}

pub fn own_selection_drop_plan(
    engine: &EngineSnapshot,
    area: &str,
    view: &OutlinerViewRequest,
    drop: OwnSelectionDrop,
) -> PressPlan {
    let own_selection = outliner_own_selection(engine, area);
    let items: Vec<DroppedRow> =
        shown_rows(engine, view).iter().filter_map(|row| dropped_row(row, &own_selection)).collect();

    if items.is_empty() {
        return PressPlan::default();
    }

    PressPlan::of_action(DataAction::OutlinerDropItems {
        view: view.clone(),
        items,
        over: drop.over,
        fraction: drop.fraction,
        modifiers: drop.modifiers,
    })
}

fn property_plan(engine: &EngineSnapshot, path: &str, shown: &ShownValue) -> PressPlan {
    match property_action_of(engine, path, shown, None) {
        Some(action) => PressPlan::of_action(action),
        None => PressPlan::default(),
    }
}

pub fn outliner_activation(area: &str, view: &OutlinerViewRequest, row: Option<&str>, click: [bool; 3]) -> PressPlan {
    PressPlan::of_action(ProductionAction::OutlinerItemActivate {
        area: area.to_owned(),
        view: view.clone(),
        path: row.map(str::to_owned),
        extend: Some(click[0]),
        extend_range: Some(click[1]),
        recurse: Some(click[2]),
        deselect_all: Some(row.is_none()),
    })
}

fn own_selection_press(operator: &OutlinerOperator, view: &OutlinerViewRequest, area: &str) -> Option<OutlinerPress> {
    let plan = match operator {
        OutlinerOperator::Activate { row, flags } => {
            outliner_activation(area, view, Some(row), [flags.extend, flags.range, flags.recursive])
        }
        OutlinerOperator::RightClick { row } => outliner_activation(area, view, Some(row), [false; 3]),
        OutlinerOperator::DeselectAll => outliner_activation(area, view, None, [false; 3]),
        OutlinerOperator::SelectAll { inverts } => {
            let select_action =
                if *inverts { OutlinerSelectAllAction::Invert } else { OutlinerSelectAllAction::Select };

            PressPlan::of_action(ProductionAction::OutlinerSelectAll {
                area: area.to_owned(),
                view: view.clone(),
                select_action: Some(select_action),
            })
        }
        OutlinerOperator::SelectBox { mode, rows } => PressPlan::of_action(ProductionAction::OutlinerSelectBox {
            area: area.to_owned(),
            view: view.clone(),
            paths: rows.clone(),
            mode: Some(box_mode_of(*mode)),
        }),
        OutlinerOperator::Drop { dragged, over, fraction_permille, flags } => {
            return Some(OutlinerPress::DropOwnSelection(OwnSelectionDrop {
                dragged: dragged.clone(),
                over: over.clone(),
                fraction: f64::from(*fraction_permille) / 1000.0,
                modifiers: OutlinerDropModifiers {
                    parents: flags.parents,
                    links: flags.links,
                    drops_transform: flags.drops_transform,
                },
            }));
        }
        _ => return None,
    };

    Some(OutlinerPress::Plan(plan))
}

fn activate_row_plan(
    engine: &EngineSnapshot,
    row: &str,
    flags: ActivateFlags,
    view: &OutlinerViewRequest,
) -> PressPlan {
    let target = parse_row_target(row);

    match &target {
        RowTarget::Scene(scene) => PressPlan::of_action(DataAction::SetActiveScene { scene: *scene }),
        RowTarget::ViewLayer(index) => PressPlan::of_action(DataAction::SetActiveViewLayer { index: *index }),
        RowTarget::SceneCollection => PressPlan::of_action(CollectionAction::SetActiveCollection { collection: None }),
        RowTarget::Object(_) | RowTarget::Collection(_) if flags.recursive => {
            PressPlan::of_action(DataAction::OutlinerIconDoubleClick {
                view: view.clone(),
                path: row.to_owned(),
                extend: flags.extend,
                range: flags.range,
            })
        }
        RowTarget::Object(_) | RowTarget::Collection(_) => PressPlan::of_action(DataAction::OutlinerRowClick {
            view: view.clone(),
            path: Some(row.to_owned()),
            extend: flags.extend,
            range: flags.range,
        }),
        RowTarget::StoredCollection(_) | RowTarget::StoredObject(_) => {
            let Some(scene) = scene_of_path(row) else { return PressPlan::default() };

            let mut plan = PressPlan::of_action(DataAction::SetActiveScene { scene: scene.0 });

            plan.act(DataAction::OutlinerClick { row: row_element(&target), extend: false });

            plan
        }
        RowTarget::Bone { object, bone, .. } => match u32::try_from(*bone) {
            Ok(bone) => PressPlan::of_action(DataAction::OutlinerBoneClick {
                part: *object,
                bone,
                extend: flags.extend,
                recurse: flags.recursive,
            }),
            Err(_) => PressPlan::default(),
        },
        RowTarget::BoneCollection { object, index } => {
            let Some(armature) = engine.project().armature_of(PartId(*object)) else { return PressPlan::default() };

            let path = format!("armatures[\"{}\"].collections.active_index", armature.name);

            property_plan(engine, &path, &ShownValue::Whole(*index as i64))
        }
        RowTarget::ObjectData(_)
        | RowTarget::Pose(_)
        | RowTarget::BoneCollections(_)
        | RowTarget::Constraints { .. }
        | RowTarget::Constraint { .. } => {
            PressPlan::of_action(DataAction::OutlinerClick { row: row_element(&target), extend: flags.extend })
        }
        RowTarget::Block(block) => match OutlinerDataBlockKind::of_data_block_kind(block.kind) {
            Some(kind) => {
                PressPlan::of_action(DataAction::OutlinerDataBlockClick { kind, id: block.id, extend: flags.extend })
            }
            None => PressPlan::default(),
        },
        RowTarget::References
        | RowTarget::Reference(_)
        | RowTarget::Skeleton
        | RowTarget::FileRoot
        | RowTarget::Group(_)
        | RowTarget::Library(_)
        | RowTarget::OverrideGroup(_)
        | RowTarget::OverrideBase { .. }
        | RowTarget::OverrideProperty { .. }
        | RowTarget::PathLabel
        | RowTarget::Rna(_)
        | RowTarget::Unknown => PressPlan::default(),
    }
}

fn restrict_collection_render_pass_plan(
    engine: &EngineSnapshot,
    collection: u64,
    column: OutlinerColumn,
    spread: RestrictionSpread,
) -> PressPlan {
    let Some(found) = engine.project().collection(CollectionId(collection)) else { return PressPlan::default() };

    let holdout = column == OutlinerColumn::Holdout;
    let wanted = !if holdout { found.holdout } else { found.indirect_only };
    let collections = vec![collection];

    match (spread == RestrictionSpread::Children, holdout) {
        (true, true) => PressPlan::of_action(DataAction::SetCollectionsHoldout { collections, holdout: wanted }),
        (true, false) => {
            PressPlan::of_action(DataAction::SetCollectionsIndirectOnly { collections, indirect_only: wanted })
        }
        (false, true) => {
            PressPlan::of_command(Command::SetCollectionHoldout { id: CollectionId(collection), holdout: wanted }, None)
        }
        (false, false) => PressPlan::of_command(
            Command::SetCollectionIndirectOnly { id: CollectionId(collection), indirect_only: wanted },
            None,
        ),
    }
}

fn restrict_row_plan(
    engine: &EngineSnapshot,
    row: &str,
    column: OutlinerColumn,
    spread: RestrictionSpread,
) -> PressPlan {
    match (parse_row_target(row), restriction_column_of(column)) {
        (RowTarget::Object(part), Some(restriction)) if column != OutlinerColumn::Exclude => {
            restrict_object_plan(engine, part, restriction, spread)
        }
        (RowTarget::Collection(collection), Some(restriction)) => {
            restrict_collection_plan(engine, collection, restriction, spread)
        }
        (RowTarget::Collection(collection), None) => {
            restrict_collection_render_pass_plan(engine, collection, column, spread)
        }
        _ => PressPlan::default(),
    }
}

fn rename_data_block_plan(engine: &EngineSnapshot, renamed: DataBlockKey, name: &str) -> PressPlan {
    let id = renamed.id;

    match renamed.kind {
        DataBlockKind::Object => {
            PressPlan::of_command(Command::RenamePart { id: PartId(id), name: name.to_owned() }, None)
        }
        DataBlockKind::Collection => {
            PressPlan::of_command(Command::RenameCollection { id: CollectionId(id), name: name.to_owned() }, None)
        }
        DataBlockKind::Mesh => {
            PressPlan::of_command(Command::RenameMesh { mesh: MeshId(id), name: name.to_owned() }, None)
        }
        DataBlockKind::Scene => {
            PressPlan::of_action(DataAction::RenameScene { scene: Some(id), name: name.to_owned() })
        }
        kind => {
            let block = listed_block_of(engine, kind, id);
            let Some(path) = block.as_ref().and_then(|block| {
                block.property_collection.as_ref().map(|collection| format!("{collection}[\"{}\"].name", block.name))
            }) else {
                return PressPlan::default();
            };

            property_plan(engine, &path, &ShownValue::Text(name.to_owned()))
        }
    }
}

fn rename_row_plan(engine: &EngineSnapshot, row: &str, name: &str) -> PressPlan {
    match parse_row_target(row) {
        RowTarget::Object(id) => rename_data_block_plan(engine, DataBlockKey { kind: DataBlockKind::Object, id }, name),
        RowTarget::Collection(id) => {
            rename_data_block_plan(engine, DataBlockKey { kind: DataBlockKind::Collection, id }, name)
        }
        RowTarget::Scene(id) => rename_data_block_plan(engine, DataBlockKey { kind: DataBlockKind::Scene, id }, name),
        RowTarget::ViewLayer(index) => {
            PressPlan::of_action(DataAction::RenameViewLayer { index: Some(index), name: name.to_owned() })
        }
        RowTarget::ObjectData(object) => match object_data_block(engine, PartId(object)) {
            Some(object_data) => rename_data_block_plan(engine, object_data, name),
            None => PressPlan::default(),
        },
        RowTarget::Block(block) => rename_data_block_plan(engine, block, name),
        _ => PressPlan::default(),
    }
}

fn toggle_fake_user_plan(engine: &EngineSnapshot, row: &str) -> PressPlan {
    let RowTarget::Block(toggled) = parse_row_target(row) else { return PressPlan::default() };

    let Some(block) = listed_block_of(engine, toggled.kind, toggled.id) else {
        return PressPlan::default();
    };
    let Some(fake_user) = block.fake_user else { return PressPlan::default() };

    if toggled.kind == DataBlockKind::Mesh {
        return PressPlan::of_command(
            Command::SetMeshFakeUser { mesh: MeshId(toggled.id), fake_user: !fake_user },
            None,
        );
    }

    let Some(collection) = &block.property_collection else { return PressPlan::default() };

    let path = format!("{collection}[\"{}\"].use_fake_user", block.name);

    property_plan(engine, &path, &ShownValue::Flag(!fake_user))
}

fn drop_rows_plan(
    engine: &EngineSnapshot,
    view: &OutlinerViewRequest,
    dragged: &str,
    over: Option<&str>,
    fraction: f64,
    modifiers: OutlinerDropModifiers,
) -> PressPlan {
    let read = OutlinerRead::OutlinerDragItems { view: view.clone(), path: dragged.to_owned() };
    let OutlinerAnswer::DragItems { items } = answer_outliner_read(engine, read) else { return PressPlan::default() };

    if items.is_empty() {
        return PressPlan::default();
    }

    let mut plan = PressPlan::of_action(DataAction::OutlinerDragRows { view: view.clone(), path: dragged.to_owned() });

    plan.act(DataAction::OutlinerDropItems {
        view: view.clone(),
        items,
        over: over.map(str::to_owned),
        fraction,
        modifiers,
    });

    plan
}

fn icon_member_element(member: &str) -> Option<OutlinerRowElement> {
    let (kind, id) = member.split_once('.')?;
    let id = id.parse::<u64>().ok()?;

    match kind {
        "object" => Some(OutlinerRowElement::Object(PartId(id))),
        "collection" => Some(OutlinerRowElement::Collection(CollectionId(id))),
        _ => None,
    }
}

pub fn outliner_operator_press(
    engine: &EngineSnapshot,
    operator: OutlinerOperator,
    view: &OutlinerViewRequest,
    area: &str,
) -> OutlinerPress {
    let own_selection = outliner_own_selection(engine, area);

    if !own_selection.uses_sync_select
        && let Some(press) = own_selection_press(&operator, view, area)
    {
        return press;
    }

    let plan = match operator {
        OutlinerOperator::SyncSelection => PressPlan::of_action(ProductionAction::OutlinerSyncSelectionSet {
            area: area.to_owned(),
            use_sync_select: !own_selection.uses_sync_select,
        }),
        OutlinerOperator::Activate { row, flags } => activate_row_plan(engine, &row, flags, view),
        OutlinerOperator::DeselectAll => PressPlan::of_action(DataAction::OutlinerRowClick {
            view: view.clone(),
            path: None,
            extend: false,
            range: false,
        }),
        OutlinerOperator::SelectAll { inverts } => {
            PressPlan::of_action(DataAction::OutlinerSelectEveryRow { view: view.clone(), inverts })
        }
        OutlinerOperator::OpenClose { .. } | OutlinerOperator::RefreshView | OutlinerOperator::MenuPick { .. } => {
            PressPlan::default()
        }
        OutlinerOperator::Restrict { row, column, spread } => restrict_row_plan(engine, &row, column, spread),
        OutlinerOperator::Rename { row, name } => rename_row_plan(engine, &row, &name),
        OutlinerOperator::ToggleFakeUser { row } => toggle_fake_user_plan(engine, &row),
        OutlinerOperator::ToggleLock { row } => toggle_lock_plan(engine, &row),
        OutlinerOperator::ToggleEditMode { row, extend } => match parse_row_target(&row) {
            RowTarget::Object(part) => {
                PressPlan::of_action(DataAction::OutlinerToggleEditMode { part, extend: Some(extend) })
            }
            _ => PressPlan::default(),
        },
        OutlinerOperator::ActivateIconMember { member, extend } => match icon_member_element(&member) {
            Some(row) => PressPlan::of_action(DataAction::OutlinerClick { row: Some(row), extend }),
            None => PressPlan::default(),
        },
        OutlinerOperator::RightClick { row } => {
            PressPlan::of_action(DataAction::OutlinerRightClick { view: view.clone(), path: row })
        }
        OutlinerOperator::SelectBox { mode, rows } => {
            let elements: Vec<OutlinerRowElement> =
                rows.iter().filter_map(|row| row_element(&parse_row_target(row))).collect();
            let mode = match mode {
                BoxSelectMode::Set => RegionSelect::Set,
                BoxSelectMode::Add => RegionSelect::Add,
                BoxSelectMode::Subtract => RegionSelect::Subtract,
            };

            PressPlan::of_action(DataAction::OutlinerSelectBox { rows: elements, mode })
        }
        OutlinerOperator::Drop { dragged, over, fraction_permille, flags } => {
            let modifiers = OutlinerDropModifiers {
                parents: flags.parents,
                links: flags.links,
                drops_transform: flags.drops_transform,
            };

            drop_rows_plan(engine, view, &dragged, over.as_deref(), f64::from(fraction_permille) / 1000.0, modifiers)
        }
        OutlinerOperator::OverrideEditableToggle { row } => match override_targets(&parse_row_target(&row)).first() {
            Some(target) => PressPlan::of_action(LibraryAction::LibIdOverrideEditableToggle { target: *target }),
            None => PressPlan::default(),
        },
        OutlinerOperator::NewCollection => {
            PressPlan::of_action(CollectionAction::NewCollection { name: None, parent: None, nested: None })
        }
        OutlinerOperator::PurgeUnused => PressPlan::of_action(DataAction::PurgeUnusedData {
            do_local_ids: None,
            do_linked_ids: None,
            do_recursive: None,
        }),
    };

    OutlinerPress::Plan(plan)
}
