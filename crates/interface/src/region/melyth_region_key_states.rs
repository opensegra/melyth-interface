use crate::panels::properties_content::{KeyframeDecorator, PropertiesContent};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_operators::animate_channel_tools::property_key_states::property_key_states;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_rigging_core::action_values::key_state::KeyState;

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

    property_key_states(engine, &path).ok()
}

pub fn add_decorators(engine: &EngineSnapshot, part: Option<PartId>, content: &mut PropertiesContent) {
    let Some(part) = part else { return };
    if engine.project().anim_data_of(AnimatedOwner::Object(part)).is_none() {
        return;
    }
    let Some(name) = engine.project().parts().by_id(part).map(|found| found.name.clone()) else {
        return;
    };

    for identifier in DECORATED_TRANSFORMS {
        let path = format!("objects[\"{}\"].{identifier}", quoted(&name));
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
