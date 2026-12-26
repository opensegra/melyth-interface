use melyth_action_values::animation_core_values::keying_set_operations::KeyingSetOperation;
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::data_block_users::SingleUserScope;
use melyth_action_values::document::mesh_id::MeshId;
use melyth_action_values::document::preferences::restriction_columns::RestrictionColumn;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::operator_connection::operator_values::NamedValue;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::actions_library::library_action::{
    LibraryAction, LibraryOperationType, LibraryOverrideOperationType, LibraryOverrideTroubleshootType,
    LibrarySelectionSet,
};
use melyth_actions::data::DataAction;
use melyth_actions::object::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::outliner_view::OutlinerView;
use melyth_actions::outliner_view::outliner_settings::OutlinerViewRequest;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;

use crate::outliner::outliner_area_request::OutlinerAreaRequest;
use crate::outliner::outliner_file_rows::blocks_of_kind;
use crate::outliner::outliner_id_operands::{asset_plan, chosen_blocks, is_make_local, make_local_values};
use crate::outliner::outliner_library_commands::{override_targets, rna_path_of, selection_set_of};
use crate::outliner::outliner_menu_commands::{
    NO_COLOR_TAG, each_collection_action_plan, new_collection_plan, opening_of, own_selection_targets, unlink_plan,
    visibility_of,
};
use crate::outliner::outliner_menus::{
    data_block_kind_of, linked_block_of, linked_data_block, menu_targets, remap_target,
};
use crate::outliner::outliner_outcome::OutlinerReplyOutcome;
use crate::outliner::outliner_pick::OutlinerPick;
use crate::outliner::outliner_press_plans::outliner_own_selection;
use crate::outliner::outliner_project_libraries::{listed_libraries, listed_overrides};
use crate::outliner::outliner_row_targets::{RowTarget, clicked_linked_block, parse_row_target, relocatable_library};
use crate::outliner::outliner_view_rows::open_changes_of;
use crate::region::property_press::property_action_of;

pub enum OutlinerMenuPress {
    Outcome(OutlinerReplyOutcome),
    Plan(PressPlan),
    Walk { plan: PressPlan, reveal: OutlinerAreaRequest },
    Operator { operator: OperatorId, named: Vec<NamedValue> },
    RelocateLibrary { library: String, filepath: String },
    RelocateLinkedBlock { target: DataBlockKey, filepath: String },
}

fn linked_block_relocation(engine: &dyn SnapshotReads, target: &RowTarget) -> Option<OutlinerMenuPress> {
    let linked = clicked_linked_block(engine, target).filter(|linked| !linked.is_indirect)?;
    let library = listed_libraries(engine).into_iter().find(|library| library.id == linked.library)?;

    Some(OutlinerMenuPress::RelocateLinkedBlock { target: linked.key, filepath: library.filepath })
}

fn library_names(engine: &dyn SnapshotReads, target: &RowTarget) -> Vec<String> {
    let RowTarget::Library(id) = target else { return Vec::new() };

    listed_libraries(engine).into_iter().filter(|library| library.id == *id).map(|library| library.name).collect()
}

fn lib_operation_plan(engine: &dyn SnapshotReads, word: Option<ChoiceWord>, target: &RowTarget) -> PressPlan {
    let libraries = library_names(engine, target);
    let operation = match word {
        Some(ChoiceWord::Delete) => LibraryOperationType::Delete,
        Some(ChoiceWord::Reload) => LibraryOperationType::Reload,
        _ => return PressPlan::default(),
    };

    if libraries.is_empty() {
        return PressPlan::default();
    }

    PressPlan::of_action(LibraryAction::OutlinerLibOperation { operation: Some(operation), libraries, filepath: None })
}

fn override_operation_plan(words: &[ChoiceWord], target: &RowTarget) -> PressPlan {
    let [operation, set] = words else { return PressPlan::default() };
    let Some(selection_set) = selection_set_of(*set) else { return PressPlan::default() };

    let operation = match operation {
        ChoiceWord::Make => LibraryOverrideOperationType::OverrideLibraryCreateHierarchy,
        ChoiceWord::Reset => LibraryOverrideOperationType::OverrideLibraryReset,
        ChoiceWord::Clear => LibraryOverrideOperationType::OverrideLibraryClearSingle,
        _ => return PressPlan::default(),
    };
    let targets = override_targets(target);

    if targets.is_empty() {
        return PressPlan::default();
    }

    PressPlan::of_action(LibraryAction::OutlinerLiboverrideOperation {
        operation: Some(operation),
        selection_set: Some(selection_set),
        targets,
    })
}

