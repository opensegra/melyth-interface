use melyth_action_values::preference_values::interface_preferences::shows_developer_extras;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::region::live_property::LiveProperty;

pub const VIEW_PREFERENCES_ROOT: &str = "preferences.view";
const DEVELOPER_EXTRAS_FIELD: &str = "show_developer_ui";

fn is_developer_extras(path: &str) -> bool {
    path.strip_prefix(VIEW_PREFERENCES_ROOT).and_then(|rest| rest.strip_prefix('.')) == Some(DEVELOPER_EXTRAS_FIELD)
}

pub fn preference_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    is_developer_extras(path).then(|| LiveProperty {
        value: ShownValue::Flag(shows_developer_extras(&engine.animation_area().defaults)),
        control: None,
        settable: false,
        arrives: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_developer_extras_is_read_from_the_view_preferences() {
        assert!(is_developer_extras("preferences.view.show_developer_ui"));
        assert!(!is_developer_extras("preferences.view.show_tooltips"));
        assert!(!is_developer_extras("scene.show_developer_ui"));
    }
}
