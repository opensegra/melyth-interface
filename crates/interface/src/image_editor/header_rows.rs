use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_area_settings::{ImageAreaSettings, ShownChannels};
use crate::image_editor::image_editor_controls::{
    DISPLAY_CHANNELS, GIZMO_ICON, IMAGE_BROWSE, IMAGE_ICON, IMAGE_NAME, IMAGE_VIEW_MENU, ImageEditorPress,
    MASK_MODE_ICON, MODE_MENU, OPEN_ICON, OVERLAY_ICON, PAINT_MODE_ICON, PIN, PINNED_ICON, RENDER_PASS_MENU,
    RENDER_RESULT_ICON, RENDER_SLOT_MENU, RENDER_VIEW_MENU, SHOW_GIZMO, SHOW_OVERLAYS, UNPINNED_ICON, VIEW_MODE_ICON,
};
use crate::image_editor::image_editor_geometry::ImageEditorGeometry;
use crate::image_editor::image_editor_shown::ImageSourceShown;
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_menu_table::ImageMenuName;
use crate::image_editor::mask_header_values::{mask_data_block, mask_fields, mask_operations, mask_shown};
use crate::image_editor::uv_header_values::{uv_fields, uv_operations, uv_shown};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderShown, HeaderStrip, offered_choice};
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::panels::header_bars::{
    BarDataBlock, BarField, BarOperation, BarValues, HeldBlock, header_bar_rows, icon_keyed,
};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;

const IMAGE_SPACE: &str = "image_editor";
const HEADER_REGION: &str = "header";
const STEREO_ICON: &str = "CAMERA_STEREO";
const SLOT_FILLED_ICON: &str = "DOT";
const SLOT_EMPTY_ICON: &str = "BLANK1";
const NAME_FIELD_UNITS: f32 = 7.0;
const UV_MODE: &str = "UV";
const IMAGE_TEMPLATE: &str = "template.ID.image";
const MASK_TEMPLATE: &str = "template.ID.mask";
const IMAGE_LAYERS_TEMPLATE: &str = "template.image_layers";
const OPEN_PART: &str = "open";
const MENUS: [ImageMenuName; 4] =
    [ImageMenuName::ImageMtView, ImageMenuName::ImageMtSelect, ImageMenuName::ImageMtImage, ImageMenuName::ImageMtUvs];

pub struct HeaderInputs<'inputs> {
    pub snapshot: &'inputs ImageEditorSnapshot,
    pub settings: &'inputs ImageAreaSettings,
}

type ShownValues = HashMap<String, ShownValue>;

fn mode_icon(mode: ImageEditorMode) -> &'static str {
    match mode {
        ImageEditorMode::View => VIEW_MODE_ICON,
        ImageEditorMode::Paint => PAINT_MODE_ICON,
        ImageEditorMode::Mask => MASK_MODE_ICON,
    }
}

fn reference_mode(mode: ImageEditorMode) -> &'static str {
    match mode {
        ImageEditorMode::View => "VIEW",
        ImageEditorMode::Paint => "PAINT",
        ImageEditorMode::Mask => "MASK",
    }
}

fn mode_options() -> Vec<ChoiceOption> {
    ImageEditorMode::ALL_CASES
        .iter()
        .map(|mode| offered_choice(mode.identifier(), mode.title(), Some(mode_icon(*mode))))
        .collect()
}

fn image_browse_options(snapshot: &ImageEditorSnapshot) -> Vec<ChoiceOption> {
    snapshot
        .images
        .iter()
        .map(|image| {
            let icon = if image.is_render_result { RENDER_RESULT_ICON } else { IMAGE_ICON };
            offered_choice(&image.id.to_string(), &image.name, Some(icon))
        })
        .collect()
}

fn names_as_options(names: &[String]) -> Vec<ChoiceOption> {
    names.iter().map(|name| offered_choice(name, name, None)).collect()
}

fn mode_of(inputs: &HeaderInputs<'_>) -> ImageEditorMode {
    inputs.settings.mode(inputs.snapshot.in_texture_paint)
}

fn edits_mask(inputs: &HeaderInputs<'_>) -> bool {
    !inputs.snapshot.is_uv_editor && mode_of(inputs) == ImageEditorMode::Mask
}

fn shown_image(inputs: &HeaderInputs<'_>) -> bool {
    inputs.snapshot.shown_entry().is_some()
}

