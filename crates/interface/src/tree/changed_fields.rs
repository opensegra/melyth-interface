use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;

pub fn changes_stay_within(changed: &[FieldKey], fields: &[DataField]) -> bool {
    !changed.is_empty() && changed.iter().all(|change| fields.iter().any(|field| change.key.field == *field as u32))
}

pub fn changes_reach_any(changed: &[FieldKey], fields: &[DataField]) -> bool {
    changed.iter().any(|change| fields.iter().any(|field| change.key.field == *field as u32))
}

#[cfg(test)]
mod tests {
    use melyth_action_values::data_keys::data_field::DataField;
    use melyth_action_values::data_keys::key_field::FieldKey;

    use super::*;

    #[test]
    fn changes_inside_the_fields_stay_within_them() {
        let changed = [FieldKey::of(4, DataField::Contents, Default::default())];

        assert!(changes_stay_within(&changed, &[DataField::Contents, DataField::Name]));
        assert!(!changes_stay_within(&changed, &[DataField::Name]));
        assert!(!changes_stay_within(&[], &[DataField::Name]));
    }

    #[test]
    fn one_change_outside_the_fields_leaves_them() {
        let changed = [
            FieldKey::of(4, DataField::Contents, Default::default()),
            FieldKey::of(1, DataField::Interface, Default::default()),
        ];

        assert!(!changes_stay_within(&changed, &[DataField::Contents]));
        assert!(changes_reach_any(&changed, &[DataField::Contents]));
        assert!(!changes_reach_any(&changed, &[DataField::Name]));
    }
}
