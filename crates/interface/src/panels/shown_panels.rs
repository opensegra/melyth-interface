use std::collections::HashMap;
use std::collections::HashSet;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::recorded_tables::{RecordedPanel, row_rules_of_recorded_rows};
use crate::panels::shown_condition::{Condition, is_condition_met};
use crate::panels::shown_rows::{ShownRowRule, row_rules_of, shown_rows_of};

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub struct ShownTabPanel {
    pub id: String,
    pub title: String,
    pub parent: Option<String>,
    pub closed_at_first: bool,
    pub hides_header: bool,
    pub shown_header_rows: Vec<usize>,
    pub shown_preset_rows: Vec<usize>,
    pub shown_body_rows: Vec<usize>,
}

struct PanelShownRules<'panel> {
    id: &'panel str,
    title: &'panel str,
    parent: Option<&'panel str>,
    closed_at_first: bool,
    hides_header: bool,
    shown_when: Option<&'panel Condition>,
    header: Vec<ShownRowRule>,
    preset: Vec<ShownRowRule>,
    body: Vec<ShownRowRule>,
}

pub fn shown_panels_of(
    panels: &[PanelDefinition],
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
    hidden_operations: &[String],
) -> Vec<ShownTabPanel> {
    let rules: Vec<PanelShownRules<'_>> = panels
        .iter()
        .map(|panel| PanelShownRules {
            id: &panel.id,
            title: &panel.title,
            parent: panel.parent.as_deref(),
            closed_at_first: panel.closed_at_first,
            hides_header: panel.hides_header,
            shown_when: panel.shown_when.as_ref(),
            header: row_rules_of(&panel.header),
            preset: Vec::new(),
            body: row_rules_of(&panel.body),
        })
        .collect();

    shown_panels_of_rules(&rules, states, values, hidden_operations)
}

pub fn shown_recorded_panels_of(
    panels: &[RecordedPanel],
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
    hidden_operations: &[String],
) -> Vec<ShownTabPanel> {
    let conditions: Vec<Option<Condition>> =
        panels.iter().map(|panel| panel.shown_when.as_deref().map(Condition::parsed)).collect();
    let rules: Vec<PanelShownRules<'_>> = panels
        .iter()
        .zip(&conditions)
        .map(|(panel, condition)| PanelShownRules {
            id: &panel.id,
            title: &panel.title,
            parent: panel.parent.as_deref(),
            closed_at_first: panel.closed_at_first,
            hides_header: panel.hides_header,
            shown_when: condition.as_ref(),
            header: row_rules_of_recorded_rows(&panel.header),
            preset: row_rules_of_recorded_rows(&panel.preset),
            body: row_rules_of_recorded_rows(&panel.body),
        })
        .collect();

    shown_panels_of_rules(&rules, states, values, hidden_operations)
}

pub fn shown_panel_ids_of<'panel>(
    panels: &'panel [PanelDefinition],
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
) -> HashSet<&'panel str> {
    let holding: Vec<(&str, Option<&str>, bool)> = panels
        .iter()
        .map(|panel| {
            let holds = panel.shown_when.as_ref().is_none_or(|condition| is_condition_met(condition, values, states));

            (panel.id.as_str(), panel.parent.as_deref(), holds)
        })
        .collect();

    kept_panel_ids(&holding)
}

fn kept_panel_ids<'id>(holding: &[(&'id str, Option<&'id str>, bool)]) -> HashSet<&'id str> {
    let known: HashSet<&str> = holding.iter().map(|(id, ..)| *id).collect();
    let standing: HashSet<&str> = holding.iter().filter(|(.., holds)| *holds).map(|(id, ..)| *id).collect();

    holding
        .iter()
        .filter(|(_, parent, holds)| {
            *holds && parent.is_none_or(|parent| !known.contains(parent) || standing.contains(parent))
        })
        .map(|(id, ..)| *id)
        .collect()
}

