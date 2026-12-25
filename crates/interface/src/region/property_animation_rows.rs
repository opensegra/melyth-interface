use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::key_state::KeyState;
use melyth_engine_session::snapshot_reads::SnapshotReads;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::property_animation::PropertyAnimation;
use crate::popup::menu_list_spec::MenuRow;
use crate::region::live_property_reading::parse_engine_path;

const KEY_ICON: &str = "KEY_HLT";
const CLEAR_KEY_ICON: &str = "KEY_DEHLT";
const GRAPH_ICON: &str = "GRAPH";
const DRIVER_ICON: &str = "DRIVER";
const REMOVE_ICON: &str = "X";
const KEYING_SET_ICON: &str = "KEYINGSET";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PropertyAnimationFacts {
    pub is_element: bool,
    pub animatable: bool,
    pub keyed_now: bool,
    pub animated: bool,
    pub driven: bool,
    pub has_copied_driver: bool,
}

impl PropertyAnimationFacts {
    fn of_states(states: &[KeyState], is_element: bool) -> Self {
        let any = |wanted: &[KeyState]| states.iter().any(|state| wanted.contains(state));

        Self {
            is_element,
            animatable: !states.is_empty(),
            keyed_now: any(&[KeyState::Keyed]),
            animated: any(&[KeyState::Keyed, KeyState::Animated, KeyState::Changed]),
            driven: any(&[KeyState::Driven]),
            has_copied_driver: false,
        }
    }
}

pub fn property_animation_facts(engine: &dyn SnapshotReads, path: &str) -> PropertyAnimationFacts {
    let Ok(parsed) = parse_engine_path(path) else { return PropertyAnimationFacts::default() };
    let states = engine.property_key_states(&parsed).unwrap_or_default();

    PropertyAnimationFacts {
        has_copied_driver: engine.has_copied_driver(),
        ..PropertyAnimationFacts::of_states(&states, parsed.index.is_some())
    }
}

struct SectionRows<'path> {
    path: &'path str,
    rows: Vec<MenuRow>,
    starts_group: bool,
}

impl SectionRows<'_> {
    fn begin_section(&mut self) {
        self.starts_group = !self.rows.is_empty();
    }

    fn add(&mut self, edit: PropertyAnimation, label: &str, icon: Option<&str>) {
        self.rows.push(MenuRow {
            key: edit.row_key(),
            label: label.to_owned(),
            icon: icon.map(str::to_owned),
            starts_group: std::mem::take(&mut self.starts_group),
            operation: Some(ChoiceMenuOperation::Region(PressedOperation::PropertyAnimation {
                path: self.path.to_owned(),
                edit,
            })),
            ..MenuRow::default()
        });
    }

    fn add_pair(
        &mut self,
        facts: PropertyAnimationFacts,
        edit: fn(bool) -> PropertyAnimation,
        (whole, single, only): (&str, &str, &str),
        icon: Option<&str>,
    ) {
        if !facts.is_element {
            self.add(edit(true), only, icon);

            return;
        }

        self.add(edit(true), whole, icon);
        self.add(edit(false), single, None);
    }

    fn add_keyframe_rows(&mut self, facts: PropertyAnimationFacts) {
        let insert = |all| PropertyAnimation::InsertKeyframes { all };

        if facts.keyed_now {
            self.add_pair(
                facts,
                insert,
                ("Replace Keyframes", "Replace Single Keyframe", "Replace Keyframe"),
                Some(KEY_ICON),
            );
            self.add_pair(
                facts,
                |all| PropertyAnimation::DeleteKeyframes { all },
                ("Delete Keyframes", "Delete Single Keyframe", "Delete Keyframe"),
                None,
            );
            self.begin_section();
        } else if !facts.driven {
            self.add_pair(
                facts,
                insert,
                ("Insert Keyframes", "Insert Single Keyframe", "Insert Keyframe"),
                Some(KEY_ICON),
            );
        }

        if facts.animated {
            self.add_pair(
                facts,
                |all| PropertyAnimation::ClearKeyframes { all },
                ("Clear Keyframes", "Clear Single Keyframes", "Clear Keyframes"),
                Some(CLEAR_KEY_ICON),
            );
            self.begin_section();
            self.add_pair(
                facts,
                |all| PropertyAnimation::ViewInGraphEditor { all },
                ("View All in Graph Editor", "View Single in Graph Editor", "View in Graph Editor"),
                facts.is_element.then_some(GRAPH_ICON),
            );
        }
    }

    fn add_paste_row(&mut self, facts: PropertyAnimationFacts) {
        if facts.has_copied_driver {
            self.add(PropertyAnimation::PasteDriver, "Paste Driver", None);
        }
    }

    fn add_driver_rows(&mut self, facts: PropertyAnimationFacts) {
        if facts.driven {
            self.begin_section();
            self.add_pair(
                facts,
                |all| PropertyAnimation::RemoveDrivers { all },
                ("Delete Drivers", "Delete Single Driver", "Delete Driver"),
                Some(REMOVE_ICON),
            );
            self.add(PropertyAnimation::CopyDriver, "Copy Driver", None);
            self.add_paste_row(facts);
            self.add(PropertyAnimation::CopyDriverToSelected { all: false }, "Copy Driver to Selected", None);

            if facts.is_element {
                self.add(PropertyAnimation::CopyDriverToSelected { all: true }, "Copy All Drivers to Selected", None);
            }

            self.add(PropertyAnimation::EditDriver, "Edit Driver...", Some(DRIVER_ICON));
        } else if !facts.animated {
            self.begin_section();
            self.add(PropertyAnimation::AddDriver, "Add Driver...", Some(DRIVER_ICON));
            self.add_paste_row(facts);
        } else {
            return;
        }

        self.rows.push(MenuRow {
            key: OperatorId::SCREEN_DRIVERS_EDITOR_SHOW.idname().to_owned(),
            label: "Open Drivers Editor".to_owned(),
            operation: Some(ChoiceMenuOperation::Region(PressedOperation::of_operator(
                OperatorId::SCREEN_DRIVERS_EDITOR_SHOW,
            ))),
            ..MenuRow::default()
        });
    }

    fn add_keying_set_rows(&mut self, facts: PropertyAnimationFacts) {
        self.begin_section();
        self.add_pair(
            facts,
            |all| PropertyAnimation::AddToKeyingSet { all },
            ("Add All to Keying Set", "Add Single to Keying Set", "Add to Keying Set"),
            Some(KEYING_SET_ICON),
        );
        self.add(PropertyAnimation::RemoveFromKeyingSet, "Remove from Keying Set", None);
    }
}

