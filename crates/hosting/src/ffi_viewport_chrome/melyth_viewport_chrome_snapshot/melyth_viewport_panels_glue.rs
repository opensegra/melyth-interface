use std::collections::HashSet;
use std::iter::once;

use crate::ffi_host::melyth_engine::MelythEngine;
use crate::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_interface::region::stroke_layer_reading::stroke_layer_reads;
use melyth_interface::viewport_chrome::viewport_setting_press::{median_setting_plan, weight_setting_plan};

use melyth_action_values::rigging::object::kind::ObjectType;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::panels::panel_definition::PanelDefinition;
use melyth_interface::panels::panel_tables::tab_of_panel;
use melyth_interface::panels::properties_content::{ListRowOperator, PropertiesContent};
use melyth_interface::panels::template_widgets::with_active_tool_texts;
use melyth_interface::region::annotation_rows::{AnnotationSubject, add_annotation_content};
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::melyth_region_list_rows::ListRowRequest;
use melyth_interface::region::melyth_region_lists::list_row_request;
use melyth_interface::region::tab_layout::{panels_of_tab, panels_of_tabs};
use melyth_interface::viewport_chrome::brush_capability_reads::brush_capability_reads;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::curves_tool_header::{CURVES_BRUSH_POPUPS, CURVES_BRUSH_TAB};
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::slot_rows_of;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::{insert_texture_masking, table_layout_of};
use melyth_interface::viewport_chrome::melyth_viewport_tool_header_glue::brush_paint_mode;
use melyth_interface::viewport_chrome::paint_context_panels::paint_context_panel_of;
use melyth_interface::viewport_chrome::sidebar_panels::SIDEBAR_TOOL_TABLE;
use melyth_interface::viewport_chrome::slot_lists::{
    IMAGE_PAINT_MODE_PATH, SLOT_POPUPS, slot_label_path, slot_list_layout, slot_popup_of,
};
use melyth_interface::viewport_chrome::stroke_header_controls::{
    insert_stroke_header_values, stroke_header_popups_of, with_popover_owners,
};
use melyth_interface::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_interface::viewport_chrome::viewport_popup::table_popups_of;
use melyth_interface::viewport_chrome::viewport_popup_kind::{IMAGE_PAINT_PANELS_TAB, IMAGE_PAINT_TILING};

const TOOL_TAB: &str = "tool";

pub fn apply_median_setting(
    melyth: &mut MelythEngine,
    field: &str,
    shown: &ShownValue,
    gesture: Option<u64>,
    global: bool,
) -> bool {
    let plan = median_setting_plan(field, shown, gesture, global);

    melyth.engine.perform_press_plan(plan)
}

pub fn apply_weight_setting(melyth: &mut MelythEngine, group: &str, shown: &ShownValue, gesture: Option<u64>) -> bool {
    let plan = weight_setting_plan(group, shown, gesture);

    melyth.engine.perform_press_plan(plan)
}

pub fn apply_chrome_action(melyth: &mut MelythEngine, action: Action) -> bool {
    melyth.engine.start_or_apply_action(action).is_ok()
}

pub fn applied_list_row(melyth: &mut MelythEngine, row: &ListRowOperator) -> bool {
    let snapshot = melyth.engine.published_snapshot();
    let mut content = properties_content_of(&*snapshot, snapshot.active_part(), None);

    add_annotation_content(&*snapshot, AnnotationSubject::Scene, &mut content);

    let Some(ListRowRequest::Action(action)) = list_row_request(&content, &*snapshot, row) else {
        return false;
    };

    apply_chrome_action(melyth, *action)
}

fn panels_once_each(panels: Vec<PanelDefinition>) -> Vec<PanelDefinition> {
    let mut seen_ids = HashSet::new();

    panels.into_iter().filter(|panel| seen_ids.insert(panel.id.clone())).collect()
}

fn insert_paint_context_panel(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    mode: PaintMode,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let Some(shown) = paint_context_panel_of(mode) else { return };
    let Some(brush) = engine.active_brush(mode) else { return };

    let mut reads = poll_reads.to_vec();

    reads.extend(brush_capability_reads(&brush.common));

    let layout = table_layout_of(
        &panels_of_tab(shown.tab, content),
        Some(&[shown.popup.panel_id]),
        engine,
        &mut panels.values,
        &content.states,
        &reads,
    );

    panels.table_layouts.insert(shown.popup.panel_id.to_owned(), layout);
}