fn read_values(inputs: &HeaderInputs<'_>) -> ShownValues {
    let snapshot = inputs.snapshot;
    let mode = if snapshot.is_uv_editor { UV_MODE } else { reference_mode(mode_of(inputs)) };
    let dirty = snapshot.shown_entry().is_some_and(|entry| entry.is_dirty);
    let stereo =
        if snapshot.shows_render_result() { snapshot.render_slots.is_stereo } else { snapshot.views.is_stereo };
    let flags = [
        ("SpaceImageEditor.show_uvedit", snapshot.shows_uv_editing()),
        ("Space.show_uvedit", snapshot.shows_uv_editing()),
        ("SpaceImageEditor.show_maskedit", edits_mask(inputs)),
        ("Space.show_maskedit", edits_mask(inputs)),
        ("SpaceImageEditor.show_render", snapshot.shows_render()),
        ("SpaceImageEditor.image", shown_image(inputs)),
        ("Space.image", shown_image(inputs)),
        ("image.is_dirty", dirty),
        ("Image.is_stereo_3d", stereo),
        ("Area.show_menus", inputs.settings.shows_menus),
        ("ToolSettings.use_uv_select_sync", snapshot.uv_tools.sync_select),
        ("ToolSettings.use_proportional_edit", snapshot.uv_tools.proportional),
        ("ToolSettings.use_proportional_edit_mask", false),
        ("SpaceImageEditor.show_gizmo", inputs.settings.shows_gizmo),
        ("SpaceImageOverlay.show_overlays", inputs.settings.shows_overlays),
        ("context.sequencer_scene", false),
    ];
    let mut read: ShownValues = flags.into_iter().map(|(path, on)| (path.to_owned(), ShownValue::Flag(on))).collect();

    read.insert("SpaceImageEditor.mode".to_owned(), ShownValue::Choice(mode.to_owned()));

    read
}

fn described(path: &str, icon: &str, tooltip: &str) -> BarField {
    BarField {
        label: Some(String::new()),
        icon: Some(icon.to_owned()),
        tooltip: Some(tooltip.to_owned()),
        ..BarField::bound(path)
    }
}

fn bar_fields(inputs: &HeaderInputs<'_>) -> HashMap<String, BarField> {
    let snapshot = inputs.snapshot;
    let settings = inputs.settings;
    let mode = mode_of(inputs);
    let pinned = settings.is_pinned;
    let channel_options: Vec<ChoiceOption> = ShownChannels::ALL
        .iter()
        .map(|channels| offered_choice(channels.identifier(), channels.title(), Some(channels.icon())))
        .collect();
    let pivot_tooltip = if edits_mask(inputs) {
        "Pivot: the centre Rotate and Scale turn and scale around"
    } else {
        "Pivot: the centre G, R and S turn and scale around"
    };
    let mut fields: HashMap<String, BarField> = uv_fields(&snapshot.uv_tools, pivot_tooltip).into_iter().collect();

    fields.extend(mask_fields());
    fields.extend([
        (
            "SpaceImageEditor.ui_mode".to_owned(),
            BarField {
                label: Some(mode.title().to_owned()),
                icon: Some(mode_icon(mode).to_owned()),
                options: Some(mode_options()),
                tooltip: Some(
                    "Mode: View shows the image, Paint paints on it with the active brush, Mask views and edits masks"
                        .to_owned(),
                ),
                ..BarField::bound(MODE_MENU)
            },
        ),
        (
            "SpaceImageEditor.use_image_pin".to_owned(),
            BarField {
                look: Some(RowLook::PLAIN.flat()),
                ..described(
                    PIN,
                    if pinned { PINNED_ICON } else { UNPINNED_ICON },
                    "Pin: keep showing this image when another one becomes active",
                )
            },
        ),
        (
            "SpaceImageEditor.show_gizmo".to_owned(),
            described(SHOW_GIZMO, GIZMO_ICON, "Show Gizmo: show gizmos of all types"),
        ),
        (
            "SpaceImageOverlay.show_overlays".to_owned(),
            described(SHOW_OVERLAYS, OVERLAY_ICON, "Show Overlays: display overlays like the grid"),
        ),
        (
            "SpaceImageEditor.display_channels".to_owned(),
            BarField {
                options: Some(channel_options),
                enabled: snapshot.picture.is_some(),
                ..described(
                    DISPLAY_CHANNELS,
                    settings.channels.icon(),
                    "Display Channels: the channels of the image to show",
                )
            },
        ),
    ]);

    fields
}

fn image_press(press: ImageEditorPress, icon: Option<&str>, tooltip: &str, look: RowLook) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::ImagePress(press),
        icon: icon.map(str::to_owned),
        tooltip: tooltip.to_owned(),
        look: Some(look),
        label: None,
        enabled: true,
    }
}

fn choice_part(path: &str, label: &str, options: Vec<ChoiceOption>, tooltip: &str, enabled: bool) -> BarOperation {
    let field = BarField {
        label: Some(label.to_owned()),
        options: Some(options),
        tooltip: Some(tooltip.to_owned()),
        enabled,
        ..BarField::bound(path)
    };

    BarOperation::Choice { field }
}