pub fn property_animation_rows(path: &str, facts: PropertyAnimationFacts) -> Vec<MenuRow> {
    if !facts.animatable {
        return Vec::new();
    }

    let mut section = SectionRows { path, rows: Vec::new(), starts_group: false };

    section.add_keyframe_rows(facts);
    section.add_driver_rows(facts);
    section.add_keying_set_rows(facts);

    section.rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(states: &[KeyState], is_element: bool) -> Vec<String> {
        let facts = PropertyAnimationFacts::of_states(states, is_element);

        property_animation_rows("objects[\"Cube\"].location[0]", facts).into_iter().map(|row| row.label).collect()
    }

    #[test]
    fn a_still_element_offers_keys_a_driver_and_the_keying_set() {
        assert_eq!(
            labels(&[KeyState::None], true),
            [
                "Insert Keyframes",
                "Insert Single Keyframe",
                "Add Driver...",
                "Open Drivers Editor",
                "Add All to Keying Set",
                "Add Single to Keying Set",
                "Remove from Keying Set",
            ]
        );
    }

    #[test]
    fn paste_driver_shows_only_once_a_driver_is_copied() {
        for state in [KeyState::None, KeyState::Driven] {
            let still = PropertyAnimationFacts::of_states(&[state], true);
            let copied = PropertyAnimationFacts { has_copied_driver: true, ..still };
            let offers = |facts| {
                property_animation_rows("scene.gravity[0]", facts).iter().any(|row| row.label == "Paste Driver")
            };

            assert!(!offers(still) && offers(copied));
        }
    }

    #[test]
    fn a_keyed_property_offers_no_driver() {
        assert_eq!(
            labels(&[KeyState::Keyed], false),
            [
                "Replace Keyframe",
                "Delete Keyframe",
                "Clear Keyframes",
                "View in Graph Editor",
                "Add to Keying Set",
                "Remove from Keying Set",
            ]
        );
    }

    #[test]
    fn a_driven_property_edits_its_driver_and_takes_no_key() {
        let shown = labels(&[KeyState::Driven], true);

        assert_eq!(shown[0], "Delete Drivers");
        assert!(shown.iter().any(|label| label == "Edit Driver..."));
        assert!(!shown.iter().any(|label| label.starts_with("Insert") || label.starts_with("Add Driver")));
    }

    #[test]
    fn a_property_that_cannot_be_animated_has_no_animation_rows() {
        assert!(labels(&[], false).is_empty());
    }

    #[test]
    fn every_row_has_its_own_key() {
        for states in [[KeyState::None], [KeyState::Keyed], [KeyState::Driven]] {
            let facts = PropertyAnimationFacts::of_states(&states, true);
            let mut keys: Vec<String> =
                property_animation_rows("scene.gravity[0]", facts).into_iter().map(|row| row.key).collect();
            let shown = keys.len();

            keys.sort();
            keys.dedup();

            assert_eq!(keys.len(), shown, "{states:?}");
        }
    }
}