fn troubleshoot_operation_plan(word: Option<ChoiceWord>, target: &RowTarget) -> PressPlan {
    let operation = match word {
        Some(ChoiceWord::Resync) => LibraryOverrideTroubleshootType::OverrideLibraryResyncHierarchy,
        Some(ChoiceWord::ResyncEnforce) => LibraryOverrideTroubleshootType::OverrideLibraryResyncHierarchyEnforce,
        Some(ChoiceWord::Delete) => LibraryOverrideTroubleshootType::OverrideLibraryDeleteHierarchy,
        _ => return PressPlan::default(),
    };
    let targets = override_targets(target);

    if targets.is_empty() {
        return PressPlan::default();
    }

    PressPlan::of_action(LibraryAction::OutlinerLiboverrideTroubleshootOperation {
        operation: Some(operation),
        selection_set: Some(LibrarySelectionSet::Selected),
        targets,
    })
}

fn property_remove_plan(engine: &dyn SnapshotReads, target: &RowTarget) -> PressPlan {
    let RowTarget::OverrideProperty { block: target, index } = target else { return PressPlan::default() };

    let rna_path = listed_overrides(engine)
        .into_iter()
        .find(|block| block.key == *target)
        .and_then(|block| block.properties.get(*index).map(|property| property.rna_path.clone()));
    let Some(rna_path) = rna_path else { return PressPlan::default() };

    PressPlan::of_action(LibraryAction::OutlinerLiboverridePropertyRemove {
        target: *target,
        rna_paths: vec![rna_path],
    })
}

fn keying_or_driver_plan(operator: OperatorId, target: &RowTarget) -> Option<PressPlan> {
    let path = rna_path_of(target)?;
    let property = || PropertyPath::try_from(path.to_owned()).ok();
    let action: Action = match operator {
        OperatorId::OUTLINER_KEYINGSET_ADD_SELECTED => {
            let Some(path) = property() else { return Some(PressPlan::default()) };

            AnimationAction::EditKeyingSets { operation: KeyingSetOperation::AddProperty { path, all: true } }.into()
        }
        OperatorId::OUTLINER_KEYINGSET_REMOVE_SELECTED => {
            let Some(path) = property() else { return Some(PressPlan::default()) };

            AnimationAction::EditKeyingSets { operation: KeyingSetOperation::RemoveProperty { path } }.into()
        }
        OperatorId::OUTLINER_DRIVERS_ADD_SELECTED => {
            AnimationAction::AddDrivers { path: path.to_owned(), all: true, with_variable: true }.into()
        }
        OperatorId::OUTLINER_DRIVERS_DELETE_SELECTED => {
            AnimationAction::RemoveDrivers { path: path.to_owned(), all: true }.into()
        }
        _ => return None,
    };

    Some(PressPlan::of_action(action))
}

fn library_pick_plan(engine: &dyn SnapshotReads, pick: &OutlinerPick, target: &RowTarget) -> Option<PressPlan> {
    let words = pick.words();
    let plan = match pick.operator {
        OperatorId::OUTLINER_LIB_OPERATION => lib_operation_plan(engine, words.first().copied(), target),
        OperatorId::OUTLINER_LIBOVERRIDE_OPERATION => override_operation_plan(&words, target),
        OperatorId::OUTLINER_LIBOVERRIDE_TROUBLESHOOT_OPERATION => {
            troubleshoot_operation_plan(words.first().copied(), target)
        }
        OperatorId::OUTLINER_LIBOVERRIDE_PROPERTY_REMOVE => property_remove_plan(engine, target),
        operator => return keying_or_driver_plan(operator, target),
    };

    Some(plan)
}

