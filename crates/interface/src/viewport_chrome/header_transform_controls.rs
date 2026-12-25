use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::enum_choices::{FALLOFF_PROPERTY, ShownEnumChoice, enum_choices_of};
use crate::panels::header_bars::BarOperation;
use crate::panels::row_look::{BarWidth, RowLook};
use crate::viewport_chrome::automasking_settings::automasking_path;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_header_rows::{
    PopoverPress, icon_toggle_pressed, popover_pressed, recorded_popover_key,
};
use crate::viewport_chrome::header_button_widths::icon_menu_width_points;
use crate::viewport_chrome::popover_transform::{
    ORIENTATION_PATH, ORIENTATION_PROPERTY, PIVOT_PATH, PIVOT_PROPERTY, SNAP_INDIVIDUAL_PATH, SNAP_INDIVIDUAL_PROPERTY,
    SNAP_TARGETS_PATH, SNAP_TARGETS_PROPERTY,
};
use crate::viewport_chrome::setting_path::{
    PROPORTIONAL_ELEMENTS_SETTING_PATH, PROPORTIONAL_OBJECTS_SETTING_PATH, SNAP_SETTING_PATH, SettingChange,
    custom_orientation_name, listed_members,
};
use crate::viewport_chrome::slot_lists::{IMAGE_PAINT_MODE_PATH, image_paint_path, slot_label_path};
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;
use crate::viewport_chrome::viewport_popup_kind::{
    COLOR_ATTRIBUTE_SLOTS, TEXTURE_PAINT_MASKING, TEXTURE_PAINT_SLOTS, VERTEX_GROUP_SLOTS,
};

const MIX_LABEL: &str = "Mix";
const FALLOFF_PATH: &str = "tool.proportional_edit_falloff";
const PROPORTIONAL_CONNECTED_PATH: &str = "tool.use_proportional_connected";
const PROPORTIONAL_PROJECTED_PATH: &str = "tool.use_proportional_projected";
const RECORDED_PROPORTIONAL_OBJECTS: &str = "ToolSettings.use_proportional_edit_objects";
const RECORDED_PROPORTIONAL_ELEMENTS: &str = "ToolSettings.use_proportional_edit";
const RECORDED_SNAP: &str = "ToolSettings.use_snap";
const RECORDED_FALLOFF: &str = "ToolSettings.proportional_edit_falloff";
const PROPORTIONAL_TOOLTIP: &str = "Proportional Editing: affect nearby items too";
const FALLOFF_TOOLTIP: &str = "Proportional Editing Falloff: falloff type for proportional editing mode";
const MASK_ENABLED_ICON: &str = "CLIPUV_DEHLT";
const MASK_DISABLED_ICON: &str = "CLIPUV_HLT";
const SCULPT_SNAPPING_ICON: &str = "SNAP_INCREMENT";
const MESH_AUTOMASKING_FLAGS: [&str; 8] = [
    "use_automasking_topology",
    "use_automasking_face_sets",
    "use_automasking_boundary_edges",
    "use_automasking_boundary_face_sets",
    "use_automasking_cavity",
    "use_automasking_cavity_inverted",
    "use_automasking_start_normal",
    "use_automasking_view_normal",
];

pub fn flip_command(snapshot: &ViewportChromeSnapshot, path: &str) -> ChromeCommand {
    let flag = snapshot.panels.flag(path);

    ChromeCommand::ChangeSetting { change: SettingChange::new(path, ShownValue::Flag(!flag)) }
}

fn entry_of(choices: &'static [ShownEnumChoice], chosen: Option<&str>) -> (&'static str, &'static str) {
    choices
        .iter()
        .find(|choice| chosen.is_some_and(|chosen| choice.identifier.eq_ignore_ascii_case(chosen)))
        .or(choices.first())
        .map_or(("", ""), |choice| (choice.label, choice.icon))
}

