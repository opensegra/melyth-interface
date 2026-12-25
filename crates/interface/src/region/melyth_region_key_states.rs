use crate::panels::properties_content::{KeyframeDecorator, PropertiesContent};
use melyth_action_values::io::export::property::PropertyPath;
use melyth_engine_session::object_facts::ObjectFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::rigging::key_state::KeyState;

use crate::region::path_key_quoting::quoted;

const DECORATED_TRANSFORMS: [&str; 5] =
    ["location", "rotation_euler", "rotation_quaternion", "rotation_axis_angle", "scale"];

fn decorator_of(state: KeyState) -> KeyframeDecorator {
    match state {
        KeyState::Animated | KeyState::Changed => KeyframeDecorator::Animated,
        KeyState::Keyed => KeyframeDecorator::Keyed,
        KeyState::Driven => KeyframeDecorator::Driven,
        KeyState::None => KeyframeDecorator::Plain,
    }
}

fn read_key_states(engine: &EngineSnapshot, path: &str) -> Option<Vec<KeyState>> {
    let path = PropertyPath::parse(path).ok()?;

    engine.property_key_states(&path)
}

pub fn add_decorators(engine: &EngineSnapshot, object: Option<&ObjectFacts>, content: &mut PropertiesContent) {
    let Some(object) = object.filter(|found| found.is_animated) else { return };

    for identifier in DECORATED_TRANSFORMS {
        let path = format!("objects[\"{}\"].{identifier}", quoted(&object.name));
        let Some(states) = read_key_states(engine, &path) else { continue };

        for (element, state) in states.into_iter().enumerate() {
            content.decorators.push((format!("{path}[{element}]"), decorator_of(state)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_states_pick_the_reference_decorator() {
        assert_eq!(decorator_of(KeyState::Keyed), KeyframeDecorator::Keyed);
        assert_eq!(decorator_of(KeyState::Changed), KeyframeDecorator::Animated);
        assert_eq!(decorator_of(KeyState::Driven), KeyframeDecorator::Driven);
        assert_eq!(decorator_of(KeyState::None), KeyframeDecorator::Plain);
    }

    #[test]
    fn the_key_state_request_names_a_parsed_property_path() {
        let parsed = PropertyPath::parse("objects[\"Cube\"].location");

        assert!(parsed.is_ok(), "{parsed:?}");
    }
}