pub fn offers_library_pick(pick: &OutlinerPick, target: &RowTarget) -> Option<bool> {
    match pick.operator {
        OperatorId::OUTLINER_LIB_OPERATION => Some(matches!(target, RowTarget::Library(_))),
        OperatorId::OUTLINER_LIBOVERRIDE_OPERATION | OperatorId::OUTLINER_LIBOVERRIDE_TROUBLESHOOT_OPERATION => {
            Some(!override_targets(target).is_empty())
        }
        OperatorId::OUTLINER_LIBOVERRIDE_PROPERTY_REMOVE => Some(matches!(target, RowTarget::OverrideProperty { .. })),
        OperatorId::OUTLINER_KEYINGSET_ADD_SELECTED
        | OperatorId::OUTLINER_KEYINGSET_REMOVE_SELECTED
        | OperatorId::OUTLINER_DRIVERS_ADD_SELECTED
        | OperatorId::OUTLINER_DRIVERS_DELETE_SELECTED => Some(rna_path_of(target).is_some()),
        _ => None,
    }
}

fn fake_user_plan(engine: &dyn SnapshotReads, target: &RowTarget, fake_user: bool) -> PressPlan {
    let (kind, id) = match target {
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => (DataBlockKind::Collection, *id),
        RowTarget::Block(block) => (block.kind, block.id),
        _ => return PressPlan::default(),
    };

    if kind == DataBlockKind::Mesh {
        return PressPlan::of_command(Command::SetMeshFakeUser { mesh: MeshId(id), fake_user }, None);
    }

    let path = if kind == DataBlockKind::Collection {
        engine
            .collection(CollectionId(id))
            .map(|collection| format!("collections[\"{}\"].use_fake_user", collection.name))
    } else {
        blocks_of_kind(engine, kind).into_iter().find(|block| block.id == id).and_then(|block| {
            block.property_collection.as_ref().map(|owner| format!("{owner}[\"{}\"].use_fake_user", block.name))
        })
    };
    let action = path.and_then(|path| property_action_of(engine, &path, &ShownValue::Flag(fake_user), None));

    action.map_or_else(PressPlan::default, PressPlan::of_action)
}

fn remap_plan(engine: &dyn SnapshotReads, target: &RowTarget, to: u64) -> PressPlan {
    let Some(from) = linked_block_of(engine, target) else { return PressPlan::default() };

    let Some(to) = linked_data_block(DataBlockKey { kind: data_block_kind_of(from), id: to }) else {
        return PressPlan::default();
    };

    PressPlan::of_action(DataAction::RemapUsers { from, to })
}

