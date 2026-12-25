use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::changed_data::ChangedData;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::part::id::PartId;
use melyth_actions::workflow::WorkflowAction;
use melyth_actions::operator_ids::Action;
use melyth_action_values::document::reference_parts::{
    PartSpecCategory, PartSpecEntry, PartSpecStatus, palette_spec_for,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct PartsListPanelState {
    pub items: Vec<PartSpecEntry>,
    pub active_index: Option<usize>,
    pub filter_category: Option<PartSpecCategory>,
    #[serde(default)]
    pub bound_parts: Vec<Option<PartId>>,
}

impl PartsListPanelState {
    pub fn add_from_palette(&mut self, palette_id: &str) -> Option<&PartSpecEntry> {
        let spec = palette_spec_for(palette_id)?;

        self.items.push(spec);

        let idx = self.items.len() - 1;

        self.active_index = Some(idx);

        self.items.get(idx)
    }

    pub fn advance_status(&mut self, index: usize) -> Option<PartSpecStatus> {
        let entry = self.items.get_mut(index)?;

        entry.status = entry.status.advance();

        Some(entry.status)
    }

    pub fn bind_part(&mut self, index: usize, part: PartId) -> bool {
        if index >= self.items.len() {
            return false;
        }

        self.bound_parts.resize(self.items.len(), None);
        self.bound_parts[index] = Some(part);

        true
    }

    pub fn advance_status_action(&self, index: usize) -> Option<Action> {
        let part = self.bound_parts.get(index).copied().flatten()?;

        Some(Action::Workflow(WorkflowAction::AdvancePartStatus { part: Some(part) }))
    }

    pub fn adopt_statuses(&mut self, status_of: impl Fn(PartId) -> PartSpecStatus) -> bool {
        let mut changed = false;

        for (entry, part) in self.items.iter_mut().zip(self.bound_parts.iter().copied()) {
            let Some(part) = part else { continue };

            let status = status_of(part);

            if entry.status != status {
                entry.status = status;
                changed = true;
            }
        }

        changed
    }

    pub fn read_keys(&self) -> Vec<FieldKey> {
        self.bound_parts
            .iter()
            .flatten()
            .map(|part| FieldKey::whole(DataKey::of(part.0, DataField::CustomProperties)))
            .collect()
    }

    pub fn is_reached_by(&self, changed: &ChangedData) -> bool {
        let reads = self.read_keys();

        changed.changed.iter().any(|written| reads.iter().any(|read| written.reaches(*read)))
    }

    pub fn adopt_statuses_if_reached(
        &mut self,
        status_of: impl Fn(PartId) -> PartSpecStatus,
        changed: &ChangedData,
    ) -> bool {
        self.is_reached_by(changed) && self.adopt_statuses(status_of)
    }

    pub fn add_bound_from_palette(&mut self, palette_id: &str, part: PartId) -> bool {
        if self.add_from_palette(palette_id).is_none() {
            return false;
        }

        let index = self.items.len() - 1;

        self.bind_part(index, part)
    }

    pub fn next_part_to_outline(&self) -> Option<PartId> {
        self.items
            .iter()
            .zip(self.bound_parts.iter().copied())
            .find(|(entry, part)| part.is_some() && entry.status == PartSpecStatus::Pending)
            .and_then(|(_, part)| part)
    }

    pub fn outlined_part_count(&self) -> usize {
        self.items
            .iter()
            .zip(self.bound_parts.iter())
            .filter(|(entry, part)| part.is_some() && entry.status != PartSpecStatus::Pending)
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_unbound_entry_has_no_engine_action_and_a_bound_one_advances_its_part() {
        let mut panel = PartsListPanelState::default();

        panel.add_from_palette("shirt");

        assert!(panel.advance_status_action(0).is_none());
        assert!(panel.bind_part(0, PartId(7)));
        assert!(matches!(
            panel.advance_status_action(0),
            Some(Action::Workflow(WorkflowAction::AdvancePartStatus { part: Some(PartId(7)) }))
        ));
        assert!(!panel.bind_part(3, PartId(8)));
    }

    #[test]
    fn the_outline_stage_walks_the_list_in_order_and_skips_traced_and_unbound_entries() {
        let mut panel = PartsListPanelState::default();

        panel.add_from_palette("hat");
        panel.add_bound_from_palette("shirt", PartId(7));
        panel.add_bound_from_palette("pants", PartId(8));

        assert_eq!(panel.next_part_to_outline(), Some(PartId(7)));
        assert_eq!(panel.outlined_part_count(), 0);

        panel.advance_status(1);

        assert_eq!(panel.next_part_to_outline(), Some(PartId(8)));
        assert_eq!(panel.outlined_part_count(), 1);

        panel.advance_status(2);

        assert_eq!(panel.next_part_to_outline(), None);
        assert_eq!(panel.outlined_part_count(), 2);
    }

    #[test]
    fn status_labels_round_trip() {
        for status in [PartSpecStatus::Pending, PartSpecStatus::Traced, PartSpecStatus::Solved, PartSpecStatus::Checked]
        {
            assert_eq!(PartSpecStatus::from_label(status.as_str()), Some(status));
        }
    }

    #[test]
    fn only_a_write_to_a_bound_parts_custom_properties_reaches_the_panel() {
        let mut panel = PartsListPanelState::default();

        assert!(panel.add_bound_from_palette("shirt", PartId(7)));
        assert!(!panel.add_bound_from_palette("no-such-item", PartId(9)));

        let mut written = ChangedData::default();

        written.write_key(FieldKey::whole(DataKey::of(8, DataField::CustomProperties)));
        written.write_key(FieldKey::whole(DataKey::of(7, DataField::Name)));

        assert!(!panel.is_reached_by(&written));

        written.write_key(FieldKey::whole(DataKey::of(7, DataField::CustomProperties)));

        assert!(panel.is_reached_by(&written));
        assert_eq!(panel.read_keys().len(), 1);
    }

    #[test]
    fn an_unreached_panel_keeps_its_statuses_without_reading_the_project() {
        let mut panel = PartsListPanelState::default();

        panel.add_bound_from_palette("shirt", PartId(7));

        assert!(!panel.adopt_statuses_if_reached(|_| PartSpecStatus::Traced, &ChangedData::default()));
        assert_eq!(panel.items[0].status, PartSpecStatus::Pending);
    }
}
