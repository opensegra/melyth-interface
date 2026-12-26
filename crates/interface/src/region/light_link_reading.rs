use melyth_action_values::document::object_links::LightLinkState;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoiceWord, OperatorChoice};
use melyth_actions::object::object_actions::object_action::ObjectAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::{LightLinkList, LightLinkRow, PartLists};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::light_link_rows::{LIGHT_LINK_PREFIX, LIGHT_RECEIVERS, SHADOW_BLOCKERS};
use crate::panels::properties_content::ListContent;
use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

fn list_content(links: &LightLinkList) -> ListContent {
    ListContent {
        rows: links.rows.iter().map(|row| row.name.clone()).collect(),
        icons: links.rows.iter().map(|row| row.member.icon().to_owned()).collect(),
        ..ListContent::default()
    }
}

pub fn light_link_lists_of(found: &PartLists) -> Vec<(String, ListContent)> {
    [(LIGHT_RECEIVERS, &found.light_receivers), (SHADOW_BLOCKERS, &found.shadow_blockers)]
        .into_iter()
        .filter_map(|(list, links)| Some((list.to_owned(), list_content(links.as_ref()?))))
        .collect()
}

fn place_of(path: &str) -> Option<(&str, usize)> {
    let (list, index) = path.strip_prefix(LIGHT_LINK_PREFIX)?.split_once('.')?;

    Some((list, index.parse().ok()?))
}

fn link_at(engine: &dyn SnapshotReads, list: &str, index: usize) -> Option<(u64, LightLinkRow)> {
    let found = engine.part_lists(engine.active_part()?);
    let links = match list {
        LIGHT_RECEIVERS => found.light_receivers,
        SHADOW_BLOCKERS => found.shadow_blockers,
        _ => None,
    }?;

    Some((links.collection, links.rows.into_iter().nth(index)?))
}

pub fn light_link_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let (list, index) = place_of(path)?;
    let (_, row) = link_at(engine, list, index)?;

    Some(settable_row(ShownValue::Flag(row.state == LightLinkState::Include), PropertyControl::Toggle))
}

pub fn light_link_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let (list, index) = place_of(path)?;
    let ShownValue::Flag(includes) = shown else { return None };
    let (collection, row) = link_at(engine, list, index)?;
    let link_state = if *includes { LightLinkState::Include } else { LightLinkState::Exclude };

    Some(Action::Object(ObjectAction::SetLightLinkState { collection, member: row.member, link_state }))
}

pub fn light_link_unlink_request(
    engine: &dyn SnapshotReads,
    operator: OperatorId,
    choice: &OperatorChoice,
) -> Option<Action> {
    if operator != OperatorId::OBJECT_LIGHT_LINKING_UNLINK_FROM_COLLECTION {
        return None;
    }

    let index = choice.number_of(ChoiceWord::Index)? as usize;
    let (collection, row) = link_at(engine, choice.first_name()?, index)?;

    Some(Action::Object(ObjectAction::LightLinkingUnlink { collection, member: row.member }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::document::object_links::LightLinkMember;

    #[test]
    fn a_state_path_names_its_list_and_row() {
        assert_eq!(place_of("light_link.shadow_blockers.3"), Some((SHADOW_BLOCKERS, 3)));
        assert_eq!(place_of("stroke_layer_mask.3.hide"), None);
    }

    #[test]
    fn each_linked_collection_is_a_list_with_its_member_icons() {
        let found = PartLists {
            shadow_blockers: Some(LightLinkList {
                collection: 5,
                rows: vec![LightLinkRow {
                    name: "Wall".to_owned(),
                    member: LightLinkMember::Object { id: 8 },
                    state: LightLinkState::Exclude,
                }],
            }),
            ..PartLists::default()
        };
        let lists = light_link_lists_of(&found);

        assert_eq!(lists.len(), 1);
        assert_eq!(lists[0].0, SHADOW_BLOCKERS);
        assert_eq!(lists[0].1.rows, ["Wall"]);
        assert_eq!(lists[0].1.icons, ["OBJECT_DATA"]);
    }
}