fn collection_change_plan(pick: &OutlinerPick, collections: &[u64]) -> Option<PressPlan> {
    let operator = pick.operator;
    let plan = match Some(operator) {
        Some(OperatorId::OUTLINER_COLLECTION_DUPLICATE) | Some(OperatorId::OUTLINER_COLLECTION_DUPLICATE_LINKED) => {
            let linked = operator == OperatorId::OUTLINER_COLLECTION_DUPLICATE_LINKED;

            each_collection_action_plan(collections, |collection| DataAction::DuplicateCollection {
                collection,
                linked: Some(linked),
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_OBJECTS_SELECT)
        | Some(OperatorId::OUTLINER_COLLECTION_OBJECTS_DESELECT) => {
            let deselect = operator == OperatorId::OUTLINER_COLLECTION_OBJECTS_DESELECT;

            each_collection_action_plan(collections, |collection| DataAction::SelectCollectionObjects {
                collection,
                deselect: Some(deselect),
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_INSTANCE) => {
            PressPlan::of_action(DataAction::InstanceCollectionsToScene { collections: collections.to_vec() })
        }
        Some(OperatorId::OUTLINER_COLLECTION_LINK) => {
            PressPlan::of_action(DataAction::LinkCollectionsToScene { collections: collections.to_vec() })
        }
        Some(OperatorId::OUTLINER_COLLECTION_ISOLATE) => match collections.first() {
            Some(collection) => PressPlan::of_action(DataAction::IsolateCollection {
                collection: *collection,
                column: Some(RestrictionColumn::Hide),
                extend: None,
            }),
            None => PressPlan::default(),
        },
        Some(OperatorId::OUTLINER_COLLECTION_ENABLE) | Some(OperatorId::OUTLINER_COLLECTION_DISABLE) => {
            PressPlan::of_action(DataAction::SetCollectionsDisabled {
                collections: collections.to_vec(),
                render: false,
                disabled: operator == OperatorId::OUTLINER_COLLECTION_DISABLE,
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_ENABLE_RENDER) | Some(OperatorId::OUTLINER_COLLECTION_DISABLE_RENDER) => {
            PressPlan::of_action(DataAction::SetCollectionsDisabled {
                collections: collections.to_vec(),
                render: true,
                disabled: operator == OperatorId::OUTLINER_COLLECTION_DISABLE_RENDER,
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_EXCLUDE_SET) | Some(OperatorId::OUTLINER_COLLECTION_EXCLUDE_CLEAR) => {
            PressPlan::of_action(DataAction::ExcludeCollections {
                collections: collections.to_vec(),
                excluded: operator == OperatorId::OUTLINER_COLLECTION_EXCLUDE_SET,
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_HOLDOUT_SET) | Some(OperatorId::OUTLINER_COLLECTION_HOLDOUT_CLEAR) => {
            PressPlan::of_action(DataAction::SetCollectionsHoldout {
                collections: collections.to_vec(),
                holdout: operator == OperatorId::OUTLINER_COLLECTION_HOLDOUT_SET,
            })
        }
        Some(OperatorId::OUTLINER_COLLECTION_INDIRECT_ONLY_SET)
        | Some(OperatorId::OUTLINER_COLLECTION_INDIRECT_ONLY_CLEAR) => {
            PressPlan::of_action(DataAction::SetCollectionsIndirectOnly {
                collections: collections.to_vec(),
                indirect_only: operator == OperatorId::OUTLINER_COLLECTION_INDIRECT_ONLY_SET,
            })
        }
        _ => {
            if let Some((visible, inside)) = visibility_of(operator) {
                return Some(PressPlan::of_action(DataAction::SetCollectionsVisible {
                    collections: collections.to_vec(),
                    visible,
                    inside: Some(inside),
                }));
            }

            if operator != OperatorId::OUTLINER_COLLECTION_COLOR_TAG_SET {
                return None;
            }

            let color_tag = named_variant(pick.choice.first_name().unwrap_or(NO_COLOR_TAG))?;

            PressPlan::of_action(DataAction::SetCollectionsColorTag { collections: collections.to_vec(), color_tag })
        }
    };

    Some(plan)
}

fn object_operation_plan(pick: &OutlinerPick, objects: &[u64]) -> Option<PressPlan> {
    if pick.operator != OperatorId::OUTLINER_OBJECT_OPERATION {
        return None;
    }

    let Some(operation) = pick.choice.first_name().and_then(named_variant) else {
        return Some(PressPlan::default());
    };

    Some(PressPlan::of_action(DataAction::OutlinerObjectOperation { operation, objects: objects.to_vec() }))
}

fn walk_press(
    engine: &dyn SnapshotReads,
    pick: &OutlinerPick,
    view: &OutlinerViewRequest,
) -> Option<OutlinerMenuPress> {
    if pick.operator != OperatorId::OUTLINER_SELECT_WALK {
        return None;
    }

    let widens = pick.choice.names(ChoiceWord::Extend);
    let Some(direction) = pick.choice.first_name().and_then(named_variant) else {
        return Some(OutlinerMenuPress::Plan(PressPlan::default()));
    };

    let facts = engine.outliner_facts();
    let (_, walked) = OutlinerView::of(&facts, view).walk(direction, widens);

    Some(OutlinerMenuPress::Walk {
        plan: PressPlan::of_action(DataAction::OutlinerWalkSelect { view: view.clone(), direction, widens }),
        reveal: OutlinerAreaRequest::Reveal {
            changes: open_changes_of(&walked.open_changes),
            scroll_to: walked.scroll_to,
        },
    })
}

pub fn outliner_menu_press(
    engine: &dyn SnapshotReads,
    pick: &OutlinerPick,
    row: Option<&str>,
    view: &OutlinerViewRequest,
    area: &str,
) -> OutlinerMenuPress {
    if let Some(opening) = opening_of(pick) {
        return OutlinerMenuPress::Outcome(OutlinerReplyOutcome::Area(OutlinerAreaRequest::Open(opening)));
    }
    if let Some(walked) = walk_press(engine, pick, view) {
        return walked;
    }

    let target = row.map_or(RowTarget::Unknown, parse_row_target);

    if pick.relocates_library() {
        return match relocatable_library(engine, &target) {
            Some(found) => OutlinerMenuPress::RelocateLibrary { library: found.name, filepath: found.filepath },
            None => OutlinerMenuPress::Outcome(OutlinerReplyOutcome::Applied(false)),
        };
    }
    if pick.relocates_linked_block() {
        return linked_block_relocation(engine, &target)
            .unwrap_or(OutlinerMenuPress::Outcome(OutlinerReplyOutcome::Applied(false)));
    }
    if let Some(plan) = library_pick_plan(engine, pick, &target) {
        return OutlinerMenuPress::Plan(plan);
    }

    let own_selection = outliner_own_selection(engine, area);
    let chosen = own_selection_targets(&own_selection);
    let named_objects = chosen.as_ref().map(|(objects, _)| objects.clone());
    let named_collections = chosen.as_ref().map(|(_, groups)| groups.clone());

    let id_operation = |word: ChoiceWord| pick.is(OperatorId::OUTLINER_ID_OPERATION, &[word]);
    let plan = match pick.operator {
        _ if id_operation(ChoiceWord::Rename) => {
            let outcome = match row {
                Some(row) => OutlinerReplyOutcome::Area(OutlinerAreaRequest::StartRename { row: row.to_owned() }),
                None => OutlinerReplyOutcome::Applied(false),
            };

            return OutlinerMenuPress::Outcome(outcome);
        }
        OperatorId::OUTLINER_COLLECTION_NEW => Some(new_collection_plan(&target)),
        _ if pick.is(OperatorId::OUTLINER_ID_COPY, &[]) || id_operation(ChoiceWord::Copy) => {
            Some(PressPlan::of_action(ObjectAction::CopyObjects {
                objects: named_objects.clone(),
                collections: named_collections.clone(),
            }))
        }
        _ if pick.is(OperatorId::OUTLINER_ID_PASTE, &[]) || id_operation(ChoiceWord::Paste) => {
            Some(PressPlan::of_action(ObjectAction::PasteObjects { select: None, active_collection: None }))
        }
        _ if pick.operator == OperatorId::OUTLINER_DELETE || id_operation(ChoiceWord::Delete) => {
            Some(PressPlan::of_action(DataAction::DeleteOutlinerSelection {
                hierarchy: Some(pick.choice.names(ChoiceWord::Hierarchy)),
                objects: named_objects.clone(),
                collections: named_collections.clone(),
            }))
        }
        OperatorId::OUTLINER_HIDE => Some(PressPlan::of_action(DataAction::OutlinerHide {
            objects: named_objects.clone(),
            collections: named_collections.clone(),
        })),
        OperatorId::OUTLINER_UNHIDE_ALL => Some(PressPlan::of_action(DataAction::OutlinerUnhideAll)),
        _ if id_operation(ChoiceWord::AddFake) => Some(fake_user_plan(engine, &target, true)),
        _ if id_operation(ChoiceWord::ClearFake) => Some(fake_user_plan(engine, &target, false)),
        _ if id_operation(ChoiceWord::Single) => Some(PressPlan::of_action(ObjectAction::MakeSingleUserObjects {
            scope: SingleUserScope::default(),
            objects: named_objects.clone(),
            object: Some(false),
            obdata: Some(true),
            material: None,
            animation: None,
            obdata_animation: None,
        })),
        _ if id_operation(ChoiceWord::SelectLinked) => Some(match linked_block_of(engine, &target) {
            Some(block) => PressPlan::of_action(DataAction::SelectUsers { block }),
            None => PressPlan::default(),
        }),
        _ => None,
    };
    if let Some(plan) = plan {
        return OutlinerMenuPress::Plan(plan);
    }
    if let Some(to) = remap_target(pick) {
        return OutlinerMenuPress::Plan(remap_plan(engine, &target, to));
    }

    let mut targets = menu_targets(engine, &target);

    if let Some((objects, collections)) = chosen {
        targets.objects = objects;
        targets.collections = collections;
    }

    let blocks = chosen_blocks(&target, &targets);

    if let Some(plan) = asset_plan(pick, &blocks) {
        return OutlinerMenuPress::Plan(plan);
    }
    if is_make_local(pick) {
        return OutlinerMenuPress::Operator { operator: pick.operator, named: make_local_values(engine, &blocks) };
    }
    if id_operation(ChoiceWord::Unlink) {
        return OutlinerMenuPress::Plan(unlink_plan(&target, &targets));
    }
    if let Some(plan) = object_operation_plan(pick, &targets.objects) {
        return OutlinerMenuPress::Plan(plan);
    }

    OutlinerMenuPress::Plan(collection_change_plan(pick, &targets.collections).unwrap_or_default())
}
