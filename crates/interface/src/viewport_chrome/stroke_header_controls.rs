use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::enum_choices::enum_choices_of;
use crate::panels::header_bars::BarOperation;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::row_look::RowLook;
use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::chrome_header_rows::{
    PopoverPress, icon_toggle_pressed, popover_pressed, recorded_popover_key,
};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::header_transform_controls::flip_command;
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_popup_kind::{
    STROKE_AUTOMASKING, STROKE_COLOR, STROKE_LAYERS, STROKE_LOCK, STROKE_MATERIALS, STROKE_MULTI_FRAME,
    STROKE_PLACEMENT, STROKE_THICKNESS, ViewportPopup,
};

pub const STROKE_PLACEMENT_PATH: &str = "scene.tool_settings.gpencil_stroke_placement_view3d";
pub const STROKE_GUIDE_PATH: &str = "scene.tool_settings.gpencil_sculpt.guide.use_guide";
pub const STROKE_MULTI_FRAME_PATH: &str = "scene.tool_settings.use_grease_pencil_multi_frame_editing";

const PLACEMENT_PROPERTY: &str = "ToolSettings.gpencil_stroke_placement_view3d";
const LOCK_PROPERTY: &str = "GPencilSculptSettings.lock_axis";
const LOCK_PATH: &str = "scene.tool_settings.gpencil_sculpt.lock_axis";
const TOOL_SETTINGS_OWNER: &str = "ToolSettings";
const TOOL_SETTINGS_ROOT: &str = "scene.tool_settings";
const MULTI_FRAME_FIELD: &str = "use_grease_pencil_multi_frame_editing";
const AUTOMERGE_FIELD: &str = "use_gpencil_automerge_strokes";
const AUTOMERGE_OFF_ICON: &str = "AUTOMERGE_OFF";
const MASKED_ICON: &str = "CLIPUV_DEHLT";
const UNMASKED_ICON: &str = "CLIPUV_HLT";
const HEADER_FAMILY: &str = "header";
const POPOVER_OWNERS: [&str; 2] = ["material:MaterialGPencilStyle", "data:GreasePencilLayer"];

const STROKE_TOGGLES: [(&str, &str, &str); 11] = [
    (MULTI_FRAME_FIELD, "GP_MULTIFRAME_EDITING", "Multi-frame Editing"),
    ("use_gpencil_draw_additive", "FREEZE", "Use Additive Drawing"),
    (AUTOMERGE_FIELD, "AUTOMERGE_ON", "Automerge"),
    ("use_gpencil_weight_data_add", "WPAINT_HLT", "Add weight data for new strokes"),
    ("use_gpencil_draw_onback", "MOD_OPACITY", "Draw Strokes on Back"),
    ("use_gpencil_select_mask_point", "GP_SELECT_POINTS", "Selection Mask: points"),
    ("use_gpencil_select_mask_stroke", "GP_SELECT_STROKES", "Selection Mask: strokes"),
    ("use_gpencil_select_mask_segment", "GP_SELECT_BETWEEN_STROKES", "Selection Mask: segments"),
    ("use_gpencil_vertex_select_mask_point", "GP_SELECT_POINTS", "Selection Mask: points"),
    ("use_gpencil_vertex_select_mask_stroke", "GP_SELECT_STROKES", "Selection Mask: strokes"),
    ("use_gpencil_vertex_select_mask_segment", "GP_SELECT_BETWEEN_STROKES", "Selection Mask: segments"),
];
const AUTOMASKING_PATHS: [&str; 5] = [
    "scene.tool_settings.gpencil_sculpt.use_automasking_stroke",
    "scene.tool_settings.gpencil_sculpt.use_automasking_layer_stroke",
    "scene.tool_settings.gpencil_sculpt.use_automasking_material_stroke",
    "scene.tool_settings.gpencil_sculpt.use_automasking_layer_active",
    "scene.tool_settings.gpencil_sculpt.use_automasking_material_active",
];

pub fn stroke_setting_path(field: &str) -> String {
    format!("{TOOL_SETTINGS_ROOT}.{field}")
}

pub fn stroke_header_popups_of(mode: ChromeMode) -> Vec<TablePopup> {
    match mode {
        ChromeMode::PaintGreasePencil => {
            vec![STROKE_PLACEMENT, STROKE_LOCK, STROKE_LAYERS, STROKE_MATERIALS, STROKE_THICKNESS, STROKE_COLOR]
        }
        ChromeMode::SculptGreasePencil => {
            vec![STROKE_LOCK, STROKE_LAYERS, STROKE_AUTOMASKING, STROKE_MULTI_FRAME]
        }
        ChromeMode::WeightGreasePencil => vec![STROKE_LAYERS, STROKE_MULTI_FRAME],
        ChromeMode::VertexGreasePencil => vec![STROKE_LAYERS, STROKE_MULTI_FRAME, STROKE_COLOR],
        ChromeMode::Edit => vec![STROKE_MULTI_FRAME],
        ChromeMode::Object
        | ChromeMode::Sculpt
        | ChromeMode::VertexPaint
        | ChromeMode::WeightPaint
        | ChromeMode::TexturePaint
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit => Vec::new(),
    }
}

