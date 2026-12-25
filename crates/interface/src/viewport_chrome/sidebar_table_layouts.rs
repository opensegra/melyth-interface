use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::panel_definition::PanelDefinition;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tabs, property_paths_of, region_layout_of};
use crate::viewport_chrome::setting_path::SettingOwner;
use crate::viewport_chrome::sidebar_panels::{LOCK_OBJECT_PATH, SIDEBAR_TABLES, SIDEBAR_VIEW_TABLE, object_choices};
use crate::viewport_chrome::sidebar_view_panels::{LOCAL_CAMERA_PATH, camera_choices};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;

const SIDEBAR_OWNER_ROOTS: [(&str, &str); 4] = [
    ("sidebar:SpaceView3D", "view"),
    ("sidebar:RegionView3D", "view.quad_view"),
    ("sidebar:View3DOverlay", "view.overlays"),
    ("sidebar:View3DCursor", "scene.cursor"),
];

fn chosen_property(options: Vec<ChoiceOption>, shown: Option<&ShownValue>) -> LiveProperty {
    LiveProperty {
        value: shown.cloned().unwrap_or(ShownValue::Choice(String::new())),
        control: Some(PropertyControl::Choice { options, expanded: false }),
        settable: true,
        arrives: None,
    }
}

fn object_pointer_property(engine_value: &ShownValue, objects: &[String]) -> LiveProperty {
    let chosen = match engine_value {
        ShownValue::Text(name) | ShownValue::Choice(name) => ShownValue::Choice(name.clone()),
        _ => ShownValue::Choice(String::new()),
    };

    chosen_property(object_choices(objects), Some(&chosen))
}

fn is_object_pointer_path(path: &str, object_pointers: &[&str]) -> bool {
    object_pointers.iter().any(|property| path.ends_with(&format!(".{property}")))
}

pub fn insert_sidebar_table_layouts(
    panels: &mut ViewportPanelsSnapshot,
    mut content: PropertiesContent,
    object_pointers: &[&str],
    poll_reads: &[(&'static str, ShownValue)],
    read_engine: &mut dyn FnMut(&str) -> LiveProperty,
) {
    content
        .owner_roots
        .extend(SIDEBAR_OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())));

    let sidebar_panels = panels_of_tabs(&SIDEBAR_TABLES, &content);

    for table in SIDEBAR_TABLES {
        let kept: Vec<PanelDefinition> = sidebar_panels.iter().filter(|panel| panel.tab == table).cloned().collect();
        let mut live: HashMap<String, LiveProperty> = property_paths_of(&kept)
            .into_iter()
            .filter(|path| SettingOwner::parse(path) != SettingOwner::View)
            .map(|path| {
                let property = read_engine(&path);
                let property = if is_object_pointer_path(&path, object_pointers) {
                    object_pointer_property(&property.value, &panels.objects)
                } else {
                    property
                };

                (path, property)
            })
            .collect();

        for (path, property) in &live {
            panels.values.insert(path.clone(), property.value.clone());
        }

        panels.values.extend(poll_reads.iter().map(|(path, shown)| ((*path).to_owned(), shown.clone())));

        if table == SIDEBAR_VIEW_TABLE {
            live.insert(
                LOCAL_CAMERA_PATH.to_owned(),
                chosen_property(camera_choices(&panels.sidebar.cameras), panels.values.get(LOCAL_CAMERA_PATH)),
            );
            live.insert(
                LOCK_OBJECT_PATH.to_owned(),
                chosen_property(object_choices(&panels.objects), panels.values.get(LOCK_OBJECT_PATH)),
            );
        }

        let layout = region_layout_of(&kept, &HashMap::new(), &live, &panels.values, &content.states);

        panels.table_layouts.insert(table.to_owned(), layout);
    }
}
