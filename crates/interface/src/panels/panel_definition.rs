use crate::panels::panel_row::PanelRow;
use crate::panels::shown_condition::Condition;
use melyth_foundation::data_block_store::StoredBlock;
use std::collections::HashMap;

impl StoredBlock for PanelDefinition {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct PanelDefinition {
    pub id: String,
    pub tab: String,
    pub title: String,
    pub parent: Option<String>,
    pub closed_at_first: bool,
    pub hides_header: bool,
    pub shown_when: Option<Condition>,
    pub header: Vec<PanelRow>,
    pub body: Vec<PanelRow>,
}

pub struct PanelsById<'panels> {
    by_id: HashMap<&'panels str, &'panels PanelDefinition>,
}

impl<'panels> PanelsById<'panels> {
    pub fn of(all: &'panels [PanelDefinition]) -> PanelsById<'panels> {
        PanelsById { by_id: all.iter().map(|other| (other.id.as_str(), other)).collect() }
    }

    pub fn shows(&self, panel: &PanelDefinition, wanted: &[&str]) -> bool {
        let mut current = Some(panel);

        while let Some(found) = current {
            if wanted.contains(&found.id.as_str()) {
                return true;
            }

            current = found.parent.as_deref().and_then(|parent| self.by_id.get(parent).copied());
        }

        false
    }
}