fn orientation_label_of(snapshot: &ViewportChromeSnapshot) -> String {
    let chosen = snapshot.panels.choice(ORIENTATION_PATH);

    match chosen.and_then(custom_orientation_name) {
        Some(custom) => custom.to_owned(),
        None => entry_of(enum_choices_of(ORIENTATION_PROPERTY), chosen).0.to_owned(),
    }
}

fn snap_icon_of(snapshot: &ViewportChromeSnapshot) -> Option<&'static str> {
    let targets = listed_members(snapshot.panels.value(SNAP_TARGETS_PATH));
    let individual = listed_members(snapshot.panels.value(SNAP_INDIVIDUAL_PATH));
    let icons: Vec<&'static str> = enum_choices_of(SNAP_TARGETS_PROPERTY)
        .iter()
        .filter(|choice| targets.contains(&choice.identifier))
        .chain(
            enum_choices_of(SNAP_INDIVIDUAL_PROPERTY).iter().filter(|choice| individual.contains(&choice.identifier)),
        )
        .map(|choice| choice.icon)
        .collect();

    match icons.as_slice() {
        [icon] => Some(icon),
        _ => None,
    }
}

fn mask_icon_of(enabled: bool) -> &'static str {
    if enabled { MASK_ENABLED_ICON } else { MASK_DISABLED_ICON }
}

fn proportional_icon_of(snapshot: &ViewportChromeSnapshot, path: &str, on: bool) -> &'static str {
    let edit = path == PROPORTIONAL_ELEMENTS_SETTING_PATH;

    match (on, edit) {
        (false, _) => "PROP_OFF",
        (true, true) if snapshot.panels.flag(PROPORTIONAL_CONNECTED_PATH) => "PROP_CON",
        (true, true) if snapshot.panels.flag(PROPORTIONAL_PROJECTED_PATH) => "PROP_PROJECTED",
        (true, _) => "PROP_ON",
    }
}

fn icon_popover(popup: ViewportPopup, icon: &str, look: RowLook) -> BarOperation {
    popover_pressed(
        popup,
        PopoverPress {
            label: Some(""),
            icon: Some(icon),
            tooltip: popup.title(),
            look: look.sized(BarWidth::Points(icon_menu_width_points())).with_arrow(),
        },
    )
}

fn slot_popover(snapshot: &ViewportChromeSnapshot, slots: TablePopup, icon: &str) -> BarOperation {
    let label =
        snapshot.panels.choice(&slot_label_path(slots)).filter(|label| !label.is_empty()).unwrap_or(slots.title);
    let popup = ViewportPopup::Table(slots);

    popover_pressed(
        popup,
        PopoverPress {
            label: Some(label),
            icon: Some(icon),
            tooltip: slots.title,
            look: RowLook::PLAIN.flat().with_arrow(),
        },
    )
}

fn snapping_popover(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let popup = ViewportPopup::Snapping;

    match snap_icon_of(snapshot) {
        Some(icon) => icon_popover(popup, icon, RowLook::PLAIN.embossed()),
        None => popover_pressed(
            popup,
            PopoverPress {
                label: Some(MIX_LABEL),
                icon: None,
                tooltip: popup.title(),
                look: RowLook::PLAIN.embossed().with_arrow(),
            },
        ),
    }
}

fn proportional_toggle(snapshot: &ViewportChromeSnapshot, path: &str) -> BarOperation {
    let on = snapshot.panels.flag(path);

    icon_toggle_pressed(
        flip_command(snapshot, path).into(),
        proportional_icon_of(snapshot, path, on),
        PROPORTIONAL_TOOLTIP,
        on,
    )
}

fn falloff_popover(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let (_, falloff_icon) = entry_of(enum_choices_of(FALLOFF_PROPERTY), snapshot.panels.choice(FALLOFF_PATH));
    let popup = ViewportPopup::Proportional;

    popover_pressed(
        popup,
        PopoverPress {
            label: Some(""),
            icon: Some(falloff_icon),
            tooltip: FALLOFF_TOOLTIP,
            look: RowLook::points(icon_menu_width_points()).embossed().with_arrow(),
        },
    )
}

