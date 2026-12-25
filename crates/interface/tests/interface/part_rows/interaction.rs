mod preference_record;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::screen::preferences_area::PreferencesArea;

use preference_record::{display_toggles, displayed_toggle, preference_atlas};

#[test]
fn preferences_display_emits_one_typed_property_edit_per_toggle_click() {
    let mut atlas = preference_atlas();

    for toggle in display_toggles() {
        let mut area = PreferencesArea::new();
        let target = displayed_toggle(&mut area, &mut atlas, &toggle);
        let rect = target.rect;
        let point = RegionPoint { x: rect.x + rect.width * 0.5, y: rect.y + rect.height * 0.5 };
        let modifiers = KeyModifiers::default();
        let button = LogicalPointerButton::Primary;
        let events = [
            RegionEvent::PointerMoved { point, modifiers },
            RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 },
            RegionEvent::PointerReleased { point, button, modifiers },
        ];
        let commands: Vec<_> = events.iter().flat_map(|event| area.respond(event).commands).collect();
        let edits: Vec<_> = commands
            .iter()
            .filter_map(|command| match command {
                RegionCommand::SetProperty { field, value: chosen, .. } => Some((field.path(), chosen.clone())),
                _ => None,
            })
            .collect();

        assert_eq!(edits, [(toggle.path.as_str(), ShownValue::Flag(!toggle.initial))]);
    }
}
