use std::collections::HashMap;

use melyth_action_values::rigging::element::selection::MeshSelectMode;
use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::panels::active_part_panel_context::{PanelObjectKind, active_part_panel_states, scene_panel_states};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::shown_condition::{Condition, is_condition_met};
use crate::popup::menu_list_spec::MenuRow;
use crate::region::melyth_region_content::{part_facts_of, scene_facts_of, viewport_mode_of};

const STATE_CONDITION: &str = "state ";
const OBJECT_STATE: &str = "object";
const NO_OBJECT_STATE: &str = "objectNone";
const CURVE_EDIT_STATE: &str = "object=curve,mode=edit";

pub fn object_condition(condition: &str) -> Option<Condition> {
    let names_an_object =
        condition.split([' ', '|']).any(|word| word.starts_with(OBJECT_STATE) && word != NO_OBJECT_STATE);

    (condition.starts_with(STATE_CONDITION) && names_an_object).then(|| Condition::from(condition))
}

fn element_modes(chosen: MeshSelectMode) -> Vec<MeshSelectMode> {
    let none = MeshSelectMode { vertex: false, edge: false, face: false };

    [
        (chosen.vertex, MeshSelectMode { vertex: true, ..none }),
        (chosen.edge, MeshSelectMode { edge: true, ..none }),
        (chosen.face, MeshSelectMode { face: true, ..none }),
    ]
    .into_iter()
    .filter_map(|(is_chosen, mode)| is_chosen.then_some(mode))
    .collect()
}

fn menu_states_of(engine: &dyn SnapshotReads) -> Option<Vec<PanelStateContext>> {
    if engine.active_object_type() == Some(ObjectType::GreasePencil) {
        return None;
    }

    let object = engine.active_part().and_then(|part| engine.object_facts(part));
    let facts = object.as_ref().map(part_facts_of);
    let mode = viewport_mode_of(engine);
    let scene = engine.scene_facts();
    let scene_states = scene_panel_states(scene.as_ref().map(scene_facts_of).as_ref());
    let select_mode = engine.mode_facts().mesh_select_mode;
    let kind = facts.as_ref().map(|part| part.kind);
    let recorded = |select_mode: MeshSelectMode| {
        let states = active_part_panel_states(facts.as_ref(), mode, select_mode);

        PanelStateContext::of_recorded(states.base, &states.deviations, &scene_states, None)
    };
    let edited_curve = || PanelStateContext::of_recorded(CURVE_EDIT_STATE, &[], &scene_states, None);

    Some(match kind {
        Some(PanelObjectKind::Mesh) if mode == ViewportMode::Edit => {
            element_modes(select_mode).into_iter().map(recorded).collect()
        }
        Some(PanelObjectKind::Curve) if mode == ViewportMode::Edit => vec![edited_curve()],
        Some(PanelObjectKind::Surface) if mode == ViewportMode::Edit => vec![recorded(select_mode), edited_curve()],
        _ => vec![recorded(select_mode)],
    })
}

fn holds_conditions(rows: &[MenuRow]) -> bool {
    rows.iter().any(|row| row.shown_when.is_some() || holds_conditions(&row.submenu))
}

fn keep_shown_rows(rows: &mut Vec<MenuRow>, shows: &dyn Fn(&Condition) -> bool) {
    let mut kept: Vec<MenuRow> = Vec::with_capacity(rows.len());
    let mut starts_group = false;

    for mut row in std::mem::take(rows) {
        starts_group |= row.starts_group;

        if row.shown_when.as_ref().is_some_and(|condition| !shows(condition)) {
            continue;
        }

        row.starts_group = std::mem::take(&mut starts_group) && !kept.is_empty();

        if holds_conditions(&row.submenu) {
            keep_shown_rows(&mut row.submenu, shows);

            row.enabled &= !row.submenu.is_empty();
        }

        kept.push(row);
    }

    *rows = kept;
}

pub fn drop_rows_of_other_states(rows: &mut Vec<MenuRow>, engine: &dyn SnapshotReads) {
    if !holds_conditions(rows) {
        return;
    }

    let Some(states) = menu_states_of(engine).filter(|states| !states.is_empty()) else { return };
    let values = HashMap::new();

    keep_shown_rows(rows, &|condition| states.iter().any(|state| is_condition_met(condition, &values, state)));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(label: &str, condition: Option<&str>) -> MenuRow {
        MenuRow { label: label.to_owned(), shown_when: condition.and_then(object_condition), ..MenuRow::default() }
    }

    fn kept(rows: Vec<MenuRow>, recorded: &[&str]) -> Vec<MenuRow> {
        let mut rows = rows;
        let states = PanelStateContext::of_recorded(recorded[0], recorded, &[], None);

        keep_shown_rows(&mut rows, &|condition| is_condition_met(condition, &HashMap::new(), &states));

        rows
    }

    fn labels(rows: &[MenuRow]) -> Vec<&str> {
        rows.iter().map(|row| row.label.as_str()).collect()
    }

    #[test]
    fn only_a_condition_that_names_an_object_state_hides_a_menu_row() {
        assert!(object_condition("state in objectMesh|engineCycles").is_some());
        assert!(object_condition("state not in objectNone").is_none());
        assert!(object_condition("state not in outlinerSequence").is_none());
        assert!(object_condition("state in engineCycles").is_none());
    }

    #[test]
    fn a_row_of_another_object_type_is_left_out() {
        let rows = || {
            vec![
                row("Always", None),
                row("Mesh Only", Some("state in objectMesh")),
                row("Not a Camera", Some("state not in objectCamera")),
            ]
        };

        assert_eq!(labels(&kept(rows(), &["object=mesh"])), ["Always", "Mesh Only", "Not a Camera"]);
        assert_eq!(labels(&kept(rows(), &["object=camera"])), ["Always"]);
    }

    #[test]
    fn the_separator_before_a_hidden_row_moves_to_the_next_shown_one() {
        let hidden = MenuRow { starts_group: true, ..row("Mesh Only", Some("state in objectMesh")) };
        let rows = kept(vec![row("First", None), hidden, row("Last", None)], &["object=camera"]);

        assert_eq!(labels(&rows), ["First", "Last"]);
        assert!(rows[1].starts_group);
    }

    #[test]
    fn a_submenu_left_without_rows_is_disabled() {
        let inner = vec![row("Mesh Only", Some("state in objectMesh"))];
        let rows = kept(vec![MenuRow { submenu: inner, ..row("Outer", None) }], &["object=camera"]);

        assert!(rows[0].submenu.is_empty());
        assert!(!rows[0].enabled);
    }

    #[test]
    fn every_chosen_element_mode_shows_its_own_rows() {
        let all = MeshSelectMode { vertex: true, edge: false, face: true };

        assert_eq!(element_modes(all).len(), 2);
        assert!(element_modes(all)[1].face);
    }
}
