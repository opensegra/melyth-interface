use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::panel_row::{PanelLayout, RegionLayout};
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::{SLOT_LISTS_FORM, form_panel, listed_entry, with_flag};
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use crate::viewport_chrome::viewport_popup_kind::{
    COLOR_ATTRIBUTE_SLOTS, TEXTURE_PAINT_MASKING, TEXTURE_PAINT_SLOTS, VERTEX_GROUP_SLOTS,
};

pub const SLOT_POPUPS: [TablePopup; 4] =
    [COLOR_ATTRIBUTE_SLOTS, VERTEX_GROUP_SLOTS, TEXTURE_PAINT_SLOTS, TEXTURE_PAINT_MASKING];
pub const IMAGE_PAINT_PATH: &str = "scene.tool_settings.image_paint";
pub const STENCIL_IMAGE_PATH: &str = "view.engine_text.scene.tool_settings.image_paint.stencil_image";
pub const STENCIL_UV_PATH: &str = "view.engine_text.stencil_uv_layer";
pub const IMAGE_PAINT_MODE_PATH: &str = "scene.tool_settings.image_paint.mode";
const SLOT_LABEL_PREFIX: &str = "header.slot_label.";

pub fn slot_label_path(popup: TablePopup) -> String {
    format!("{SLOT_LABEL_PREFIX}{}", popup.panel_id)
}

#[derive(Clone, Debug, PartialEq)]
pub struct SlotRow {
    pub label: String,
    pub operation: Option<PressedOperation>,
    pub active: bool,
}

pub fn slot_popup_of(mode: ChromeMode) -> Option<(TablePopup, &'static str)> {
    match mode {
        ChromeMode::Sculpt | ChromeMode::VertexPaint => Some((COLOR_ATTRIBUTE_SLOTS, "color_attributes")),
        ChromeMode::WeightPaint | ChromeMode::WeightGreasePencil => Some((VERTEX_GROUP_SLOTS, "vertex_groups")),
        ChromeMode::TexturePaint => Some((TEXTURE_PAINT_SLOTS, "texture_paint_slots")),
        ChromeMode::Object
        | ChromeMode::Edit
        | ChromeMode::Pose
        | ChromeMode::SculptCurves
        | ChromeMode::ParticleEdit
        | ChromeMode::SculptGreasePencil
        | ChromeMode::PaintGreasePencil
        | ChromeMode::VertexGreasePencil => None,
    }
}

const PAINT_SLOT_LAYERS: [(&str, &str); 7] = [
    ("base_color", "Base Color"),
    ("specular", "Specular IOR Level"),
    ("roughness", "Roughness"),
    ("metallic", "Metallic"),
    ("normal", "Normal"),
    ("bump", "Bump"),
    ("displacement", "Displacement"),
];

pub fn add_paint_slot_id(layer: &str) -> String {
    ChromeCommand::AddTexturePaintSlot { layer: layer.to_owned() }.operator_id()
}

fn region_of(panel: Option<PanelLayout>, panel_id: &str, property_split: bool) -> RegionLayout {
    let panels: Vec<PanelLayout> =
        panel.into_iter().map(|shown| PanelLayout { id: panel_id.to_owned(), ..shown }).collect();

    RegionLayout { panels: panels.into(), property_split }
}

pub fn slot_list_layout(popup: TablePopup, rows: &[SlotRow]) -> RegionLayout {
    let mut values = with_flag(AppWindowSnapshot::default(), "slots.adds_paint_slot", popup == TEXTURE_PAINT_SLOTS);
    let mut entries = Vec::new();

    for (index, row) in rows.iter().enumerate() {
        let icon = if row.active { "RADIOBUT_ON" } else { "RADIOBUT_OFF" };

        values = with_flag(values, &format!("slots.pressable:{index}"), row.operation.is_some());
        if let Some(operation) = &row.operation {
            values = values.with_operation(&format!("slot:{index}"), operation.clone());
        }

        entries.push(listed_entry(index.to_string(), row.label.clone(), icon));
    }

    let layers = PAINT_SLOT_LAYERS.iter().map(|(layer, title)| listed_entry(*layer, *title, "")).collect();

    for (layer, _) in PAINT_SLOT_LAYERS {
        let add = ChromeCommand::AddTexturePaintSlot { layer: layer.to_owned() };

        values = values.with_operation(&format!("add:{layer}"), PressedOperation::Chrome(add));
    }

    let values = values.with_list("slots", entries).with_list("paint_slot_layers", layers);

    region_of(form_panel(SLOT_LISTS_FORM, "slots", &values), popup.panel_id, false)
}

pub fn image_paint_path(field: &str) -> String {
    format!("{IMAGE_PAINT_PATH}.{field}")
}

pub fn texture_masking_paths() -> [String; 4] {
    ["use_stencil_layer", "stencil_color", "invert_stencil", "use_cavity"].map(image_paint_path)
}

pub fn texture_masking_layout(panels: &ViewportPanelsSnapshot) -> RegionLayout {
    let choices = |path: &str| PropertyControl::Choice {
        options: panels.choices.get(path).cloned().unwrap_or_default(),
        expanded: false,
    };
    let values = AppWindowSnapshot::default()
        .with_value(
            &image_paint_path("use_stencil_layer"),
            ShownValue::Flag(panels.flag(&image_paint_path("use_stencil_layer"))),
        )
        .with_control("stencil_image", choices(STENCIL_IMAGE_PATH))
        .with_control("stencil_uv", choices(STENCIL_UV_PATH));

    region_of(form_panel(SLOT_LISTS_FORM, "texture_masking", &values), TEXTURE_PAINT_MASKING.panel_id, true)
}
