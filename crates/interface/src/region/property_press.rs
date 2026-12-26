use melyth_action_values::io::export::property::PropertyKind;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::property_reading::PropertyReading;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::list_row_names::ROW_NAME_PREFIX;
use crate::region::animated_action_rows::action_row_request;
use crate::region::annotation_rows::annotation_request;
use crate::region::brush_texture_rows::brush_texture_request;
use crate::region::clip_editor_rows::clip_editor_request;
use crate::region::clip_marker_rows::clip_marker_request;
use crate::region::collection_exporter_rows::exporter_request;
use crate::region::collection_importer_rows::importer_request;
use crate::region::custom_property_reading::custom_property_request;
use crate::region::gltf_variant_rows::gltf_variant_request;
use crate::region::light_link_reading::light_link_request;
use crate::region::list_row_edits::list_row_rename;
use crate::region::live_property_reading::parse_engine_path;
use crate::region::melyth_region_data_blocks::data_block_browse_request;
use crate::region::melyth_region_node_modifier::node_modifier_property_request;
use crate::region::melyth_region_node_view::node_view_request;
use crate::region::melyth_region_widgets::parse_widget_property_request;
use crate::region::paint_curve_requests::paint_curve_request;
use crate::region::palette_requests::palette_request;
use crate::region::plane_track_image_rows::plane_track_image_request;
use crate::region::pointer_pickers::pointer_browse_request;
use crate::region::scene_list_rows::scene_list_check_request;
use crate::region::selected_curve_rows::selected_curve_request;
use crate::region::settings_row_reading::settings_row_request;
use crate::region::strip_tab_reading::strip_element_path;
use crate::region::stroke_layer_reading::stroke_mask_request;
use crate::region::symmetrize_rows::symmetrize_request;
use crate::region::text_editor_rows::text_editor_request;
use crate::region::workspace_rows::workspace_request;

pub fn property_action_of(
    engine: &dyn SnapshotReads,
    path: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
) -> Option<Action> {
    if path.starts_with(ROW_NAME_PREFIX) {
        return list_row_rename(engine, path, shown);
    }

    let element = strip_element_path(engine, path);
    let path = element.as_deref().unwrap_or(path);

    if let Some(built) = node_modifier_property_request(engine, path, shown) {
        return Some(built);
    }

    let mapped = pointer_browse_request(path, shown)
        .or_else(|| settings_row_request(engine, path, shown))
        .or_else(|| annotation_request(engine, path, shown, gesture))
        .or_else(|| exporter_request(engine, path, shown))
        .or_else(|| importer_request(engine, path, shown))
        .or_else(|| custom_property_request(engine, path, shown, gesture))
        .or_else(|| parse_widget_property_request(None, path, shown, gesture))
        .or_else(|| node_view_request(engine, engine.active_part(), path, shown, gesture))
        .or_else(|| action_row_request(path, shown))
        .or_else(|| palette_request(engine, None, path, shown))
        .or_else(|| paint_curve_request(engine, None, path, shown))
        .or_else(|| brush_texture_request(engine, None, path, shown))
        .or_else(|| plane_track_image_request(engine, path, shown))
        .or_else(|| data_block_browse_request(path, shown))
        .or_else(|| text_editor_request(path, shown))
        .or_else(|| clip_editor_request(path, shown))
        .or_else(|| clip_marker_request(engine, path, shown))
        .or_else(|| workspace_request(engine, path, shown))
        .or_else(|| scene_list_check_request(path, shown))
        .or_else(|| stroke_mask_request(engine, path, shown))
        .or_else(|| light_link_request(engine, path, shown))
        .or_else(|| selected_curve_request(path, shown, gesture))
        .or_else(|| symmetrize_request(engine, path, shown))
        .or_else(|| gltf_variant_request(path, shown));
    if mapped.is_some() {
        return mapped;
    }

    let path = parse_engine_path(path).ok()?;
    let reading = engine.property_reading(&path);
    let property_value = match (&reading, shown) {
        (Some(reading), ShownValue::Choice(member)) if reading.kind == PropertyKind::EnumFlags => {
            flags_with_switched(reading, member)
        }
        _ => property_value_of(shown, reading.as_ref().map(|reading| reading.kind))?,
    };

    Some(Action::Data(DataAction::SetProperty { path, value: property_value, scope: Default::default(), gesture }))
}

fn flags_with_switched(reading: &PropertyReading, member: &str) -> PropertyValue {
    let held = match &reading.value {
        Some(PropertyValue::Flags(held)) => held.as_slice(),
        _ => &[],
    };
    let is_held = |identifier: &str| held.iter().any(|flag| flag.eq_ignore_ascii_case(identifier));

    PropertyValue::Flags(
        reading
            .choices
            .iter()
            .map(|choice| &choice.identifier)
            .filter(|identifier| is_held(identifier) != identifier.eq_ignore_ascii_case(member))
            .cloned()
            .collect(),
    )
}

fn property_value_of(shown: &ShownValue, element_kind: Option<PropertyKind>) -> Option<PropertyValue> {
    match shown {
        ShownValue::Flag(flag) => Some(PropertyValue::Boolean(*flag)),
        ShownValue::Whole(whole) => Some(PropertyValue::Int(*whole)),
        ShownValue::Real(real) => Some(PropertyValue::Float(*real)),
        ShownValue::Reals(reals) => Some(match element_kind {
            Some(PropertyKind::Boolean) => PropertyValue::Booleans(reals.iter().map(|real| *real != 0.0).collect()),
            Some(PropertyKind::Int) => PropertyValue::Ints(reals.iter().map(|real| *real as i64).collect()),
            _ => PropertyValue::Floats(reals.clone()),
        }),
        ShownValue::Flags(flags) => Some(PropertyValue::Booleans(flags.clone())),
        ShownValue::Choice(choice) => Some(PropertyValue::Choice(choice.clone())),
        ShownValue::Text(text) => Some(PropertyValue::Text(text.clone())),
        ShownValue::Missing => None,
    }
}
