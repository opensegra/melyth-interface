use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::layout_leaves::mapped_region_leaves;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use crate::viewport_chrome::chrome_forms::{SIDEBAR_PANELS_FORM, form_panel};
use crate::viewport_chrome::viewport_chrome_snapshot::{ViewportChromeSnapshot, shading_preview_field};

fn shading_path(field: &str) -> String {
    format!("view.shading.{field}")
}

fn preview_field_of(snapshot: &ViewportChromeSnapshot) -> Option<&'static str> {
    shading_preview_field(
        snapshot.shading,
        snapshot.panels.choice(&shading_path("light")),
        snapshot.panels.flag(&shading_path("use_scene_world")),
    )
}

fn icon_view_panel(snapshot: &ViewportChromeSnapshot) -> Option<PanelLayout> {
    let path = shading_path(preview_field_of(snapshot)?);
    let pictures: Vec<u64> = snapshot.panels.option_pictures.get(&path).cloned().unwrap_or_default();
    let options: Vec<ChoiceOption> = snapshot.panels.choices.get(&path).cloned().unwrap_or_default();

    if options.is_empty() || pictures.len() != options.len() {
        return None;
    }

    let values = AppWindowSnapshot::default()
        .with_text("icon_view.path", &path)
        .with_control("icon_view.control", PropertyControl::IconView { options, pictures });

    form_panel(SIDEBAR_PANELS_FORM, "icon_view", &values)
}

pub fn shading_layout(table_layout: RegionLayout, snapshot: &ViewportChromeSnapshot) -> RegionLayout {
    let icon_view = icon_view_panel(snapshot);

    mapped_region_leaves(table_layout, &|leaf| match &leaf {
        PanelRow::Operator {
            operation: PressedOperation::Template { template: PanelTemplate::IconView, .. }, ..
        } => icon_view.as_ref().and_then(|panel| panel.body.first().cloned()),
        _ => Some(leaf),
    })
}