fn orientation_popover(snapshot: &ViewportChromeSnapshot) -> BarOperation {
    let popup = ViewportPopup::TransformOrientations;
    let label = orientation_label_of(snapshot);

    popover_pressed(
        popup,
        PopoverPress { label: Some(&label), icon: None, tooltip: &label, look: RowLook::PLAIN.flat().with_arrow() },
    )
}

fn texture_paint_popovers(snapshot: &ViewportChromeSnapshot) -> [(String, BarOperation); 2] {
    let material = snapshot.panels.choice(IMAGE_PAINT_MODE_PATH) != Some("IMAGE");
    let masked = snapshot.panels.flag(&image_paint_path("use_stencil_layer"))
        || snapshot.panels.flag(&image_paint_path("use_cavity"));
    let masking = ViewportPopup::Table(TEXTURE_PAINT_MASKING);

    [
        (
            recorded_popover_key(ViewportPopup::Table(TEXTURE_PAINT_SLOTS)),
            slot_popover(snapshot, TEXTURE_PAINT_SLOTS, if material { "MATERIAL" } else { "IMAGE_DATA" }),
        ),
        (recorded_popover_key(masking), icon_popover(masking, mask_icon_of(masked), RowLook::PLAIN.flat())),
    ]
}

pub fn centre_operations(snapshot: &ViewportChromeSnapshot) -> Vec<(String, BarOperation)> {
    let (_, pivot_icon) = entry_of(enum_choices_of(PIVOT_PROPERTY), snapshot.panels.choice(PIVOT_PATH));
    let automasking = MESH_AUTOMASKING_FLAGS.iter().any(|field| snapshot.panels.flag(&automasking_path(field)));
    let snapping = snapshot.panels.flag(SNAP_SETTING_PATH);
    let snap_toggle = icon_toggle_pressed(
        flip_command(snapshot, SNAP_SETTING_PATH).into(),
        if snapping { "SNAP_ON" } else { "SNAP_OFF" },
        "Snap: snap during transform",
        snapping,
    );
    let mut operations = vec![
        (ORIENTATION_PROPERTY.to_owned(), orientation_popover(snapshot)),
        (PIVOT_PROPERTY.to_owned(), icon_popover(ViewportPopup::PivotPoint, pivot_icon, RowLook::PLAIN.flat())),
        (RECORDED_SNAP.to_owned(), snap_toggle),
        (recorded_popover_key(ViewportPopup::Snapping), snapping_popover(snapshot)),
        (RECORDED_PROPORTIONAL_OBJECTS.to_owned(), proportional_toggle(snapshot, PROPORTIONAL_OBJECTS_SETTING_PATH)),
        (RECORDED_PROPORTIONAL_ELEMENTS.to_owned(), proportional_toggle(snapshot, PROPORTIONAL_ELEMENTS_SETTING_PATH)),
        (RECORDED_FALLOFF.to_owned(), falloff_popover(snapshot)),
        (
            recorded_popover_key(ViewportPopup::SculptSnapping),
            icon_popover(ViewportPopup::SculptSnapping, SCULPT_SNAPPING_ICON, RowLook::PLAIN.flat()),
        ),
        (
            recorded_popover_key(ViewportPopup::SculptAutomasking),
            icon_popover(ViewportPopup::SculptAutomasking, mask_icon_of(automasking), RowLook::PLAIN.flat()),
        ),
        (
            recorded_popover_key(ViewportPopup::Table(COLOR_ATTRIBUTE_SLOTS)),
            slot_popover(snapshot, COLOR_ATTRIBUTE_SLOTS, "GROUP_VCOL"),
        ),
        (
            recorded_popover_key(ViewportPopup::Table(VERTEX_GROUP_SLOTS)),
            slot_popover(snapshot, VERTEX_GROUP_SLOTS, "GROUP_VERTEX"),
        ),
    ];

    operations.extend(texture_paint_popovers(snapshot));

    operations
}
