use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_panels_glue::apply_chrome_action;
use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_action_values::document::workspace_tool_type::WorkspaceToolType;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::viewport_chrome::viewport_setting_press::{profile_edit_plan, tool_settings_plan};

use melyth_action_values::grease_pencil::tool::ToolSettings;

use melyth_interface::region::live_property_reading::live_property_of;

use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::variant_name;
use melyth_interface_draw::area_drag::AreaDrag;
use melyth_interface_draw::layout_tree::PropertyControl;

use melyth_interface::operations::row_operation::RampEdit;
use melyth_interface::region::color_ramp_content::RAMP_PREFIX;
use melyth_interface::region::melyth_region_modifier_content::CURVE_MAPPING_PREFIX;
use melyth_interface::region::melyth_region_widgets::{area_drag_request, ramp_stop_request};
use melyth_interface::region::stroke_brush_owner::{stroke_brush_name, stroke_brush_type};
use melyth_interface::region::unified_paint_owner::paint_owner_root_of;
use melyth_interface::viewport_chrome::annotation_tool_header::annotation_header_rows;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;
use melyth_interface::viewport_chrome::curves_tool_header::curves_header_rows;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::parse_orientation_slot;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::slot_choice;
use melyth_interface::viewport_chrome::melyth_viewport_tool_header_glue::{
    ACTIVE_DRAG, DIRECTION_IDENTIFIER, DRAG_KEY, PRESSURE_ICON, SCENE_PREFIX, bevel_profile_of, brush_paint_mode,
    chosen_tools_of, expanded_direction, insert_scene_values, is_header_shown, kept_kind, listed_choices,
    live_identifiers, orientation_slot_of, paint_settings_path, shown_tool_values, stored_change,
};
use melyth_interface::viewport_chrome::setting_path::DEGREES_SUFFIX;
use melyth_interface::viewport_chrome::stroke_tool_header::{stroke_header_rows, stroke_shape_header_row};
use melyth_interface::viewport_chrome::tool_header_kinds::tool_header_kinds_of;
use melyth_interface::viewport_chrome::tool_header_layout::{
    ORIENTATION_KEY, tool_header_orientation_options, tool_header_path, tool_header_popup_layout,
};
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_interface::viewport_chrome::viewport_popup_kind::TOOL_HEADER_PANEL_ID;
use melyth_interface::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

use melyth_interface::view_state::active_tool_state::ActiveToolState;

pub fn insert_tool_header(
    snapshot: &mut ViewportChromeSnapshot,
    engine: &dyn SnapshotReads,
    active_tool: &ActiveToolState,
) {
    let shown_values = shown_tool_values(active_tool);
    let settings = engine.tool_settings();
    let mode = snapshot.mode;
    let draws_shape = snapshot.active_tool_draws_stroke_shape();
    let panels = &mut snapshot.panels;

    let chosen = active_tool.chosen.clone();
    let tools = chosen_tools_of(&chosen);

    panels.tool_header.kinds = tool_header_kinds_of(mode, &tools);
    for (key, shown) in shown_values.into_iter().filter(|(_, shown)| is_header_shown(shown)) {
        panels.values.insert(tool_header_path(&key), shown);
    }

    for (key, titles) in &active_tool.choices {
        panels.choices.insert(tool_header_path(key), listed_choices(titles));
    }

    insert_scene_values(panels, settings);

    let slot = orientation_slot_of(mode, &tools);

    if let Some(found) = slot.and_then(|slot| settings.tool_orientations.get(slot)) {
        panels.values.insert(tool_header_path(ORIENTATION_KEY), ShownValue::Choice(slot_choice(found, settings)));
    }

    let custom_names: Vec<String> = settings.custom_orientations.iter().map(|custom| custom.name.clone()).collect();

    panels.choices.insert(tool_header_path(ORIENTATION_KEY), tool_header_orientation_options(&custom_names));

    let drag_tool = active_tool.drag_tool.clone();
    let uses_active = variant_name(&settings.workspace_tool_type) == Some("default".to_owned());

    panels.values.insert(
        tool_header_path(DRAG_KEY),
        ShownValue::Choice(if uses_active { ACTIVE_DRAG.to_owned() } else { drag_tool }),
    );

    let live_rows = match tools.annotate_tool_title {
        Some(title) => annotation_header_rows(engine, title),
        None => live_header_rows(engine, mode, &panels.tool_header.kinds),
    };

    insert_live_rows(panels, live_rows);
    if draws_shape {
        insert_live_rows(panels, vec![stroke_shape_header_row(engine)]);
    }

    let brush = brush_paint_mode(mode).and_then(|paint| engine.active_brush(paint));

    panels.tool_header.curves_brush_type =
        brush.as_ref().filter(|_| mode == ChromeMode::SculptCurves).map(|brush| brush.common.curves_sculpt_brush_type);
    let stroke_mode = mode.grease_pencil_object_mode();

    panels.tool_header.stroke_brush_type = stroke_mode.and_then(|stroke| stroke_brush_type(engine, stroke));
    panels.tool_header.brush_name = brush.map(|brush| brush.name).or_else(|| stroke_brush_name(engine, stroke_mode?));
    panels.tool_header.dynamic_topology =
        (mode == ChromeMode::Sculpt).then(|| engine.tool_mode_facts().dynamic_topology);
    panels.tool_header.bevel_profile = bevel_profile_of(settings);

    let layout = tool_header_popup_layout(snapshot);

    snapshot.panels.table_layouts.insert(TOOL_HEADER_PANEL_ID.to_owned(), layout);
}

