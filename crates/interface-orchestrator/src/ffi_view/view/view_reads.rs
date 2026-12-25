use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::data_owner::{
    HISTORY_OWNER, JOBS_OWNER, PRODUCTION_OWNER, VIEW_OWNER, WORKSPACES_OWNER,
};

use crate::ffi_view::view::view_core::View;

const UNDRAWN_FIELDS: [DataField; 9] = [
    DataField::UndoHistory,
    DataField::Jobs,
    DataField::Hints,
    DataField::Workspaces,
    DataField::ActiveWorkspace,
    DataField::Exporters,
    DataField::Importer,
    DataField::Recipes,
    DataField::GltfExport,
];

const UNDRAWN_OWNERS: [u64; 5] = [HISTORY_OWNER, JOBS_OWNER, WORKSPACES_OWNER, PRODUCTION_OWNER, VIEW_OWNER];

impl View {
    pub fn reads_key(&self, changed: DataKey) -> bool {
        view_reads_change(changed)
    }
}

fn view_reads_change(changed: DataKey) -> bool {
    !UNDRAWN_OWNERS.contains(&changed.owner_id) && !UNDRAWN_FIELDS.iter().any(|field| changed.field == *field as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    const OBJECT_OWNER: u64 = 7;

    #[test]
    fn a_change_owned_by_production_stays_out_of_the_view_and_a_drawn_change_reaches_it() {
        assert!(!view_reads_change(DataKey::of(PRODUCTION_OWNER, DataField::Exists)));
        assert!(UNDRAWN_FIELDS.iter().all(|field| !view_reads_change(DataKey::of(OBJECT_OWNER, *field))));
        assert!(view_reads_change(DataKey::of(OBJECT_OWNER, DataField::Transform)));
    }
}
