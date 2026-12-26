use std::collections::{HashMap, HashSet};

use melyth_action_values::rigging::key_state::KeyState;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::property_standing::PropertyStanding;
use crate::outliner::outliner_project_libraries::{listed_overrides, override_property_path};
use crate::region::live_property_reading::parse_engine_path;

fn overridden_paths(engine: &dyn SnapshotReads) -> HashSet<String> {
    listed_overrides(engine)
        .iter()
        .flat_map(|block| {
            block
                .properties
                .iter()
                .filter_map(|property| override_property_path(engine, block, &property.rna_path))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn note_key_states(path: &str, states: &[KeyState], is_element: bool, noted: &mut HashMap<String, PropertyStanding>) {
    let standings = || states.iter().map(|state| PropertyStanding::of_key_state(*state));

    if let Some(standing) = standings().flatten().next() {
        noted.insert(path.to_owned(), standing);
    }
    if is_element || states.len() < 2 {
        return;
    }

    for (element, standing) in standings().enumerate() {
        if let Some(standing) = standing {
            noted.insert(format!("{path}[{element}]"), standing);
        }
    }
}

pub fn shown_property_standings(
    engine: &dyn SnapshotReads,
    paths: impl IntoIterator<Item = String>,
) -> HashMap<String, PropertyStanding> {
    let overridden = overridden_paths(engine);
    let mut noted = HashMap::new();

    for path in paths {
        if overridden.contains(&path) {
            noted.insert(path.clone(), PropertyStanding::Overridden);
        }

        let Ok(parsed) = parse_engine_path(&path) else { continue };
        let states = engine.property_key_states(&parsed).unwrap_or_default();

        note_key_states(&path, &states, parsed.index.is_some(), &mut noted);
    }

    noted
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_animated_element_of_a_vector_is_noted_and_the_rest_are_not() {
        let mut noted = HashMap::new();

        note_key_states("place", &[KeyState::None, KeyState::Keyed, KeyState::Driven], false, &mut noted);

        assert_eq!(noted.get("place[0]"), None);
        assert_eq!(noted.get("place[1]"), Some(&PropertyStanding::Keyed));
        assert_eq!(noted.get("place[2]"), Some(&PropertyStanding::Driven));
        assert_eq!(noted.get("place"), Some(&PropertyStanding::Keyed));
    }

    #[test]
    fn an_element_path_notes_itself_alone() {
        let mut noted = HashMap::new();

        note_key_states("place[1]", &[KeyState::Changed], true, &mut noted);

        assert_eq!(noted.len(), 1);
        assert_eq!(noted.get("place[1]"), Some(&PropertyStanding::Changed));
    }
}