fn slot_part(snapshot: &ImageEditorSnapshot) -> BarOperation {
    let slots = &snapshot.render_slots;
    let slot_name = slots.slots.get(slots.active).map_or("Slot", |slot| slot.name.as_str());
    let options: Vec<ChoiceOption> = slots
        .slots
        .iter()
        .enumerate()
        .map(|(index, slot)| {
            let icon = match (slots.last_rendered == Some(index), slot.is_rendered) {
                (true, _) => RENDER_RESULT_ICON,
                (false, true) => SLOT_FILLED_ICON,
                (false, false) => SLOT_EMPTY_ICON,
            };

            offered_choice(&index.to_string(), &slot.name, Some(icon))
        })
        .collect();

    choice_part(
        RENDER_SLOT_MENU,
        slot_name,
        options,
        "Render Slot: the slot whose render is shown and that the next render goes into",
        true,
    )
}

fn layer_parts(snapshot: &ImageEditorSnapshot) -> Vec<(&'static str, BarOperation)> {
    if snapshot.shows_render_result() {
        let slots = &snapshot.render_slots;
        let is_rendered = slots.slots.get(slots.active).is_some_and(|slot| slot.is_rendered);
        let mut parts = vec![("slot", slot_part(snapshot))];

        if !is_rendered {
            return parts;
        }

        parts.push((
            "pass",
            choice_part(
                RENDER_PASS_MENU,
                &slots.shown_pass,
                names_as_options(&slots.passes),
                "Pass: the render pass shown, from the passes the view layer renders",
                slots.passes.len() >= 2,
            ),
        ));

        if !slots.views.is_empty() && !slots.shows_stereo {
            parts.push((
                "view",
                choice_part(
                    RENDER_VIEW_MENU,
                    &slots.shown_view,
                    names_as_options(&slots.views),
                    "View: the render view shown, one per view the render made",
                    true,
                ),
            ));
        }

        return parts;
    }

    let views = &snapshot.views;
    let from_file = snapshot.details.as_ref().is_some_and(|details| details.source == ImageSourceShown::File);

    if !from_file || views.views.len() <= 1 || views.shows_stereo {
        return Vec::new();
    }

    vec![(
        "view",
        choice_part(
            IMAGE_VIEW_MENU,
            &views.view,
            names_as_options(&views.views),
            "View: the image's view shown, one per view it holds",
            true,
        ),
    )]
}

fn stereo_press(snapshot: &ImageEditorSnapshot) -> BarOperation {
    let (press, shows) = match snapshot.shows_render_result() {
        true => (ImageEditorPress::RenderStereo, snapshot.render_slots.shows_stereo),
        false => (ImageEditorPress::ImageStereo, snapshot.views.shows_stereo),
    };

    image_press(press, Some(STEREO_ICON), "Show Stereo: both views together", RowLook::PLAIN.pressed(shows))
}

fn menu_presses() -> Vec<(String, BarOperation)> {
    let look = RowLook { arrow: Some(false), ..RowLook::PLAIN.menu().flat() };

    MENUS
        .into_iter()
        .map(|menu| {
            let pressed = BarOperation::Pressed {
                operation: PressedOperation::ImagePress(ImageEditorPress::OpenMenu(menu)),
                icon: None,
                tooltip: String::new(),
                look: Some(look),
                label: None,
                enabled: true,
            };

            (format!("menu.{}", menu.id()), pressed)
        })
        .collect()
}

fn bar_operations(inputs: &HeaderInputs<'_>) -> HashMap<String, BarOperation> {
    let snapshot = inputs.snapshot;
    let mut operations: HashMap<String, BarOperation> = uv_operations(&snapshot.uv_tools).into_iter().collect();
    let open = BarOperation::Pressed {
        operation: PressedOperation::of_operator(OperatorId::IMAGE_OPEN),
        icon: Some(OPEN_ICON.to_owned()),
        tooltip: "Open Image: open an image file".to_owned(),
        look: None,
        label: None,
        enabled: true,
    };

    operations.extend(mask_operations());
    operations.extend(menu_presses());
    operations.extend(
        layer_parts(snapshot).into_iter().map(|(part, operation)| (icon_keyed(IMAGE_LAYERS_TEMPLATE, part), operation)),
    );
    operations.extend([
        (icon_keyed(IMAGE_TEMPLATE, OPEN_PART), open),
        (
            "popover.IMAGE_PT_gizmo_display".to_owned(),
            image_press(ImageEditorPress::GizmoMenu, None, "Gizmos", RowLook::PLAIN.menu()),
        ),
        (
            "popover.IMAGE_PT_overlay".to_owned(),
            image_press(ImageEditorPress::OverlayMenu, None, "Overlays", RowLook::PLAIN.menu()),
        ),
        ("SpaceImageEditor.show_stereo_3d".to_owned(), stereo_press(snapshot)),
    ]);

    operations
}