fn shown_panels_of_rules(
    panels: &[PanelShownRules<'_>],
    states: &PanelStateContext,
    values: &HashMap<String, ShownValue>,
    hidden_operations: &[String],
) -> Vec<ShownTabPanel> {
    let holding: Vec<(&str, Option<&str>, bool)> = panels
        .iter()
        .map(|panel| {
            let holds = panel.shown_when.is_none_or(|condition| is_condition_met(condition, values, states));

            (panel.id, panel.parent, holds)
        })
        .collect();
    let kept = kept_panel_ids(&holding);

    let mut shown: Vec<ShownTabPanel> = Vec::new();

    for panel in panels.iter().filter(|panel| kept.contains(panel.id)) {
        shown.push(ShownTabPanel {
            id: panel.id.to_owned(),
            title: panel.title.to_owned(),
            parent: panel.parent.map(str::to_owned),
            closed_at_first: panel.closed_at_first,
            hides_header: panel.hides_header,
            shown_header_rows: shown_rows_of(&panel.header, states, values, hidden_operations),
            shown_preset_rows: shown_rows_of(&panel.preset, states, values, hidden_operations),
            shown_body_rows: shown_rows_of(&panel.body, states, values, hidden_operations),
        });
    }

    shown
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_tables::panels_of_tab;

    #[test]
    fn an_object_tabs_panels_follow_the_object_the_state_names() {
        let mesh = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let camera = PanelStateContext::of_recorded("object=camera", &[], &[], None);
        let shown_ids = |states: &PanelStateContext| {
            shown_panels_of(panels_of_tab("object"), states, &HashMap::new(), &[])
                .into_iter()
                .map(|panel| panel.id)
                .collect::<Vec<String>>()
        };
        let in_mesh = shown_ids(&mesh);
        let in_camera = shown_ids(&camera);

        assert!(in_mesh.contains(&"OBJECT_PT_transform".to_owned()), "{in_mesh:?}");
        assert!(in_camera.contains(&"OBJECT_PT_transform".to_owned()), "{in_camera:?}");
        assert!(in_mesh.contains(&"OBJECT_PT_instancing".to_owned()), "{in_mesh:?}");
        assert!(!in_camera.contains(&"OBJECT_PT_instancing".to_owned()), "{in_camera:?}");
        assert!(!in_mesh.contains(&"CYCLES_OBJECT_PT_motion_blur".to_owned()), "{in_mesh:?}");
    }

    #[test]
    fn a_panel_whose_parent_is_hidden_is_hidden_with_it() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let panels = vec![
            PanelDefinition {
                id: "PARENT".to_owned(),
                tab: "object".to_owned(),
                title: "Parent".to_owned(),
                parent: None,
                closed_at_first: false,
                hides_header: false,
                shown_when: Some("state in objectCamera".into()),
                header: Vec::new(),
                body: Vec::new(),
            },
            PanelDefinition {
                id: "CHILD".to_owned(),
                tab: "object".to_owned(),
                title: "Child".to_owned(),
                parent: Some("PARENT".to_owned()),
                closed_at_first: false,
                hides_header: false,
                shown_when: None,
                header: Vec::new(),
                body: Vec::new(),
            },
        ];

        assert_eq!(shown_panels_of(&panels, &states, &HashMap::new(), &[]), Vec::new());
    }

    #[test]
    fn a_panel_whose_condition_reads_a_property_follows_the_value_that_was_read() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);
        let panels = vec![PanelDefinition {
            id: "ENGINE_ONLY".to_owned(),
            tab: "render".to_owned(),
            title: "Engine Only".to_owned(),
            parent: None,
            closed_at_first: false,
            hides_header: false,
            shown_when: Some("scene.render.engine == \"CYCLES\"".into()),
            header: Vec::new(),
            body: Vec::new(),
        }];
        let eevee = HashMap::from([("scene.render.engine".to_owned(), ShownValue::Choice("BLENDER_EEVEE".to_owned()))]);

        assert_eq!(shown_panels_of(&panels, &states, &HashMap::new(), &[]).len(), 1);
        assert_eq!(shown_panels_of(&panels, &states, &eevee, &[]), Vec::new());
    }

    #[test]
    fn every_panel_a_tab_shows_names_a_title() {
        let states = PanelStateContext::of_recorded("object=mesh", &[], &[], None);

        for panel in shown_panels_of(panels_of_tab("object"), &states, &HashMap::new(), &[]) {
            assert!(!panel.id.is_empty(), "a shown panel names an id");
            assert!(panel.hides_header || !panel.title.is_empty(), "{} names a title", panel.id);
        }
    }
}
