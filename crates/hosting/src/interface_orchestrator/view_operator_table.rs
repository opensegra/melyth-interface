use std::sync::OnceLock;

use crate::ffi_host::melyth_engine::MelythEngine;

use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::interface_orchestrator::view_operators::{
    OperatorRouting, PointerPlace, ViewOperator, ViewOperatorPlace, finishes_and_passes_through,
};

pub fn view_operators() -> &'static [&'static [ViewOperator]] {
    &[
        crate::interface_orchestrator::view_navigation::ROWS,
        crate::interface_orchestrator::modal_transform::ROWS,
        crate::interface_orchestrator::macro_transforms::ROWS,
        crate::interface_orchestrator::mesh_tool_drags::ROWS,
        crate::interface_orchestrator::pointer_picks::ROWS,
        crate::interface_orchestrator::view_settings::ROWS,
        crate::interface_orchestrator::view_locks::ROWS,
    ]
}

fn view_operator_slots() -> &'static [Vec<(OperatorChoice, &'static ViewOperator)>] {
    static SLOTS: OnceLock<Vec<Vec<(OperatorChoice, &'static ViewOperator)>>> = OnceLock::new();

    SLOTS.get_or_init(|| {
        let mut slots: Vec<Vec<(OperatorChoice, &'static ViewOperator)>> =
            (0..OperatorId::COUNT).map(|_| Vec::new()).collect();

        for row in view_operators().iter().flat_map(|rows| rows.iter()) {
            slots[row.id.index()].push((OperatorChoice::parse_choice(row.choice), row));
        }

        slots
    })
}

pub fn prepare_view_operators() {
    view_operator_slots();
}

pub fn view_operator_of(id: OperatorId, choice: &OperatorChoice) -> Option<(&'static ViewOperator, OperatorChoice)> {
    let rows = &view_operator_slots()[id.index()];

    if let Some((matched_len, row)) = rows
        .iter()
        .filter(|(parsed, _)| !parsed.is_empty() && choice.parts().starts_with(parsed.parts()))
        .max_by_key(|(parsed, _)| parsed.parts().len())
        .map(|(parsed, row)| (parsed.parts().len(), *row))
    {
        return Some((row, OperatorChoice::of_parts(choice.parts()[matched_len..].to_vec())));
    }

    rows.iter().find(|(parsed, _)| parsed.is_empty()).map(|(_, whole)| (*whole, choice.clone()))
}

pub fn find_view_operator(text: &str) -> Option<(&'static ViewOperator, OperatorChoice)> {
    let (id, choice) = OperatorId::split_call(text)?;

    view_operator_of(id, &OperatorChoice::parse_choice(choice))
}

pub fn perform_view_operator(
    melyth: &mut MelythEngine,
    id: OperatorId,
    choice: &OperatorChoice,
    place: Option<PointerPlace>,
) -> OperatorRouting {
    let Some((found, variant)) = view_operator_of(id, choice) else {
        return OperatorRouting::NotAViewOperator;
    };
    let Some(place) = place else {
        return OperatorRouting::WantsAPointerInAView;
    };

    match ((found.run)(melyth, ViewOperatorPlace::of(place), &variant), finishes_and_passes_through(id)) {
        (true, true) => OperatorRouting::RanPassingThrough,
        (true, false) => OperatorRouting::Ran,
        (false, _) => OperatorRouting::Refused,
    }
}

#[cfg(test)]
mod tests {
    use melyth_action_values::operator_connection::OperatorId;
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn a_view_operator_that_no_table_holds_is_not_a_view_operator() {
        assert!(find_view_operator("no.such.operator").is_none());
        assert_eq!(
            find_view_operator("view3d.view_orbit.orbitup").map(|(row, v)| (row.id, v.text())),
            Some((OperatorId::VIEW3D_VIEW_ORBIT, "orbitup".to_owned()))
        );
        assert_eq!(
            find_view_operator(OperatorId::VIEW3D_VIEW_ORBIT.idname()).map(|(row, v)| (row.id, v.text())),
            Some((OperatorId::VIEW3D_VIEW_ORBIT, String::new()))
        );
        assert!(find_view_operator("view3d.view_orbital").is_none());
    }

    #[test]
    fn no_two_tables_claim_the_same_operator_id() {
        let mut seen = BTreeSet::new();

        for row in view_operators().iter().flat_map(|rows| rows.iter()) {
            assert!(
                seen.insert((row.id, row.choice)),
                "{}.{} is claimed by two view operator tables",
                row.id,
                row.choice
            );
        }
    }
}
