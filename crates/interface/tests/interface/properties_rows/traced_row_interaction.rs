use std::collections::HashMap;

use melyth_action_values::data_keys::data_field::DataField;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::tree::read_keys::{any_owner, read_matches};

use crate::mapped_controls::{mapped_panel_controls, table_row};

const PROPERTY_PREFIX: &str = "property.";
const TEMPLATE_PREFIX: &str = "template.";

#[test]
fn every_mapped_operator_row_presses_a_typed_operation_named_once() {
    let mut failures = Vec::new();
    let mut pressed = 0;

    for mapped in mapped_panel_controls() {
        let Some(row) = table_row(&mapped.owner_file, &mapped.owner_key) else { continue };
        if row.kind() != "operator" {
            continue;
        }

        pressed += 1;

        match PressedOperation::parsed(row.key()) {
            Some(PressedOperation::Operator { operator, .. }) if row.key().starts_with(operator.idname()) => {}
            Some(PressedOperation::Template { .. }) if row.key().starts_with(TEMPLATE_PREFIX) => {}
            Some(operation) if operation.control_id() == row.key() => {}
            found => failures.push(format!("{}: `{}` presses {found:?}", mapped.control, row.key())),
        }
    }

    assert!(pressed > 0, "the mapping names operator rows");
    assert!(failures.is_empty(), "{} operator rows press no typed operation:\n{}", failures.len(), failures.join("\n"));
}

#[test]
fn a_property_row_key_is_its_own_and_reaches_no_reader_of_a_data_field() {
    let mut keys_by_path = HashMap::new();
    let mut failures = Vec::new();

    for mapped in mapped_panel_controls() {
        let Some(row) = table_row(&mapped.owner_file, &mapped.owner_key) else { continue };
        if row.kind() != "property" {
            continue;
        }

        let path = row.key().strip_prefix(PROPERTY_PREFIX).unwrap_or(row.key()).to_owned();
        let key = PanelField::of(path.clone()).key();

        if DataField::of_number(key.field).is_some() {
            failures.push(format!("{}: `{path}` takes the number of a data field", mapped.control));
        }
        if let Some(field) = DataField::ALL_CASES.iter().find(|field| read_matches(any_owner(**field), key)) {
            failures.push(format!("{}: `{path}` reaches readers of every owner's {field:?}", mapped.control));
        }

        keys_by_path.insert(path, key);
    }

    let mut keys: Vec<_> = keys_by_path.values().copied().collect();

    keys.sort_unstable();
    keys.dedup();

    assert!(!keys_by_path.is_empty(), "the mapping names property rows");
    assert_eq!(keys.len(), keys_by_path.len(), "two property paths share one key");
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
