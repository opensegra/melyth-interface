mod preference_record;

use std::collections::HashSet;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::fields::panel_field::PanelField;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::screen::preferences_area::PreferencesArea;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::node_id::InterfaceNodeId;

use preference_record::{display_toggles, displayed_toggle, preference_atlas};

const INDEPENDENT_DISPLAY_PATHS: [&str; 3] =
    ["Preferences.view.show_splash", "Preferences.use_recent_searches", "Preferences.show_hidden_ids"];

#[test]
fn independent_display_edits_repaint_only_their_retained_readers() {
    let mut atlas = preference_atlas();
    let toggles = display_toggles();

    for path in INDEPENDENT_DISPLAY_PATHS {
        let toggle = toggles
            .iter()
            .find(|toggle| toggle.path == path)
            .unwrap_or_else(|| panic!("Recorded Display toggle {path} is missing"));
        let mut area = PreferencesArea::new();
        let changed = ShownValue::Flag(!toggle.initial);

        displayed_toggle(&mut area, &mut atlas, toggle);

        let key = FieldKey::whole(PanelField::of(path).key());
        let part = area.sectioned_tree();
        let readers: HashSet<_> = part.widgets_reading(key).into_iter().collect();
        let builds = part.section_builds();
        let paints: Vec<_> = part
            .tree()
            .nodes
            .iter()
            .enumerate()
            .filter(|(_, node)| node.kind == InterfaceNodeKind::Widget)
            .map(|(index, node)| {
                let index = u32::try_from(index).unwrap_or_else(|error| panic!("Invalid widget index: {error}"));

                (InterfaceNodeId { index, generation: node.generation }, node.revisions.paint)
            })
            .collect();

        assert!(!readers.is_empty(), "{path} has no retained readers");
        assert!(area.adopt_preference_value(path, &changed));

        let target = displayed_toggle(&mut area, &mut atlas, toggle);
        let HitAction::SetProperty { current, .. } = target.action else {
            panic!("{path} does not expose a property action");
        };

        let part = area.sectioned_tree();
        let repainted: HashSet<_> = paints
            .into_iter()
            .filter_map(|(widget, prior)| {
                let node = part
                    .tree()
                    .node(widget)
                    .unwrap_or_else(|error| panic!("{path} replaced widget {widget:?}: {error:?}"));

                (node.revisions.paint != prior).then_some(widget)
            })
            .collect();

        assert_eq!(current, changed, "{path}");
        assert_eq!(part.section_builds(), builds, "{path}");
        assert!(!repainted.is_empty(), "{path} did not repaint");
        assert!(repainted.is_subset(&readers), "{path} repainted unrelated widgets {repainted:?} from {readers:?}");
    }
}
