use crate::outliner::outliner_operator::OutlinerColumn;
use crate::outliner::outliner_operator::RestrictionSpread;
use crate::outliner::outliner_row_targets::RowTarget;
use crate::outliner::outliner_row_targets::parse_row_target;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::restriction_columns::RestrictionColumn;
use melyth_action_values::document::scene_id::SceneId;
use melyth_action_values::rigging::collection::CollectionId;
use melyth_action_values::rigging::part_selection::OutlinerRowElement;
use melyth_actions::data::DataAction;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::object_row_facts::ObjectRowFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn scene_of_path(path: &str) -> Option<SceneId> {
    path.split('/').find_map(|key| match parse_row_target(key) {
        RowTarget::Scene(id) => Some(SceneId(id)),
        _ => None,
    })
}

pub fn restriction_column_of(column: OutlinerColumn) -> Option<RestrictionColumn> {
    match column {
        OutlinerColumn::Exclude => Some(RestrictionColumn::Exclude),
        OutlinerColumn::Selectable => Some(RestrictionColumn::Selectable),
        OutlinerColumn::Hide => Some(RestrictionColumn::Hide),
        OutlinerColumn::DisableInViewports => Some(RestrictionColumn::DisableInViewports),
        OutlinerColumn::DisableInRenders => Some(RestrictionColumn::DisableInRenders),
        OutlinerColumn::Holdout | OutlinerColumn::IndirectOnly => None,
    }
}

pub fn row_element(target: &RowTarget) -> Option<OutlinerRowElement> {
    match target {
        RowTarget::Object(id) | RowTarget::StoredObject(id) | RowTarget::ObjectData(id) => {
            Some(OutlinerRowElement::Object(PartId(*id)))
        }
        RowTarget::Pose(id)
        | RowTarget::BoneCollections(id)
        | RowTarget::Constraints { object: id, .. }
        | RowTarget::Constraint { object: id, .. } => Some(OutlinerRowElement::Object(PartId(*id))),
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => {
            Some(OutlinerRowElement::Collection(CollectionId(*id)))
        }
        _ => None,
    }
}

fn restricts_object(column: RestrictionColumn, object: &ObjectRowFacts) -> bool {
    match column {
        RestrictionColumn::Exclude => false,
        RestrictionColumn::Selectable => object.is_unselectable,
        RestrictionColumn::Hide => object.is_hidden,
        RestrictionColumn::DisableInViewports => object.is_disabled_in_viewports,
        RestrictionColumn::DisableInRenders => object.is_disabled_in_renders,
    }
}

pub fn restrict_object_plan(
    engine: &EngineSnapshot,
    part: u64,
    column: RestrictionColumn,
    spread: RestrictionSpread,
) -> PressPlan {
    let restricted = !engine.object_row_facts(PartId(part)).is_some_and(|object| restricts_object(column, &object));

    if spread == RestrictionSpread::Children {
        return PressPlan::of_action(DataAction::SetObjectRestrictionWithChildren { part, column, restricted });
    }

    match column.part_command(PartId(part), restricted) {
        Some(command) => PressPlan::of_command(command, None),
        None => PressPlan::default(),
    }
}

pub fn restrict_collection_plan(
    engine: &EngineSnapshot,
    collection: u64,
    column: RestrictionColumn,
    spread: RestrictionSpread,
) -> PressPlan {
    let id = CollectionId(collection);
    let found = engine.collection(id);
    let restricted = !found.is_some_and(|shown| column.restricts(shown));

    match spread {
        RestrictionSpread::Isolate => {
            PressPlan::of_action(DataAction::IsolateCollection { collection, column: Some(column), extend: None })
        }
        RestrictionSpread::Children => {
            PressPlan::of_action(DataAction::SetCollectionRestrictionInside { collection, column, restricted })
        }
        RestrictionSpread::Row => {
            let previously_excluded = found.is_some_and(|shown| shown.previously_excluded);
            let command = column.restriction_command(id, restricted, previously_excluded);

            PressPlan::of_command(command, None)
        }
    }
}

pub fn toggle_lock_plan(engine: &EngineSnapshot, row: &str) -> PressPlan {
    let RowTarget::Object(id) = parse_row_target(row) else { return PressPlan::default() };
    let Some(locked) = engine.object_row_facts(PartId(id)).map(|object| object.is_locked) else {
        return PressPlan::default();
    };

    PressPlan::of_command(Command::SetPartLocked { id: PartId(id), locked: !locked }, None)
}
