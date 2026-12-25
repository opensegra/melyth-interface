use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::viewport_panels_snapshot::object_path;
use melyth_document_tools::history::execute::HistoryMarker;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_operators::transform_tools::unit_text::length_text;

const SPOKEN_DIGITS: i32 = 3;
const NOTHING_ACTIVE: &str = "Nothing is active";

pub const SETTLE_SECONDS: f64 = 0.3;

#[derive(Clone, Debug, PartialEq)]
pub struct SpokenScene {
    pub marker: HistoryMarker,
    pub action: Option<String>,
    pub scene: String,
}

fn lengths_of(engine: &EngineSnapshot, name: &str, field: &str) -> Option<[String; 3]> {
    let path = object_path(name, field);
    let units = engine.project.unit_settings();
    let mut lengths = [String::new(), String::new(), String::new()];

    for (axis, length) in lengths.iter_mut().enumerate() {
        let ShownValue::Real(metres) = live_property_of(engine, &format!("{path}[{axis}]")).value else { return None };

        *length = length_text(metres, SPOKEN_DIGITS, units);
    }

    Some(lengths)
}

fn count_words(selected: usize) -> String {
    match selected {
        0 => "nothing selected".to_owned(),
        1 => "1 object selected".to_owned(),
        many => format!("{many} objects selected"),
    }
}

fn scene_words(engine: &EngineSnapshot) -> String {
    let project = &engine.project;
    let counted = count_words(project.selected_parts().len());
    let active = project.active_part().and_then(|part| project.parts().by_id(part));
    let Some(name) = active.map(|part| part.name.to_string()) else {
        return format!("{NOTHING_ACTIVE}, {counted}");
    };

    let size = lengths_of(engine, &name, "dimensions").map(|[x, y, z]| format!(", {x} by {y} by {z}"));
    let place = lengths_of(engine, &name, "location").map(|[x, y, z]| format!(", at X {x}, Y {y}, Z {z}"));

    format!("{name}{}{}, {counted}", size.unwrap_or_default(), place.unwrap_or_default())
}

pub fn spoken_scene_of(engine: &EngineSnapshot) -> SpokenScene {
    let action = engine
        .last_operation
        .as_ref()
        .filter(|last| last.marker == engine.undo_marker)
        .map(|last| last.label.clone().into_owned());

    SpokenScene { marker: engine.undo_marker, action, scene: scene_words(engine) }
}

#[derive(Debug, Default)]
pub struct SceneSpeaker {
    heard: Option<SpokenScene>,
    waiting: Option<(SpokenScene, f64)>,
}

impl SceneSpeaker {
    pub fn said(&mut self, current: SpokenScene, now_seconds: f64) -> Option<String> {
        let Some(heard) = &self.heard else {
            self.heard = Some(current);

            return None;
        };

        if *heard == current {
            self.waiting = None;

            return None;
        }

        let since = self.waiting.as_ref().filter(|(waiting, _)| *waiting == current).map(|(_, since)| *since);
        let Some(since) = since else {
            self.waiting = Some((current, now_seconds));

            return None;
        };

        if now_seconds - since < SETTLE_SECONDS {
            return None;
        }

        let action = current.action.clone().filter(|_| heard.marker != current.marker);
        let said = match action {
            Some(action) => format!("{action}. {}", current.scene),
            None => current.scene.clone(),
        };

        self.heard = Some(current);
        self.waiting = None;

        Some(said)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene(pushed: u64, action: Option<&str>, words: &str) -> SpokenScene {
        SpokenScene {
            marker: HistoryMarker { pushed, depth: 1, continued: 0 },
            action: action.map(str::to_owned),
            scene: words.to_owned(),
        }
    }

    #[test]
    fn an_action_is_said_once_with_what_it_left() {
        let mut speaker = SceneSpeaker::default();
        let moved = scene(2, Some("Move"), "Cube, at X 1 m");

        assert_eq!(speaker.said(scene(1, None, "Cube, at X 0 m"), 0.0), None, "the opening scene is not news");
        assert_eq!(speaker.said(moved.clone(), 1.0), None);
        assert_eq!(speaker.said(moved.clone(), 1.4).as_deref(), Some("Move. Cube, at X 1 m"));
        assert_eq!(speaker.said(moved, 2.0), None);
    }

    #[test]
    fn a_drag_is_silent_until_it_rests() {
        let mut speaker = SceneSpeaker::default();

        speaker.said(scene(1, None, "at 0"), 0.0);

        for step in 1..20 {
            let seconds = f64::from(step) * 0.1;

            assert_eq!(speaker.said(scene(1, None, &format!("at {step}")), seconds), None);
        }

        assert_eq!(speaker.said(scene(1, None, "at 19"), 2.5).as_deref(), Some("at 19"));
    }

    #[test]
    fn a_change_of_selection_alone_repeats_no_action() {
        let mut speaker = SceneSpeaker::default();

        speaker.said(scene(1, Some("Move"), "Cube"), 0.0);
        speaker.said(scene(1, Some("Move"), "Lamp"), 1.0);

        assert_eq!(speaker.said(scene(1, Some("Move"), "Lamp"), 1.5).as_deref(), Some("Lamp"));
    }
}
