use std::collections::HashMap;

use melyth_action_values::document::property_owner_part_record::PropertyOwner;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::panels::custom_property_content::{CustomPropertiesContent, CustomPropertyShape};
use crate::panels::custom_property_rows::with_custom_property_rows;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::properties_content::PropertiesContent;
use crate::region::custom_property_reading::{custom_properties_content, custom_property_reading};
use crate::region::live_property::LiveProperty;

pub const ACTIVE_NODE_MEMBER: &str = "active_node";
pub const ACTIVE_ACTION_MEMBER: &str = "active_action";

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CustomPropertyPanelShown {
    pub content: PropertiesContent,
    pub live: HashMap<String, LiveProperty>,
}

fn shown_paths(owned: &CustomPropertiesContent) -> Vec<&String> {
    owned
        .properties
        .iter()
        .flat_map(|property| match &property.shape {
            CustomPropertyShape::Single(_) => vec![&property.path],
            CustomPropertyShape::Flags(paths) => paths.iter().collect(),
            CustomPropertyShape::EditedText => Vec::new(),
        })
        .collect()
}

impl CustomPropertyPanelShown {
    pub fn of_owner(engine: &dyn SnapshotReads, member: &'static str, owner: Option<PropertyOwner>) -> Self {
        let owned = custom_properties_content(engine, owner.map(|found| (member, found)).into_iter().collect());
        let live = owned
            .iter()
            .flat_map(shown_paths)
            .filter_map(|path| Some((path.clone(), custom_property_reading(engine, path)?)))
            .collect();

        Self { content: PropertiesContent { custom_properties: owned, ..PropertiesContent::default() }, live }
    }

    pub fn filled_panel(&self, panel: &PanelDefinition) -> PanelDefinition {
        with_custom_property_rows(vec![panel.clone()], &self.content).pop().unwrap_or_else(|| panel.clone())
    }
}
