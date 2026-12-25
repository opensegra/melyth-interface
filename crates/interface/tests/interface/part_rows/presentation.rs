mod preference_record;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::hit_path::hit_list::{HitAction, WidgetKind};
use melyth_interface::screen::preferences_area::PreferencesArea;

use preference_record::{display_toggles, displayed_toggle, preference_atlas};

#[test]
fn preferences_display_presents_the_recorded_toggles() {
    let mut atlas = preference_atlas();
    let mut area = PreferencesArea::new();

    for toggle in display_toggles() {
        let target = displayed_toggle(&mut area, &mut atlas, &toggle);
        let HitAction::SetProperty { current, .. } = target.action else {
            panic!("{} does not expose a property action", toggle.path);
        };

        assert_eq!(target.kind, WidgetKind::Toggle, "{}", toggle.path);
        assert!(target.enabled, "{}", toggle.path);
        assert_eq!(current, ShownValue::Flag(toggle.initial), "{}", toggle.path);
    }
}
