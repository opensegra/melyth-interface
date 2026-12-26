use melyth_action_values::preference_values::playback_editors::PlayInEditor;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::preference_defaults::PreferenceDefaults;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

pub const SCREEN_OWNER: &str = "Screen";
const FOLLOW_FIELD: &str = "use_follow";
const FOLLOW_KEY: &str = "playback.useFollow";

pub fn plays_in(defaults: &PreferenceDefaults, editor: PlayInEditor) -> bool {
    defaults.flag(&editor.preference_key(), editor.is_on_at_first())
}

pub fn follows_current_frame(defaults: &PreferenceDefaults) -> bool {
    defaults.flag(FOLLOW_KEY, false)
}

fn screen_field_of(path: &str) -> Option<&str> {
    path.split_once('.').filter(|(owner, _)| *owner == SCREEN_OWNER).map(|(_, field)| field)
}

fn play_in_editor_of(field: &str) -> Option<PlayInEditor> {
    PlayInEditor::ALL.into_iter().find(|editor| editor.identifier() == field)
}

pub fn screen_row_of(defaults: &PreferenceDefaults, path: &str) -> Option<LiveProperty> {
    let field = screen_field_of(path)?;
    let on = match field {
        FOLLOW_FIELD => follows_current_frame(defaults),
        _ => plays_in(defaults, play_in_editor_of(field)?),
    };

    Some(settable_row(ShownValue::Flag(on), PropertyControl::Toggle))
}

pub fn changed_screen_row(path: &str, shown: &ShownValue) -> Option<PreferenceDefaults> {
    let ShownValue::Flag(on) = shown else { return None };
    let field = screen_field_of(path)?;
    let key = match field {
        FOLLOW_FIELD => FOLLOW_KEY.to_owned(),
        _ => play_in_editor_of(field)?.preference_key(),
    };
    let mut changed = PreferenceDefaults::default();

    changed.set(&key, *on);

    Some(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_play_in_row_reads_back_what_was_stored() {
        for editor in PlayInEditor::ALL {
            let path = format!("Screen.{}", editor.identifier());
            let first = screen_row_of(&PreferenceDefaults::default(), &path).map(|row| row.value);
            let turned = ShownValue::Flag(!editor.is_on_at_first());
            let stored = changed_screen_row(&path, &turned).unwrap_or_default();

            assert_eq!(first, Some(ShownValue::Flag(editor.is_on_at_first())));
            assert_eq!(screen_row_of(&stored, &path).map(|row| row.value), Some(turned));
        }
    }

    #[test]
    fn following_the_current_frame_is_off_at_first() {
        let stored = changed_screen_row("Screen.use_follow", &ShownValue::Flag(true)).unwrap_or_default();

        assert!(!follows_current_frame(&PreferenceDefaults::default()));
        assert!(follows_current_frame(&stored));
        assert!(screen_row_of(&stored, "Scene.use_follow").is_none());
    }
}
