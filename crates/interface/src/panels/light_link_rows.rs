use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, ChoiceWord, OperatorChoice};

use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::{ListContent, PropertiesContent};
use crate::panels::repeated_rows::choose_operators;
use crate::panels::row_look::RowLook;
use crate::panels::tree_rows::{boxed_rows, flat_row, icon_toggle, name_button};

pub const LIGHT_RECEIVERS: &str = "light_receivers";
pub const SHADOW_BLOCKERS: &str = "shadow_blockers";
pub const LIGHT_LINK_PREFIX: &str = "light_link.";

const LEAST_ROWS: usize = 5;
const STATE_ICON: &str = "CHECKBOX_DEHLT";
const LIGHT_LINK_PANELS: [(&str, &str); 2] =
    [("OBJECT_PT_light_linking", LIGHT_RECEIVERS), ("OBJECT_PT_shadow_linking", SHADOW_BLOCKERS)];

pub fn light_link_list_of(panel_id: &str) -> Option<&'static str> {
    LIGHT_LINK_PANELS.iter().find(|(panel, _)| *panel == panel_id).map(|(_, list)| *list)
}

pub fn is_light_link_list(list: &str) -> bool {
    LIGHT_LINK_PANELS.iter().any(|(_, found)| *found == list)
}

fn link_row(list: &str, content: &ListContent, index: usize, name: &str) -> PanelRow {
    let look = RowLook::PLAIN.pressed(content.active == Some(index));
    let icon = content.icons.get(index).map(String::as_str);
    let state = format!("{LIGHT_LINK_PREFIX}{list}.{index}");

    flat_row(vec![
        name_button(list, index, (name, icon), look),
        icon_toggle(state, "Link this object or collection, or leave it out", STATE_ICON, true),
    ])
}

pub fn light_link_node(panel_id: &str, content: &PropertiesContent) -> Option<PanelRow> {
    let list = light_link_list_of(panel_id)?;
    let found = content.list(list)?;
    let rows = found.rows.iter().enumerate().map(|(index, name)| link_row(list, found, index, name)).collect();

    Some(boxed_rows(rows, LEAST_ROWS))
}

pub fn choose_unlinked_row(panel_id: &str, rows: &mut [PanelRow], content: &PropertiesContent) {
    let Some(list) = light_link_list_of(panel_id) else { return };
    let Some(active) = content.list(list).and_then(|found| found.active) else { return };

    choose_operators(rows, &|operator| {
        (operator == OperatorId::OBJECT_LIGHT_LINKING_UNLINK_FROM_COLLECTION).then(|| {
            OperatorChoice::of_parts(vec![
                ChoicePart::Text(list.to_owned()),
                ChoicePart::Number { word: ChoiceWord::Index, number: active as f64 },
            ])
        })
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::content_panels::panels_with_content;
    use std::collections::BTreeMap;

    fn drawn(active: Option<usize>) -> String {
        let content = PropertiesContent {
            tables: vec![("object".to_owned(), "object".to_owned())].into(),
            lists: BTreeMap::from([(
                LIGHT_RECEIVERS.to_owned(),
                ListContent {
                    rows: vec!["Lamp".to_owned(), "Props".to_owned()],
                    active,
                    icons: vec!["OBJECT_DATA".to_owned(), "OUTLINER_COLLECTION".to_owned()],
                    ..ListContent::default()
                },
            )]),
            ..PropertiesContent::default()
        };
        let panels = panels_with_content("object", &content);

        format!("{:?}", panels.iter().find(|panel| panel.id == "OBJECT_PT_light_linking").map(|panel| &panel.body))
    }

    #[test]
    fn the_list_shows_each_member_with_its_state() {
        let drawn = drawn(None);

        assert!(drawn.contains("light_link.light_receivers.1"));
        assert!(drawn.contains("OUTLINER_COLLECTION"));
        assert!(!drawn.contains("Number { word: Index"));
    }

    #[test]
    fn the_remove_button_names_the_active_member() {
        assert!(drawn(Some(1)).contains("Number { word: Index, number: 1.0 }"));
    }
}