fn apply_tool_settings(melyth: &mut MelythEngine, settings: ToolSettings) -> bool {
    let plan = tool_settings_plan(settings);

    melyth.engine.perform_press_plan(plan)
}

fn changed_scene_setting(melyth: &mut MelythEngine, key: &str, shown: &ShownValue) -> bool {
    let (key, shown) = match key.strip_suffix(DEGREES_SUFFIX) {
        Some(stripped) => match shown {
            ShownValue::Real(degrees) => (stripped, ShownValue::Real(degrees.to_radians())),
            _ => return false,
        },
        None => (key, shown.clone()),
    };
    let mut settings = melyth.engine.published_snapshot().tool_settings().clone();

    if shown == ShownValue::Missing || !settings.set_field(key, &shown) {
        return false;
    }

    apply_tool_settings(melyth, settings)
}

fn changed_orientation(melyth: &mut MelythEngine, shown: &ShownValue) -> bool {
    let ShownValue::Choice(choice) = shown else { return false };

    let chosen = melyth.active_tool.chosen.clone();
    let mode = chrome_mode_of(&*melyth.engine.published_snapshot());
    let Some(slot) = orientation_slot_of(mode, &chosen_tools_of(&chosen)) else { return false };

    let mut settings = melyth.engine.published_snapshot().tool_settings().clone();
    let Some(chosen) = parse_orientation_slot(choice, &settings) else { return false };
    let Some(entry) = settings.tool_orientations.get_mut(slot) else { return false };

    *entry = chosen;

    apply_tool_settings(melyth, settings)
}

fn changed_drag(melyth: &mut MelythEngine, shown: &ShownValue) -> bool {
    let ShownValue::Choice(choice) = shown else { return false };

    let uses_active = choice == ACTIVE_DRAG;
    let mut settings = melyth.engine.published_snapshot().tool_settings().clone();

    settings.workspace_tool_type = if uses_active { WorkspaceToolType::Default } else { WorkspaceToolType::Fallback };

    let applied = apply_tool_settings(melyth, settings);

    if !uses_active {
        melyth.active_tool.change_drag_tool(choice);
    }

    applied
}

pub fn apply_tool_header_setting(melyth: &mut MelythEngine, key: &str, shown: &ShownValue) -> bool {
    if let Some(scene_key) = key.strip_prefix(SCENE_PREFIX) {
        return changed_scene_setting(melyth, scene_key, shown);
    }

    match key {
        ORIENTATION_KEY => changed_orientation(melyth, shown),
        DRAG_KEY => changed_drag(melyth, shown),
        _ => {
            if *shown == ShownValue::Missing {
                return false;
            }

            let current = shown_tool_values(&melyth.active_tool).get(key).cloned();
            let changed = kept_kind(current.as_ref(), shown.clone());

            stored_change(&mut melyth.active_tool, key, changed)
        }
    }
}

pub fn apply_ramp_stop(melyth: &mut MelythEngine, ramp: &str, edit: RampEdit) -> bool {
    let snapshot = melyth.engine.published_snapshot();
    let content = properties_content_of(&*snapshot, snapshot.active_part(), None);

    ramp_stop_request(&content, ramp, edit).is_some_and(|action| apply_chrome_action(melyth, action))
}

pub fn apply_area_drag(melyth: &mut MelythEngine, drag: &AreaDrag, adjusts_last_operation: bool) -> bool {
    let snapshot = melyth.engine.published_snapshot();
    let edits_shown_curve =
        [CURVE_MAPPING_PREFIX, RAMP_PREFIX].iter().any(|prefix| drag.control_id.starts_with(prefix));

    if edits_shown_curve && !adjusts_last_operation {
        let content = properties_content_of(&*snapshot, snapshot.active_part(), None);

        return area_drag_request(&content, drag).is_some_and(|action| apply_chrome_action(melyth, action));
    }

    let plan = profile_edit_plan(&*snapshot, drag, adjusts_last_operation);

    melyth.engine.perform_press_plan(plan)
}

fn live_path_of(engine: &dyn SnapshotReads, settings: &str, identifier: &str) -> String {
    format!("{}.{identifier}", paint_owner_root_of(engine, settings, identifier))
}

pub fn live_header_rows(
    engine: &dyn SnapshotReads,
    mode: ChromeMode,
    kinds: &[String],
) -> Vec<(LiveHeaderRow, ShownValue)> {
    if mode == ChromeMode::SculptCurves {
        return curves_header_rows(engine);
    }
    if let Some(stroke_mode) = mode.grease_pencil_object_mode() {
        return stroke_header_rows(engine, stroke_mode);
    }

    let Some(settings) = paint_settings_path(mode) else { return Vec::new() };

    let mut rows = Vec::new();

    for (identifier, label, is_pressure) in live_identifiers(mode, kinds) {
        let path = live_path_of(engine, settings, identifier);
        let property = live_property_of(engine, &path);
        if property.value == ShownValue::Missing {
            continue;
        }

        let control = if is_pressure { Some(PropertyControl::Toggle) } else { property.control };
        let Some(control) = control else { continue };

        let control = if identifier == DIRECTION_IDENTIFIER { expanded_direction(control) } else { control };

        let row = LiveHeaderRow {
            label: label.to_owned(),
            path,
            control,
            icon: is_pressure.then(|| PRESSURE_ICON.to_owned()),
            enabled: true,
        };

        rows.push((row, property.value));
    }

    rows
}

fn insert_live_rows(panels: &mut ViewportPanelsSnapshot, live_rows: Vec<(LiveHeaderRow, ShownValue)>) {
    for (row, shown) in live_rows {
        panels.values.insert(row.path.clone(), shown);
        panels.tool_header.live_rows.push(row);
    }
}