fn insert_curves_brush_popovers(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    content: &PropertiesContent,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let brush_panels = panels_of_tab(CURVES_BRUSH_TAB, content);

    for popup in CURVES_BRUSH_POPUPS {
        let layout = table_layout_of(
            &brush_panels,
            Some(&[popup.panel_id]),
            engine,
            &mut panels.values,
            &content.states,
            poll_reads,
        );

        panels.table_layouts.insert(popup.panel_id.to_owned(), layout);
    }
}

fn insert_stroke_header(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    content: PropertiesContent,
    mode: ChromeMode,
    poll_reads: &[(&'static str, ShownValue)],
) {
    insert_stroke_header_values(panels, engine);

    let content = with_popover_owners(content);
    let layer_reads = content.stroke_layers.iter().flat_map(stroke_layer_reads);
    let reads: Vec<_> = poll_reads.iter().cloned().chain(layer_reads).collect();

    for popup in stroke_header_popups_of(mode) {
        let Some(tab) = tab_of_panel(popup.panel_id) else { continue };

        let layout = table_layout_of(
            &panels_of_tab(tab, &content),
            Some(&[popup.panel_id]),
            engine,
            &mut panels.values,
            &content.states,
            &reads,
        );

        panels.table_layouts.insert(popup.panel_id.to_owned(), layout);
    }
}

pub fn insert_table_layouts(
    panels: &mut ViewportPanelsSnapshot,
    engine: &dyn SnapshotReads,
    mode: ChromeMode,
    active_tool: Option<(String, String)>,
    poll_reads: &[(&'static str, ShownValue)],
) {
    let part = engine.active_part();
    let mut content = properties_content_of(engine, part, None);

    if let Some((name, icon)) = active_tool {
        with_active_tool_texts(&mut content, &name, &icon);
    }

    let mode_tab = match mode {
        ChromeMode::Edit => Some(content.table_of(TOOL_TAB)),
        _ => mode.tool_panels_tab(),
    };
    let tool_tabs: Vec<&str> = once(SIDEBAR_TOOL_TABLE).chain(mode_tab).collect();
    let tool_panels = panels_once_each(panels_of_tabs(&tool_tabs, &content));
    let sidebar = table_layout_of(&tool_panels, None, engine, &mut panels.values, &content.states, poll_reads);

    panels.table_layouts.insert(SIDEBAR_TOOL_TABLE.to_owned(), sidebar);

    for popup in table_popups_of(mode).into_iter().filter(|popup| !SLOT_POPUPS.contains(popup)) {
        let layout = table_layout_of(
            &tool_panels,
            Some(&[popup.panel_id]),
            engine,
            &mut panels.values,
            &content.states,
            poll_reads,
        );

        panels.table_layouts.insert(popup.panel_id.to_owned(), layout);
    }

    if let Some((popup, list)) = slot_popup_of(mode) {
        let rows = slot_rows_of(&content, engine, list);
        let active_label = rows.iter().find(|row| row.active).map(|row| row.label.clone()).unwrap_or_default();

        panels.table_layouts.insert(popup.panel_id.to_owned(), slot_list_layout(popup, &rows));
        panels.values.insert(slot_label_path(popup), ShownValue::Text(active_label));
    }
    if let Some(paint_mode) = brush_paint_mode(mode) {
        insert_paint_context_panel(panels, engine, &content, paint_mode, poll_reads);
    }
    if mode == ChromeMode::SculptCurves {
        insert_curves_brush_popovers(panels, engine, &content, poll_reads);
    }
    if mode == ChromeMode::TexturePaint {
        let paint_mode = live_property_of(engine, IMAGE_PAINT_MODE_PATH).value;

        panels.values.insert(IMAGE_PAINT_MODE_PATH.to_owned(), paint_mode);
        insert_texture_masking(panels, engine, &content);

        let tiling = panels_of_tab(IMAGE_PAINT_PANELS_TAB, &content);
        let layout = table_layout_of(
            &tiling,
            Some(&[IMAGE_PAINT_TILING.panel_id]),
            engine,
            &mut panels.values,
            &content.states,
            poll_reads,
        );

        panels.table_layouts.insert(IMAGE_PAINT_TILING.panel_id.to_owned(), layout);
    }
    if engine.active_object_type() == Some(ObjectType::GreasePencil) {
        insert_stroke_header(panels, engine, content, mode, poll_reads);
    }
}