pub fn with_popover_owners(mut content: PropertiesContent) -> PropertiesContent {
    let shared: Vec<(String, String)> = content
        .owner_roots
        .iter()
        .filter(|(owner, _)| POPOVER_OWNERS.contains(&owner.as_str()))
        .filter_map(|(owner, root)| {
            let (_, struct_name) = owner.split_once(':')?;

            Some((format!("{HEADER_FAMILY}:{struct_name}"), root.clone()))
        })
        .collect();

    content.owner_roots.extend(shared);

    content
}

pub fn insert_stroke_header_values(panels: &mut ViewportPanelsSnapshot, engine: &dyn SnapshotReads) {
    let toggles = STROKE_TOGGLES.iter().map(|(field, _, _)| stroke_setting_path(field));
    let fixed = [STROKE_PLACEMENT_PATH, STROKE_GUIDE_PATH, LOCK_PATH].into_iter().chain(AUTOMASKING_PATHS);

    for path in toggles.chain(fixed.map(str::to_owned)) {
        let shown = live_property_of(engine, &path).value;

        if shown != ShownValue::Missing {
            panels.values.insert(path, shown);
        }
    }
}

fn toggle_icon(field: &str, icon: &'static str, on: bool) -> &'static str {
    if field == AUTOMERGE_FIELD && !on { AUTOMERGE_OFF_ICON } else { icon }
}

fn toggles(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    STROKE_TOGGLES
        .iter()
        .map(|(field, icon, tooltip)| {
            let path = stroke_setting_path(field);
            let on = snapshot.panels.flag(&path);
            let pressed =
                icon_toggle_pressed(flip_command(snapshot, &path).into(), toggle_icon(field, icon, on), tooltip, on);

            (format!("{TOOL_SETTINGS_OWNER}.{field}"), pressed)
        })
        .collect()
}

fn choice_popover(snapshot: &ViewportChromeSnapshot, property: &str, path: &str, popup: TablePopup) -> BarOperation {
    let chosen = snapshot.panels.choice(path);
    let choices = enum_choices_of(property);
    let (label, icon) = choices
        .iter()
        .find(|choice| Some(choice.identifier) == chosen)
        .or(choices.first())
        .map_or((popup.title, ""), |choice| (choice.label, choice.icon));

    popover_pressed(
        ViewportPopup::Table(popup),
        PopoverPress {
            label: Some(label),
            icon: (!icon.is_empty()).then_some(icon),
            tooltip: popup.title,
            look: RowLook::PLAIN.flat().with_arrow(),
        },
    )
}

fn named_popover(popup: TablePopup, icon: Option<&str>) -> (String, BarOperation) {
    let shown = ViewportPopup::Table(popup);
    let press =
        PopoverPress { label: Some(popup.title), icon, tooltip: popup.title, look: RowLook::PLAIN.flat().with_arrow() };

    (recorded_popover_key(shown), popover_pressed(shown, press))
}

pub fn stroke_header_operations(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    if stroke_header_popups_of(snapshot.mode).is_empty() {
        return Vec::new();
    }

    let masked = AUTOMASKING_PATHS.iter().any(|path| snapshot.panels.flag(path));
    let mut operations = toggles(snapshot);

    operations.extend([
        (
            PLACEMENT_PROPERTY.to_owned(),
            choice_popover(snapshot, PLACEMENT_PROPERTY, STROKE_PLACEMENT_PATH, STROKE_PLACEMENT),
        ),
        (LOCK_PROPERTY.to_owned(), choice_popover(snapshot, LOCK_PROPERTY, LOCK_PATH, STROKE_LOCK)),
        named_popover(STROKE_LAYERS, None),
        named_popover(STROKE_MULTI_FRAME, None),
        named_popover(STROKE_AUTOMASKING, Some(if masked { MASKED_ICON } else { UNMASKED_ICON })),
    ]);

    operations
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_tables::tab_of_panel;

    #[test]
    fn every_stroke_popover_has_its_recorded_panel() {
        for popup in ChromeMode::GREASE_PENCIL_MODES.into_iter().flat_map(stroke_header_popups_of) {
            assert!(tab_of_panel(popup.panel_id).is_some(), "{popup:?}");
        }
    }

    #[test]
    fn the_header_shows_the_chosen_placement() {
        let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::PaintGreasePencil, None);

        snapshot.panels.values.insert(STROKE_PLACEMENT_PATH.to_owned(), ShownValue::Choice("SURFACE".to_owned()));

        let operations = stroke_header_operations(&snapshot);
        let placement = operations.iter().find(|(key, _)| key == PLACEMENT_PROPERTY).map(|(_, operation)| operation);

        assert!(matches!(placement, Some(BarOperation::Pressed { label: Some(label), .. }) if label == "Surface"));
    }

    #[test]
    fn popover_rows_reach_the_active_layer() {
        let content = PropertiesContent {
            owner_roots: vec![("data:GreasePencilLayer".to_owned(), "layer".to_owned())],
            ..PropertiesContent::default()
        };
        let shared = with_popover_owners(content);

        assert!(shared.owner_roots.contains(&("header:GreasePencilLayer".to_owned(), "layer".to_owned())));
    }
}