fn image_data_block(inputs: &HeaderInputs<'_>, name_width_points: f32) -> BarDataBlock {
    let snapshot = inputs.snapshot;
    let entry = inputs.settings.image.and_then(|image| snapshot.image_named(image));
    let held = entry.map(|_| HeldBlock {
        name_path: IMAGE_NAME.to_owned(),
        name_width_points,
        fake_user_path: String::new(),
        fake_user: false,
        copy: PressedOperation::of_operator(OperatorId::IMAGE_NEW),
        unlink: PressedOperation::ImagePress(ImageEditorPress::ImageUnlink),
    });

    BarDataBlock {
        browse_path: IMAGE_BROWSE.to_owned(),
        browse_icon: IMAGE_ICON.to_owned(),
        candidates: image_browse_options(snapshot),
        enabled: true,
        held,
        new: PressedOperation::of_operator(OperatorId::IMAGE_NEW),
        new_tooltip: "New Image: create a new image".to_owned(),
        new_enabled: true,
    }
}

fn shown_values(inputs: &HeaderInputs<'_>) -> ShownValues {
    let snapshot = inputs.snapshot;
    let settings = inputs.settings;
    let entry = settings.image.and_then(|image| snapshot.image_named(image));
    let slots = &snapshot.render_slots;
    let mut shown = HashMap::new();

    uv_shown(&snapshot.uv_tools, &mut shown);
    mask_shown(&snapshot.mask, &mut shown);

    let choices = [
        (MODE_MENU, mode_of(inputs).identifier().to_owned()),
        (IMAGE_BROWSE, entry.map_or_else(String::new, |entry| entry.id.to_string())),
        (RENDER_SLOT_MENU, slots.active.to_string()),
        (RENDER_PASS_MENU, slots.shown_pass.clone()),
        (RENDER_VIEW_MENU, slots.shown_view.clone()),
        (IMAGE_VIEW_MENU, snapshot.views.view.clone()),
        (DISPLAY_CHANNELS, settings.channels.identifier().to_owned()),
    ];

    shown.extend(choices.into_iter().map(|(path, chosen)| (path.to_owned(), ShownValue::Choice(chosen))));
    shown.insert(PIN.to_owned(), ShownValue::Flag(settings.is_pinned));
    shown.insert(SHOW_GIZMO.to_owned(), ShownValue::Flag(settings.shows_gizmo));
    shown.insert(SHOW_OVERLAYS.to_owned(), ShownValue::Flag(settings.shows_overlays));

    if let Some(entry) = entry {
        shown.insert(IMAGE_NAME.to_owned(), ShownValue::Text(entry.name.clone()));
    }

    shown
}

pub fn header_rows(inputs: &HeaderInputs<'_>, unit_points: f32) -> (Vec<PanelRow>, ShownValues) {
    let name_width_points = NAME_FIELD_UNITS * unit_points;
    let read = read_values(inputs);
    let fields = bar_fields(inputs);
    let operations = bar_operations(inputs);
    let states = PanelStateContext::default();
    let data_blocks = HashMap::from([
        (IMAGE_TEMPLATE.to_owned(), image_data_block(inputs, name_width_points)),
        (MASK_TEMPLATE.to_owned(), mask_data_block(&inputs.snapshot.mask, name_width_points)),
    ]);
    let values = BarValues {
        editor_icon: if inputs.snapshot.is_uv_editor { "UV" } else { "IMAGE" },
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    (header_bar_rows(IMAGE_SPACE, HEADER_REGION, &values), shown_values(inputs))
}

pub fn lay_out_header(
    painter: &mut ImageEditorPainter<'_>,
    geometry: &ImageEditorGeometry,
    inputs: &HeaderInputs<'_>,
    strip: &mut HeaderStrip,
    kept: &mut KeptHeader,
) {
    let header = geometry.header;
    if header.height <= 0.0 || header.width <= 0.0 {
        return;
    }

    let (rows, shown_values) = header_rows(inputs, painter.theme.widget_unit_points);

    kept.hold_rows(rows, shown_values, painter.theme, painter.atlas);

    let hovered = kept.show_states(painter.states);
    let shown =
        HeaderShown { scrolled_points: strip.offset_points(), hovered: hovered.as_deref(), space: SpaceKind::Image };
    let laid = lay_out_kept_header(header, kept, shown, painter.theme, painter.atlas);

    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, header.width);
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

#[cfg(test)]
#[path = "header_rows_tests.rs"]
mod header_rows_tests;
