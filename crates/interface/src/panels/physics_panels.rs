use crate::panels::action_template::with_card_templates;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::physics_layouts::physics_layout;
use crate::panels::properties_content::{PhysicsCard, PropertiesContent};
use crate::panels::shown_condition::Condition;

pub fn physics_panels(content: &PropertiesContent, tab: &str) -> Vec<PanelDefinition> {
    content
        .physics
        .iter()
        .enumerate()
        .filter(|(_, card)| card.tab == tab)
        .flat_map(|(index, card)| card_panels(card, index, tab, content))
        .collect()
}

fn card_ordinal(content: &PropertiesContent, index: usize, card: &PhysicsCard) -> usize {
    content.physics.iter().take(index).filter(|earlier| earlier.tab == card.tab && earlier.kind == card.kind).count()
}

fn card_panel_id(reference_id: &str, ordinal: usize) -> String {
    match ordinal {
        0 => reference_id.to_owned(),
        _ => format!("{reference_id}#{ordinal}"),
    }
}

fn card_panels(card: &PhysicsCard, index: usize, tab: &str, content: &PropertiesContent) -> Vec<PanelDefinition> {
    let Some(layout) = physics_layout(&card.kind, &card.struct_name, &card.path, &card.object_path, index, content)
    else {
        return Vec::new();
    };

    let ordinal = card_ordinal(content, index, card);
    let ids: Vec<String> =
        layout.subpanels.iter().map(|subpanel| card_panel_id(subpanel.reference_id, ordinal)).collect();
    let mut panels: Vec<PanelDefinition> = Vec::with_capacity(layout.subpanels.len());

    for subpanel in layout.subpanels {
        let parent = subpanel.parent.and_then(|parent| ids.get(parent)).cloned();

        panels.push(PanelDefinition {
            id: card_panel_id(subpanel.reference_id, ordinal),
            tab: tab.to_owned(),
            title: subpanel.title,
            parent,
            closed_at_first: subpanel.closed_at_first,
            hides_header: false,
            shown_when: subpanel.condition.map(Condition::from),
            header: subpanel.header,
            body: with_card_templates(subpanel.body, tab, content),
        });
    }

    if let Some(first) = panels.first_mut() {
        let mut rows = layout.body;

        rows.extend(std::mem::take(&mut first.body));
        first.body = rows;
    }

    panels
}
