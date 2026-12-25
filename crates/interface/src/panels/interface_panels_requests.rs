use std::collections::HashMap;

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::panels::menu_hidden_operations::{hidden_operations_in, hidden_operations_of};
use crate::panels::operator_row_facts::{
    OperatorRowFacts, RegisteredOperator, RegisteredOperators, operator_row_facts_of,
};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::panel_subject::PanelSubject;
use crate::panels::recorded_tables::{
    operation_key_of_recorded_row, recorded_menu, recorded_panel, recorded_panels_of_tab, row_rules_of_recorded_rows,
};
use crate::panels::shown_panels::{ShownTabPanel, shown_recorded_panels_of};
use crate::panels::shown_rows::shown_rows_of;

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct PanelStateFacts {
    pub base: String,
    pub deviations: Vec<String>,
    pub scene_states: Vec<String>,
    pub shows_developer_extras: bool,
    pub shows_cycles_debug: bool,
    pub subject: Option<PanelSubject>,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShownMenuRow {
    pub index: usize,
    pub facts: OperatorRowFacts,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", rename_all = "snake_case")]
pub enum InterfacePanelsRequest {
    ShownPanelsOfTab {
        tab: String,
        states: PanelStateFacts,
        hidden_operations: Vec<String>,
    },
    ShownPanelRows {
        panels: Vec<String>,
        states: PanelStateFacts,
        hidden_operations: Vec<String>,
    },
    ShownMenuRows {
        menu: String,
        drawn_in_viewport: bool,
        states: PanelStateFacts,
        hidden_operations: Vec<String>,
        operators: Vec<RegisteredOperator>,
    },
    MenuHiddenOperations {
        menu: String,
        drawn_in_viewport: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect)]
#[serde(tag = "request", content = "reply", rename_all = "snake_case")]
pub enum InterfacePanelsReply {
    ShownPanelsOfTab(Vec<ShownTabPanel>),
    ShownPanelRows(Vec<ShownTabPanel>),
    ShownMenuRows(Vec<ShownMenuRow>),
    MenuHiddenOperations(Vec<String>),
}

fn state_context_of(states: &PanelStateFacts) -> PanelStateContext {
    let deviations: Vec<&str> = states.deviations.iter().map(String::as_str).collect();
    let scene_states: Vec<&str> = states.scene_states.iter().map(String::as_str).collect();

    PanelStateContext::of_recorded(&states.base, &deviations, &scene_states, states.subject.clone())
        .with_developer_extras(states.shows_developer_extras)
        .with_cycles_debug(states.shows_cycles_debug)
}

fn shown_panel_rows(panels: &[String], states: &PanelStateFacts, hidden_operations: &[String]) -> Vec<ShownTabPanel> {
    let states = state_context_of(states);

    panels
        .iter()
        .filter_map(|panel| recorded_panel(panel.as_str()))
        .flat_map(|found| {
            shown_recorded_panels_of(std::slice::from_ref(found), &states, &HashMap::new(), hidden_operations)
        })
        .collect()
}

fn shown_menu_rows(
    menu: &str,
    drawn_in_viewport: bool,
    states: &PanelStateFacts,
    hidden_operations: &[String],
    operators: &[RegisteredOperator],
) -> Vec<ShownMenuRow> {
    let Some(found) = recorded_menu(menu) else {
        return Vec::new();
    };

    let hidden = hidden_operations_in(menu, drawn_in_viewport, hidden_operations);
    let rules = row_rules_of_recorded_rows(&found.rows);
    let operators = RegisteredOperators::of(operators);

    shown_rows_of(&rules, &state_context_of(states), &HashMap::new(), &hidden)
        .into_iter()
        .filter_map(|index| {
            let row = found.rows.get(index)?;
            let operation = operation_key_of_recorded_row(row);
            let facts = operator_row_facts_of(&row.title, operation, row.arrives.as_deref(), &operators);

            Some(ShownMenuRow { index, facts })
        })
        .collect()
}

pub fn answer_interface_panels_request(request: InterfacePanelsRequest) -> InterfacePanelsReply {
    match request {
        InterfacePanelsRequest::ShownPanelsOfTab { tab, states, hidden_operations } => {
            InterfacePanelsReply::ShownPanelsOfTab(shown_recorded_panels_of(
                recorded_panels_of_tab(&tab),
                &state_context_of(&states),
                &HashMap::new(),
                &hidden_operations,
            ))
        }
        InterfacePanelsRequest::ShownPanelRows { panels, states, hidden_operations } => {
            InterfacePanelsReply::ShownPanelRows(shown_panel_rows(&panels, &states, &hidden_operations))
        }
        InterfacePanelsRequest::ShownMenuRows { menu, drawn_in_viewport, states, hidden_operations, operators } => {
            InterfacePanelsReply::ShownMenuRows(shown_menu_rows(
                &menu,
                drawn_in_viewport,
                &states,
                &hidden_operations,
                &operators,
            ))
        }
        InterfacePanelsRequest::MenuHiddenOperations { menu, drawn_in_viewport } => {
            InterfacePanelsReply::MenuHiddenOperations(hidden_operations_of(&menu, drawn_in_viewport))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::recorded_tables::RecordedRowKind;
    use melyth_action_values::operator_connection::OperatorId;

    fn mesh_states() -> PanelStateFacts {
        PanelStateFacts { base: "object=mesh".to_owned(), ..PanelStateFacts::default() }
    }

    #[test]
    fn the_object_tab_answers_which_panels_show_for_the_state_it_is_given() {
        let request = InterfacePanelsRequest::ShownPanelsOfTab {
            tab: "object".to_owned(),
            states: mesh_states(),
            hidden_operations: Vec::new(),
        };
        let InterfacePanelsReply::ShownPanelsOfTab(panels) = answer_interface_panels_request(request) else {
            panic!("the object tab answers with its panels");
        };

        assert!(panels.iter().any(|panel| panel.id == "OBJECT_PT_transform"), "{panels:?}");
        assert!(!panels.iter().any(|panel| panel.id == "CYCLES_OBJECT_PT_motion_blur"), "{panels:?}");
    }

    fn panels_asked_for(panels: &[&str]) -> Vec<ShownTabPanel> {
        let request = InterfacePanelsRequest::ShownPanelRows {
            panels: panels.iter().map(|panel| (*panel).to_owned()).collect(),
            states: mesh_states(),
            hidden_operations: Vec::new(),
        };
        let InterfacePanelsReply::ShownPanelRows(shown) = answer_interface_panels_request(request) else {
            panic!("the panels asked for answer with their own rows");
        };

        shown
    }

    #[test]
    fn a_panel_asked_for_by_id_answers_its_own_rows() {
        let shown = panels_asked_for(&["OBJECT_PT_transform"]);
        let Some(transform) = shown.first() else {
            panic!("OBJECT_PT_transform shows for a mesh");
        };

        assert_eq!(transform.id, "OBJECT_PT_transform");
        assert!(!transform.shown_body_rows.is_empty(), "{transform:?}");
        assert_eq!(panels_asked_for(&["SHELL_PT_never_recorded"]), Vec::new());
    }

    #[test]
    fn several_panels_asked_for_together_answer_in_the_order_they_were_asked() {
        let shown = panels_asked_for(&[
            "CYCLES_OBJECT_PT_motion_blur",
            "OBJECT_PT_delta_transform",
            "SHELL_PT_never_recorded",
            "OBJECT_PT_transform",
        ]);
        let ids: Vec<&str> = shown.iter().map(|panel| panel.id.as_str()).collect();

        assert_eq!(ids, vec!["OBJECT_PT_delta_transform", "OBJECT_PT_transform"]);
    }

    #[test]
    fn a_menu_answers_the_rows_the_recorded_table_holds_and_which_of_them_are_enabled() {
        let request = InterfacePanelsRequest::ShownMenuRows {
            menu: "VIEW3D_MT_object".to_owned(),
            drawn_in_viewport: true,
            states: mesh_states(),
            hidden_operations: Vec::new(),
            operators: vec![RegisteredOperator {
                id: OperatorId::OBJECT_JOIN.idname().to_owned(),
                category: "Object".to_owned(),
                menu_title: "Join".to_owned(),
                english_menu_title: "Join".to_owned(),
                can_run: true,
                ..RegisteredOperator::default()
            }],
        };
        let InterfacePanelsReply::ShownMenuRows(shown) = answer_interface_panels_request(request) else {
            panic!("a menu answers with its rows");
        };
        let Some(menu) = recorded_menu("VIEW3D_MT_object") else {
            panic!("the recorded tables hold VIEW3D_MT_object");
        };

        let rows = &menu.rows;
        let is_separator = |index: usize| rows.get(index).is_some_and(|row| row.kind == RecordedRowKind::Separator);
        let joined = shown.iter().find(|row| row.facts.operation.as_deref() == Some(OperatorId::OBJECT_JOIN.idname()));

        assert!(!shown.is_empty(), "{shown:?}");
        assert!(shown.iter().all(|row| row.index < rows.len()), "{shown:?}");
        assert!(!is_separator(shown[0].index), "a menu never opens on a separator");
        assert!(shown.last().is_some_and(|row| !is_separator(row.index)), "a menu never ends on a separator");
        assert!(
            shown.windows(2).all(|pair| !is_separator(pair[0].index) || !is_separator(pair[1].index)),
            "two separators never follow one another"
        );
        assert_eq!(joined.map(|row| row.facts.is_enabled), Some(true));
        assert_eq!(joined.and_then(|row| row.facts.category.clone()), Some("Object".to_owned()));
    }

    #[test]
    fn a_menu_drops_the_rows_it_is_told_to_hide_and_the_separator_they_leave_doubled() {
        let shown_rows = |hidden_operations: Vec<String>| {
            let request = InterfacePanelsRequest::ShownMenuRows {
                menu: "VIEW3D_MT_object".to_owned(),
                drawn_in_viewport: true,
                states: mesh_states(),
                hidden_operations,
                operators: Vec::new(),
            };
            let InterfacePanelsReply::ShownMenuRows(shown) = answer_interface_panels_request(request) else {
                panic!("a menu answers with its rows");
            };

            shown
        };
        let Some(menu) = recorded_menu("VIEW3D_MT_object") else {
            panic!("the recorded tables hold VIEW3D_MT_object");
        };

        let is_separator =
            |index: usize| menu.rows.get(index).is_some_and(|row| row.kind == RecordedRowKind::Separator);
        let drawn = shown_rows(Vec::new());
        let copying =
            vec![OperatorId::VIEW3D_COPYBUFFER.idname().to_owned(), OperatorId::VIEW3D_PASTEBUFFER.idname().to_owned()];
        let without_copying = shown_rows(copying.clone());
        let kept =
            |rows: &[ShownMenuRow]| rows.iter().filter_map(|row| row.facts.operation.clone()).collect::<Vec<String>>();

        assert!(copying.iter().all(|hidden| kept(&drawn).contains(hidden)), "{:?}", kept(&drawn));
        assert!(copying.iter().all(|hidden| !kept(&without_copying).contains(hidden)), "{:?}", kept(&without_copying));
        assert_eq!(without_copying.len(), drawn.len() - 3);
        assert!(
            without_copying.windows(2).all(|pair| !is_separator(pair[0].index) || !is_separator(pair[1].index)),
            "the separator the hidden rows left doubled is dropped"
        );
    }

    #[test]
    fn a_menu_no_recorded_table_holds_answers_no_rows() {
        let request = InterfacePanelsRequest::ShownMenuRows {
            menu: "VIEW3D_MT_never_recorded".to_owned(),
            drawn_in_viewport: true,
            states: mesh_states(),
            hidden_operations: Vec::new(),
            operators: Vec::new(),
        };
        let InterfacePanelsReply::ShownMenuRows(shown) = answer_interface_panels_request(request) else {
            panic!("a menu answers with its rows");
        };

        assert_eq!(shown, Vec::new());
    }

    #[test]
    fn a_menu_outside_the_viewport_is_told_which_operations_it_hides() {
        let request =
            InterfacePanelsRequest::MenuHiddenOperations { menu: "IMAGE_MT_view".to_owned(), drawn_in_viewport: false };
        let InterfacePanelsReply::MenuHiddenOperations(hidden) = answer_interface_panels_request(request) else {
            panic!("a menu answers with its hidden operations");
        };

        assert_eq!(hidden, vec![OperatorId::SCREEN_REGION_QUADVIEW.idname().to_owned()]);
    }
}
