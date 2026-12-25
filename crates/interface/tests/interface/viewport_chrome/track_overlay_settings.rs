use std::collections::HashMap;

use melyth_action_values::tracking::tracker::track_shape::TrackShape;
use melyth_engine_session::view_overlays::ViewOverlays;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::{
    TRACK_OVERLAY_FIELDS, ViewStructField, changed_struct, insert_track_overlay_values, parse_view_struct_field,
};

#[test]
fn the_view_shows_and_writes_the_track_settings_that_its_overlays_store() {
    let mut shown = HashMap::new();

    insert_track_overlay_values(&mut shown, &ViewOverlays::default());

    for field in TRACK_OVERLAY_FIELDS {
        assert!(shown.contains_key(&format!("view.{field}")), "{field} is shown");
        assert!(
            matches!(parse_view_struct_field(field), ViewStructField::Overlay(overlay) if overlay == field),
            "{field} is written to the overlays"
        );
    }

    assert_eq!(shown.get("view.tracks_display_type"), Some(&ShownValue::Choice("PLAIN_AXES".to_owned())));

    let chosen = ShownValue::Choice("SINGLE_ARROW".to_owned());
    let changed = changed_struct(&ViewOverlays::default(), "tracks_display_type", &chosen)
        .and_then(ViewOverlays::validated)
        .unwrap_or_else(|| panic!("the shape is written"));

    assert_eq!(changed.tracks_display_type, TrackShape::SingleArrow);
}
