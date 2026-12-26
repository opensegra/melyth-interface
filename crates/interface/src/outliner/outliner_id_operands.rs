use melyth_action_values::asset_catalog::data_block::{AssetDataBlock, AssetIdType};
use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::operator_connection::operator_values::{NamedValue, OperatorValue};
use melyth_action_values::rigging::collection::CollectionId;
use melyth_actions::actions_asset::asset_action::AssetAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::press_plan::PressPlan;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::outliner::outliner_file_rows::listed_block_of;
use crate::outliner::outliner_menus::MenuTargets;
use crate::outliner::outliner_pick::OutlinerPick;
use crate::outliner::outliner_row_targets::RowTarget;

pub fn is_make_local(pick: &OutlinerPick) -> bool {
    pick.is(OperatorId::OUTLINER_ID_OPERATION, &[ChoiceWord::Local])
}

pub fn chosen_blocks(target: &RowTarget, targets: &MenuTargets) -> Vec<DataBlockKey> {
    if let RowTarget::Block(block) = target
        && !matches!(block.kind, DataBlockKind::Object | DataBlockKind::Collection)
    {
        return vec![*block];
    }

    let objects = targets.objects.iter().map(|id| DataBlockKey { kind: DataBlockKind::Object, id: *id });
    let collections = targets.collections.iter().map(|id| DataBlockKey { kind: DataBlockKind::Collection, id: *id });

    objects.chain(collections).collect()
}

fn asset_block(block: DataBlockKey) -> Option<AssetDataBlock> {
    let id_type = match block.kind {
        DataBlockKind::Action => AssetIdType::Action,
        DataBlockKind::Brush => AssetIdType::Brush,
        DataBlockKind::Collection => AssetIdType::Collection,
        DataBlockKind::Material => AssetIdType::Material,
        DataBlockKind::NodeTree => AssetIdType::NodeTree,
        DataBlockKind::Object => AssetIdType::Object,
        DataBlockKind::Scene => AssetIdType::Scene,
        DataBlockKind::World => AssetIdType::World,
        _ => return None,
    };

    Some(AssetDataBlock { id_type, id: block.id })
}

pub fn offers_id_operand(pick: &OutlinerPick, target: &RowTarget, targets: &MenuTargets) -> Option<bool> {
    let blocks = || chosen_blocks(target, targets).into_iter();

    match pick.operator {
        OperatorId::ASSET_MARK | OperatorId::ASSET_CLEAR => Some(blocks().any(|block| asset_block(block).is_some())),
        _ if is_make_local(pick) => Some(blocks().next().is_some()),
        _ => None,
    }
}

pub fn asset_plan(pick: &OutlinerPick, blocks: &[DataBlockKey]) -> Option<PressPlan> {
    let data_blocks: Vec<AssetDataBlock> = blocks.iter().copied().filter_map(asset_block).collect();
    let action = match pick.operator {
        OperatorId::ASSET_MARK => AssetAction::MarkAsAsset { data_blocks },
        OperatorId::ASSET_CLEAR => {
            AssetAction::ClearAsset { data_blocks, set_fake_user: Some(pick.choice.names(ChoiceWord::SetFakeUser)) }
        }
        _ => return None,
    };

    Some(PressPlan::of_action(Action::Asset(action)))
}

fn row_path(collection: &str, name: &str) -> String {
    let escaped = name.replace('\\', "\\\\").replace('"', "\\\"");

    format!("{collection}[\"{escaped}\"]")
}

fn block_path(engine: &dyn SnapshotReads, block: DataBlockKey) -> Option<String> {
    match block.kind {
        DataBlockKind::Object => engine.object_facts(PartId(block.id)).map(|object| row_path("objects", &object.name)),
        DataBlockKind::Collection => {
            engine.collection(CollectionId(block.id)).map(|collection| row_path("collections", &collection.name))
        }
        kind => {
            let listed = listed_block_of(engine, kind, block.id)?;

            Some(row_path(listed.property_collection.as_deref()?, &listed.name))
        }
    }
}

pub fn make_local_values(engine: &dyn SnapshotReads, blocks: &[DataBlockKey]) -> Vec<NamedValue> {
    let paths = blocks.iter().filter_map(|block| block_path(engine, *block)).collect();

    vec![
        NamedValue { name: "type".to_owned(), value: OperatorValue::Choice("LOCAL".to_owned()) },
        NamedValue { name: "paths".to_owned(), value: OperatorValue::Choices(paths) },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_actions::press_plan::PressStep;

    fn picked(key: &str) -> OutlinerPick {
        OutlinerPick::parse_pick(key).unwrap_or_else(|| panic!("{key} is a row of the Outliner"))
    }

    fn material() -> DataBlockKey {
        DataBlockKey { kind: DataBlockKind::Material, id: 7 }
    }

    #[test]
    fn asset_rows_act_on_the_chosen_blocks_that_can_be_assets() {
        let mesh = DataBlockKey { kind: DataBlockKind::Mesh, id: 3 };
        let cleared = |key: &str, blocks: &[DataBlockKey]| {
            let plan = asset_plan(&picked(key), blocks).unwrap_or_else(|| panic!("{key} is an asset row"));

            match &plan.steps[..] {
                [PressStep::Act(action)] => match &**action {
                    Action::Asset(AssetAction::ClearAsset { data_blocks, set_fake_user }) => {
                        (data_blocks.clone(), *set_fake_user)
                    }
                    _ => panic!("{key} clears assets"),
                },
                _ => panic!("{key} is one action"),
            }
        };
        let block = vec![AssetDataBlock { id_type: AssetIdType::Material, id: 7 }];

        assert_eq!(cleared("asset.clear", &[mesh, material()]), (block.clone(), Some(false)));
        assert_eq!(cleared("asset.clear.set_fake_user", &[material()]), (block, Some(true)));
        assert!(asset_plan(&picked("outliner.id_operation.local"), &[material()]).is_none());
    }

    #[test]
    fn a_name_with_a_quote_stays_one_address() {
        assert_eq!(row_path("materials", "a\"b"), "materials[\"a\\\"b\"]");
    }

    #[test]
    fn make_local_is_told_from_the_other_block_rows() {
        assert!(is_make_local(&picked("outliner.id_operation.local")));
        assert!(!is_make_local(&picked("outliner.id_operation.single")));
    }
}
