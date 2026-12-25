use crate::panels::modifier_layouts::modifier_layout_sources;
use crate::panels::panel_tables::panel_table_sources;
use crate::panels::physics_layouts::physics_layout_sources;
use crate::panels::recorded_tables::recorded_table_sources;

pub fn drawn_tables_carry(key: &str) -> bool {
    panel_table_sources()
        .chain(recorded_table_sources())
        .chain(modifier_layout_sources())
        .chain(physics_layout_sources())
        .flat_map(str::lines)
        .any(|line| line.split('\t').any(|column| column_draws(column, key)))
}

fn column_draws(column: &str, key: &str) -> bool {
    if column == key {
        return true;
    }

    column.len() > key.len() + 1 && column.starts_with(key) && column.as_bytes()[key.len()] == b'.'
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;

    #[test]
    fn a_property_row_a_drawn_table_carries_is_found_and_an_invented_one_is_not() {
        assert!(drawn_tables_carry("property.name"));
        assert!(drawn_tables_carry("property.absorption"));
        assert!(!drawn_tables_carry("property.not_a_property_any_table_carries"));
    }

    #[test]
    fn an_operator_a_choices_row_draws_one_value_of_is_carried_by_its_own_id() {
        assert!(drawn_tables_carry("action.easing_type.auto"));
        assert!(drawn_tables_carry(OperatorId::ACTION_EASING_TYPE.idname()));
        assert!(!drawn_tables_carry("action.easing"));
    }
}
