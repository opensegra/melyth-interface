use melyth_action_values::text_buffer::text_editor_space::TextEditorSpace;
use melyth_actions::actions_text::text_action::TextAction;
use melyth_actions::actions_text::text_editor_settings::{TextEditorSettingsChange, TextPropertiesChange};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::region::live_property::LiveProperty;

pub const TEXT_SPACE_PREFIX: &str = "SpaceTextEditor.";
const INDENTATION: &str = "Text.indentation";
const TABS: &str = "TABS";
const SPACES: &str = "SPACES";
const INDENTATION_CHOICES: [(&str, &str); 2] = [(TABS, "Tabs"), (SPACES, "Spaces")];
const TAB_WIDTHS: (f64, f64) = (2.0, 8.0);

pub fn whole_number_control(minimum: f64, maximum: f64) -> PropertyControl {
    PropertyControl::Number { minimum, maximum, step: 1.0, precision: 0, unit: None, soft_range: None }
}

pub fn settable_row(value: ShownValue, control: PropertyControl) -> LiveProperty {
    LiveProperty { value, control: Some(control), settable: true, arrives: None }
}

pub fn whole_number_of(shown: &ShownValue) -> Option<i64> {
    match shown {
        ShownValue::Whole(whole) => Some(*whole),
        ShownValue::Real(real) => Some(real.round() as i64),
        _ => None,
    }
}

fn space_row(space: &TextEditorSpace, field: &str) -> Option<LiveProperty> {
    let flag = |on: bool| settable_row(ShownValue::Flag(on), PropertyControl::Toggle);
    let words = |text: &str| settable_row(ShownValue::Text(text.to_owned()), PropertyControl::Text);

    Some(match field {
        "text" => LiveProperty {
            value: ShownValue::Flag(space.text.is_some()),
            control: None,
            settable: false,
            arrives: None,
        },
        "find_text" => words(&space.find_text),
        "replace_text" => words(&space.replace_text),
        "use_match_case" => flag(space.match_case),
        "use_find_wrap" => flag(space.wrap_around),
        "use_find_all" => flag(space.find_all),
        "tab_width" => {
            settable_row(ShownValue::Whole(space.tab_width as i64), whole_number_control(TAB_WIDTHS.0, TAB_WIDTHS.1))
        }
        _ => return None,
    })
}

fn indentation_row(tabs_as_spaces: bool) -> LiveProperty {
    let options = INDENTATION_CHOICES
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect();
    let chosen = if tabs_as_spaces { SPACES } else { TABS };

    settable_row(ShownValue::Choice(chosen.to_owned()), PropertyControl::Choice { options, expanded: false })
}

pub fn text_editor_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if path == INDENTATION {
        return Some(indentation_row(engine.text(engine.shown_text()?)?.tabs_as_spaces));
    }

    space_row(engine.text_editor_space(), path.strip_prefix(TEXT_SPACE_PREFIX)?)
}

fn space_change(field: &str, shown: &ShownValue) -> Option<TextEditorSettingsChange> {
    let mut change = TextEditorSettingsChange::default();

    match (field, shown) {
        ("find_text", ShownValue::Text(text)) => change.find_text = Some(text.clone()),
        ("replace_text", ShownValue::Text(text)) => change.replace_text = Some(text.clone()),
        ("use_match_case", ShownValue::Flag(on)) => change.use_match_case = Some(*on),
        ("use_find_wrap", ShownValue::Flag(on)) => change.use_find_wrap = Some(*on),
        ("use_find_all", ShownValue::Flag(on)) => change.use_find_all = Some(*on),
        ("tab_width", _) => change.tab_width = Some(usize::try_from(whole_number_of(shown)?).ok()?),
        _ => return None,
    }

    Some(change)
}

pub fn text_editor_request(path: &str, shown: &ShownValue) -> Option<Action> {
    if path == INDENTATION {
        let ShownValue::Choice(chosen) = shown else { return None };
        let properties =
            TextPropertiesChange { indentation_spaces: Some(chosen == SPACES), ..TextPropertiesChange::default() };

        return Some(Action::Text(TextAction::SetProperties { text: None, properties }));
    }

    let settings = space_change(path.strip_prefix(TEXT_SPACE_PREFIX)?, shown)?;

    Some(Action::Text(TextAction::EditorSet { settings }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_find_and_replace_rows_show_the_engines_settings() {
        let space = TextEditorSpace { find_text: "cube".to_owned(), match_case: true, ..TextEditorSpace::default() };
        let shown = |field: &str| space_row(&space, field).map(|row| row.value);

        assert_eq!(shown("find_text"), Some(ShownValue::Text("cube".to_owned())));
        assert_eq!(shown("use_match_case"), Some(ShownValue::Flag(true)));
        assert_eq!(shown("use_find_wrap"), Some(ShownValue::Flag(true)));
        assert_eq!(shown("tab_width"), Some(ShownValue::Whole(4)));
        assert_eq!(shown("text"), Some(ShownValue::Flag(false)));
        assert_eq!(shown("margin_column"), None);
    }

    #[test]
    fn an_edited_row_changes_only_its_own_setting() {
        let edited = text_editor_request("SpaceTextEditor.replace_text", &ShownValue::Text("sphere".to_owned()));
        let settings =
            TextEditorSettingsChange { replace_text: Some("sphere".to_owned()), ..TextEditorSettingsChange::default() };

        assert_eq!(edited, Some(Action::Text(TextAction::EditorSet { settings })));
        assert_eq!(text_editor_request("SpaceTextEditor.show_margin", &ShownValue::Flag(true)), None);
    }

    #[test]
    fn indentation_is_a_property_of_the_shown_text() {
        let edited = text_editor_request(INDENTATION, &ShownValue::Choice(TABS.to_owned()));
        let properties = TextPropertiesChange { indentation_spaces: Some(false), ..TextPropertiesChange::default() };

        assert_eq!(edited, Some(Action::Text(TextAction::SetProperties { text: None, properties })));
    }
}
