use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_editor_controls::{
    ImageEditorPress, MASK_ADD_MENU, MASK_BROWSE, MASK_MENU, MASK_MENUS_ARRIVE, MASK_MODE_ICON, MASK_NAME,
    MASK_SELECT_MENU, MaskPress, PROPORTIONAL_OFF_ICON,
};
use crate::image_editor::image_editor_snapshot::MaskShown;
use crate::layout::header_strip::offered_choice;
use crate::operations::row_operation::MENU_PREFIX;
use crate::panels::header_bars::{BarDataBlock, BarField, BarOperation, HeldBlock};
use crate::panels::row_look::RowLook;

const PROPORTIONAL_MASK: &str = "tool_settings.use_proportional_edit_mask";
const MASK_MENUS: [(&str, &str); 3] = [(MASK_SELECT_MENU, "Select"), (MASK_ADD_MENU, "Add"), (MASK_MENU, "Mask")];

fn mask_browse_options(mask: &MaskShown) -> Vec<ChoiceOption> {
    mask.masks.iter().map(|(id, name)| offered_choice(&id.to_string(), name, Some(MASK_MODE_ICON))).collect()
}

fn mask_press(press: MaskPress) -> PressedOperation {
    PressedOperation::ImagePress(ImageEditorPress::Mask(press))
}

pub fn mask_data_block(mask: &MaskShown, name_width_points: f32) -> BarDataBlock {
    let held = mask.active_name().map(|_| HeldBlock {
        name_path: MASK_NAME.to_owned(),
        name_width_points,
        fake_user_path: String::new(),
        fake_user: false,
        copy: mask_press(MaskPress::NewMask),
        unlink: mask_press(MaskPress::Unlink),
    });

    BarDataBlock {
        browse_path: MASK_BROWSE.to_owned(),
        browse_icon: MASK_MODE_ICON.to_owned(),
        candidates: mask_browse_options(mask),
        enabled: true,
        held,
        new: mask_press(MaskPress::NewMask),
        new_tooltip: "New Mask: create a new mask".to_owned(),
        new_enabled: true,
    }
}

pub fn mask_operations() -> Vec<(String, BarOperation)> {
    let look = RowLook { arrow: Some(false), ..RowLook::PLAIN.menu().flat() };

    MASK_MENUS
        .into_iter()
        .map(|(menu, label)| {
            let operation = BarOperation::Pressed {
                operation: PressedOperation::Menu { menu: menu.strip_prefix(MENU_PREFIX).unwrap_or(menu).to_owned() },
                icon: None,
                tooltip: format!("{label} menu arrives with {MASK_MENUS_ARRIVE}"),
                look: Some(look),
                label: None,
                enabled: false,
            };

            (menu.to_owned(), operation)
        })
        .collect()
}

pub fn mask_fields() -> Vec<(String, BarField)> {
    let proportional = BarField {
        label: Some(String::new()),
        icon: Some(PROPORTIONAL_OFF_ICON.to_owned()),
        tooltip: Some(format!("Proportional Editing for masks arrives with {MASK_MENUS_ARRIVE}")),
        enabled: false,
        ..BarField::bound(PROPORTIONAL_MASK)
    };

    vec![("ToolSettings.use_proportional_edit_mask".to_owned(), proportional)]
}

pub fn mask_shown(mask: &MaskShown, shown: &mut HashMap<String, ShownValue>) {
    shown.insert(MASK_BROWSE.to_owned(), ShownValue::Choice(mask.active.map_or_else(String::new, |id| id.to_string())));
    shown.insert(PROPORTIONAL_MASK.to_owned(), ShownValue::Flag(false));

    if let Some(name) = mask.active_name() {
        shown.insert(MASK_NAME.to_owned(), ShownValue::Text(name.to_owned()));
    }
}
