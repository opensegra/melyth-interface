use crate::outliner::outliner_menus::MenuTargets;
use crate::outliner::outliner_outcome::OutlinerReplyOutcome;
use crate::outliner::outliner_own_selection::OutlinerOwnSelection;
use crate::outliner::outliner_pick::OutlinerPick;
use crate::outliner::outliner_row_targets::RowTarget;
use crate::outliner::outliner_view_state::OutlinerViewOpening;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::data::{CollectionAction, DataAction};
use melyth_actions::press_plan::PressPlan;

pub const NO_COLOR_TAG: &str = "none";

pub fn applied(flag: bool) -> OutlinerReplyOutcome {
    OutlinerReplyOutcome::Applied(flag)
}

pub fn visibility_of(operator: OperatorId) -> Option<(bool, bool)> {
    match operator {
        OperatorId::OUTLINER_COLLECTION_SHOW => Some((true, false)),
        OperatorId::OUTLINER_COLLECTION_SHOW_INSIDE => Some((true, true)),
        OperatorId::OUTLINER_COLLECTION_HIDE => Some((false, false)),
        OperatorId::OUTLINER_COLLECTION_HIDE_INSIDE => Some((false, true)),
        _ => None,
    }
}

pub fn opening_of(pick: &OutlinerPick) -> Option<OutlinerViewOpening> {
    let opening = match pick.operator {
        OperatorId::OUTLINER_SHOW_ACTIVE => OutlinerViewOpening::ShowActive,
        OperatorId::OUTLINER_EXPANDED_TOGGLE => OutlinerViewOpening::ExpandedToggle,
        OperatorId::OUTLINER_SHOW_HIERARCHY => OutlinerViewOpening::ShowHierarchy,
        OperatorId::OUTLINER_SHOW_ONE_LEVEL => {
            OutlinerViewOpening::OneLevel { opens: !pick.choice.names(ChoiceWord::NoOpen) }
        }
        _ => return None,
    };

    Some(opening)
}

pub fn own_selection_targets(own_selection: &OutlinerOwnSelection) -> Option<(Vec<u64>, Vec<u64>)> {
    if own_selection.uses_sync_select {
        return None;
    }

    let objects = own_selection.objects.iter().copied().collect();
    let collections = own_selection.collections.iter().copied().collect();

    Some((objects, collections))
}

pub fn each_collection_action_plan(collections: &[u64], action_of: impl Fn(u64) -> DataAction) -> PressPlan {
    let mut plan = PressPlan::default();

    for collection in collections {
        plan.act(action_of(*collection));
    }

    plan
}

pub fn new_collection_plan(target: &RowTarget) -> PressPlan {
    let (parent, nested) = match target {
        RowTarget::Collection(id) | RowTarget::StoredCollection(id) => (Some(*id), None),
        RowTarget::SceneCollection => (None, Some(false)),
        _ => (None, None),
    };

    PressPlan::of_action(CollectionAction::NewCollection { name: None, parent, nested })
}

pub fn unlink_plan(target: &RowTarget, targets: &MenuTargets) -> PressPlan {
    match target {
        RowTarget::Object(id) | RowTarget::StoredObject(id) => {
            PressPlan::of_action(DataAction::OutlinerUnlinkObjects { clicked: *id })
        }
        RowTarget::Block(block) if block.kind == DataBlockKind::Object => {
            PressPlan::of_action(DataAction::OutlinerUnlinkObjects { clicked: block.id })
        }
        _ => PressPlan::of_action(DataAction::UnlinkCollections { collections: targets.collections.clone() }),
    }
}
