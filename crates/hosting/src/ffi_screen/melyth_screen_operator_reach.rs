use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::melyth_screen_operator::ran_operator_in_area;
use crate::operator_connector::{knows_named, readiness_named};
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::panels::drawn_keys::drawn_tables_carry;
use melyth_interface::screen::melyth_screen_operator_reach::OperatorReach;
use melyth_interface::screen::melyth_screen_operator_reach::shortcut_of;
use melyth_interface::view_state::screen_entry::ScreenEntry;
use std::collections::BTreeSet;

pub fn operator_reach(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    id: &str,
    under_control: &BTreeSet<String>,
) -> OperatorReach {
    let place = OperatorPlace::default();

    if knows_named(id) {
        return match readiness_named(melyth, id, place) {
            Some(readiness) => match readiness.blocked_reason() {
                Some(reason) => OperatorReach::Blocked(reason.to_owned()),
                None => OperatorReach::Table,
            },
            None => OperatorReach::Table,
        };
    }

    if region_took(melyth, entry, id) {
        return OperatorReach::Region;
    }

    if under_control.contains(id) {
        return OperatorReach::Control;
    }

    if let Some(shortcut) = shortcut_of(id) {
        return OperatorReach::Shortcut(shortcut);
    }

    if drawn_tables_carry(id) {
        return OperatorReach::Drawn;
    }

    match reachable_operator_of(melyth, entry, id, under_control) {
        Some(operator) => OperatorReach::Variant(operator),
        None => OperatorReach::Missing,
    }
}

fn reachable_operator_of(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    id: &str,
    under_control: &BTreeSet<String>,
) -> Option<String> {
    let mut named = id;

    while let Some((shorter, _)) = named.rsplit_once('.') {
        if !shorter.contains('.') {
            return None;
        }

        if operator_reach(melyth, entry, shorter, under_control).is_reachable() {
            return Some(shorter.to_owned());
        }

        named = shorter;
    }

    None
}

fn parse_reached_operation(id: &str) -> Option<PressedOperation> {
    PressedOperation::parsed(id)
}

fn region_took(melyth: &mut MelythEngine, entry: &mut ScreenEntry, id: &str) -> bool {
    let Some(operation) = parse_reached_operation(id) else { return false };

    let areas: Vec<i64> = entry.screen.shown_areas().iter().map(|area| area.id).collect();

    areas
        .into_iter()
        .any(|area_id| ran_operator_in_area(melyth, entry, area_id, &operation).is_some_and(|run| !run.left_to_app))
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::operator_connection::OperatorId;
    use melyth_interface::screen::melyth_screen_operator_reach::operator_reach_ledger;
    use melyth_interface::screen::melyth_screen_operator_reach::operator_reach_rows;

    fn swept() -> Vec<(String, OperatorReach)> {
        vec![
            (OperatorId::OBJECT_DELETE.idname().to_owned(), OperatorReach::Table),
            (OperatorId::MESH_BEVEL.idname().to_owned(), OperatorReach::Blocked("no mesh is in Edit Mode".to_owned())),
            (OperatorId::NODE_LINK.idname().to_owned(), OperatorReach::Region),
            (OperatorId::SCREEN_AREA_JOIN.idname().to_owned(), OperatorReach::Control),
            ("property.show_region_ui".to_owned(), OperatorReach::Shortcut("N".to_owned())),
            ("property.name".to_owned(), OperatorReach::Drawn),
            (
                "preferences.keyconfig_activate.Classic".to_owned(),
                OperatorReach::Variant(OperatorId::PREFERENCES_KEYCONFIG_ACTIVATE.idname().to_owned()),
            ),
            (OperatorId::WM_TOOLBAR.idname().to_owned(), OperatorReach::Missing),
        ]
    }

    #[test]
    fn the_ledger_counts_every_reach_and_lists_only_the_missing() {
        let written = operator_reach_ledger(&swept());

        for counted in [
            "| table | 1 |",
            "| blocked | 1 |",
            "| region | 1 |",
            "| control | 1 |",
            "| shortcut | 1 |",
            "| drawn | 1 |",
            "| variant | 1 |",
            "| missing | 1 |",
            "| swept | 8 |",
        ] {
            assert!(written.contains(counted), "{counted} is not in {written}");
        }

        assert!(written.ends_with("wm.toolbar\n"), "{written}");
        assert!(!written.contains(OperatorId::OBJECT_DELETE.idname()), "{written}");
    }

    #[test]
    fn a_row_names_the_reason_it_is_blocked_and_the_operator_a_variant_belongs_to() {
        let written = operator_reach_rows(&swept());

        assert!(written.contains("mesh.bevel\tblocked\tno mesh is in Edit Mode\n"), "{written}");
        assert!(
            written.contains("preferences.keyconfig_activate.Classic\tvariant\tpreferences.keyconfig_activate\n"),
            "{written}"
        );
        assert!(written.contains("property.name\tdrawn\n"), "{written}");
        assert!(written.contains("property.show_region_ui\tshortcut\tN\n"), "{written}");
    }

    #[test]
    fn only_a_missing_reach_is_unreachable() {
        assert!(OperatorReach::Control.is_reachable());
        assert!(OperatorReach::Shortcut("N".to_owned()).is_reachable());
        assert!(OperatorReach::Variant(OperatorId::WM_CALL_MENU.idname().to_owned()).is_reachable());
        assert!(!OperatorReach::Missing.is_reachable());
    }
}
