use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::PanelLayout;
use crate::viewport_chrome::chrome_forms::{SIDEBAR_PANELS_FORM, form_panel, listed_entry, with_flag};
use crate::viewport_chrome::setting_path::{CUSTOM_PROPERTY_PREFIX, SettingChange};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_sidebar_snapshot::{
    CollectionMark, CollectionsFacts, CustomPropertyKind, MetaElementFacts, PointMedianFacts,
};

pub const LOCAL_COLLECTIONS_PATH: &str = "view.collections.local";
pub const COLLECTION_SHOWN_PREFIX: &str = "view.collections.shown:";
pub const COLLECTION_ISOLATE_PREFIX: &str = "view.collections.isolate:";
pub const CAMERA_TO_VIEW_PATH: &str = "view.lock_camera";
pub const LOCAL_CAMERA_ON_PATH: &str = "view.use_local_camera";
pub const LOCAL_CAMERA_PATH: &str = "view.camera";
pub const RENDER_REGION_PATH: &str = "view.use_render_border";
pub const QUAD_SHOWN_PATH: &str = "view.region_quadviews";
pub const QUAD_LOCKS_PATH: &str = "view.quad_view.lock_rotation";
pub const QUAD_SYNCS_PATH: &str = "view.quad_view.show_sync_view";
pub const QUAD_CLIPS_PATH: &str = "view.quad_view.use_box_clip";
pub const STEREO_PREFIX: &str = "view.";
pub const VIEWS_FORMAT_PATH: &str = "render.views_format";
pub const POINT_MEDIAN_PREFIX: &str = "median.point.";

const COLLECTIONS_LIST: &str = "sidebar.collections";
const COLLECTION_GROUP_KEY: &str = "sidebar.collection_group:";
const COLLECTION_PARENT_SHOWN_KEY: &str = "sidebar.collection_parent_shown:";
const COLLECTION_ISOLATE_KEY: &str = "isolate:";
const CUSTOM_PROPERTIES_LIST: &str = "sidebar.custom_properties";
const CUSTOM_LENGTH_KEY: &str = "sidebar.custom_length:";

pub fn custom_property_path(name: &str) -> String {
    format!("{CUSTOM_PROPERTY_PREFIX}{name}")
}

pub fn point_median_path(field: &str) -> String {
    format!("{POINT_MEDIAN_PREFIX}{field}")
}

fn collection_mark_icon(mark: CollectionMark) -> &'static str {
    match mark {
        CollectionMark::HoldsSelected => "LAYER_ACTIVE",
        CollectionMark::HoldsObjects => "LAYER_USED",
        CollectionMark::HoldsNothing => "",
    }
}

pub fn collections_panel(collections: &CollectionsFacts) -> Option<PanelLayout> {
    let mut values = AppWindowSnapshot::default();
    let mut entries = Vec::new();

    for row in &collections.rows {
        let id = row.id.to_string();
        let isolate = SettingChange::new(&format!("{COLLECTION_ISOLATE_PREFIX}{id}"), ShownValue::Flag(true));

        values = with_flag(values, &format!("{COLLECTION_GROUP_KEY}{id}"), row.starts_group);
        values = with_flag(values, &format!("{COLLECTION_PARENT_SHOWN_KEY}{id}"), row.parent_shown);
        values = with_flag(values, &format!("{COLLECTION_SHOWN_PREFIX}{id}"), row.shown);
        values = values.with_operation(&format!("{COLLECTION_ISOLATE_KEY}{id}"), PressedOperation::Setting(isolate));
        entries.push(listed_entry(id, row.name.clone(), collection_mark_icon(row.mark)));
    }

    form_panel(SIDEBAR_PANELS_FORM, "collections", &values.with_list(COLLECTIONS_LIST, entries))
}

pub fn camera_choices(cameras: &[String]) -> Vec<ChoiceOption> {
    cameras
        .iter()
        .map(|name| ChoiceOption {
            identifier: name.clone(),
            label: name.clone(),
            icon: Some("CAMERA_DATA".to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn custom_kind_word(kind: CustomPropertyKind) -> &'static str {
    match kind {
        CustomPropertyKind::Real | CustomPropertyKind::Whole => "number",
        CustomPropertyKind::Flag => "flag",
        CustomPropertyKind::Text => "text",
        CustomPropertyKind::Reals(_) => "reals",
        CustomPropertyKind::Other => "other",
    }
}

pub fn custom_properties_panel(snapshot: &ViewportChromeSnapshot) -> Option<PanelLayout> {
    let properties = &snapshot.panels.sidebar.custom_properties;
    if properties.is_empty() {
        return None;
    }

    let mut values = AppWindowSnapshot::default();
    let mut entries = Vec::new();

    for property in properties {
        let path = custom_property_path(&property.name);

        if let CustomPropertyKind::Reals(length) = property.kind {
            values = values.with_text(&format!("{CUSTOM_LENGTH_KEY}{path}"), &length.to_string());
        }

        entries.push(listed_entry(path, property.name.clone(), custom_kind_word(property.kind)));
    }

    form_panel(SIDEBAR_PANELS_FORM, "custom_properties", &values.with_list(CUSTOM_PROPERTIES_LIST, entries))
}

pub fn point_median_panel(median: &PointMedianFacts) -> Option<PanelLayout> {
    let mut values = with_flag(AppWindowSnapshot::default(), "sidebar.points", median.points > 0);

    values = with_flag(values, "sidebar.single_point", median.single);
    values = with_flag(values, "sidebar.nurbs_weight", median.nurbs_weight);
    values = with_flag(values, "sidebar.softbody_weight", median.softbody_weight);
    values = with_flag(values, "sidebar.radius", median.radius);
    values = with_flag(values, "sidebar.tilt", median.tilt);

    form_panel(SIDEBAR_PANELS_FORM, "point_median", &values.with_text("sidebar.point_heading", &median.heading))
}

pub fn meta_element_path(root: &str, field: &str) -> String {
    format!("{root}.{field}")
}

pub fn meta_size_fields(element_type: &str) -> &'static [(&'static str, &'static str)] {
    match element_type {
        "CUBE" | "ELLIPSOID" => &[("size_x", "X"), ("size_y", "Y"), ("size_z", "Z")],
        "CAPSULE" => &[("size_x", "X")],
        "PLANE" => &[("size_x", "X"), ("size_y", "Y")],
        _ => &[],
    }
}

pub fn meta_element_panel(element: Option<&MetaElementFacts>) -> Option<PanelLayout> {
    let values = with_flag(AppWindowSnapshot::default(), "sidebar.meta_element", element.is_some());
    let values = match element {
        Some(element) => {
            values.with_text("sidebar.meta_root", &element.root).with_text("sidebar.meta_type", &element.element_type)
        }
        None => values,
    };

    form_panel(SIDEBAR_PANELS_FORM, "meta_element", &values)
}
