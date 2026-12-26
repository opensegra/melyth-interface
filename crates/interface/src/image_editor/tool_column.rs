use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor_drawing::canvas_controls::{PRESENTED_ACTION, SHOWN_TEXT};
use crate::image_editor_drawing::image_editor_colours::{TOOL_BACKDROP, TOOL_SEPARATOR, TRANSPARENT, faded};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::image_editor_drawing::image_editor_widgets::{DISABLED_OPACITY, choice_option};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::row_look::RowLook;
use melyth_interface_draw::draw_list::{DrawItem, IconMark, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::widget_shape_presets::hold_action_polygon;

use crate::image_editor::image_area_settings::ImageAreaSettings;
use crate::image_editor::image_editor_controls::{ImageEditorPress, TOOL_GROUP_PREFIX};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::mask_editor_tools::MaskEditorTool;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

pub const TOOL_BUTTON_POINTS: f32 = 32.0;
pub const TOOL_ICON_POINTS: f32 = 26.0;
const COLUMN_MARGIN_POINTS: f32 = 4.0;
pub const TOOL_COLUMN_WIDTH_POINTS: f32 = TOOL_BUTTON_POINTS + 2.0 * COLUMN_MARGIN_POINTS;
const BACKDROP_PADDING_POINTS: f32 = 2.0;
const TOOL_GAP_POINTS: f32 = 2.0;
const GROUP_SEPARATOR_POINTS: f32 = 8.0;
const FLYOUT_CORNER_POINTS: f32 = 10.0;
const BACKDROP_RADIUS_POINTS: f32 = 6.0;
pub const SAMPLE_TOOL: &str = "Sample";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToolEntry {
    pub title: &'static str,
    pub icon: &'static str,
    pub arrives: Option<&'static str>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolSlot {
    pub members: Vec<ToolEntry>,
    pub head: usize,
}

const fn wired(title: &'static str, icon: &'static str) -> ToolEntry {
    ToolEntry { title, icon, arrives: None }
}

fn single(entry: ToolEntry) -> ToolSlot {
    ToolSlot { members: vec![entry], head: 0 }
}

fn annotate_slot() -> ToolSlot {
    ToolSlot {
        members: vec![
            wired("Annotate", "ops.gpencil.draw"),
            wired("Annotate Line", "ops.gpencil.draw.line"),
            wired("Annotate Polygon", "ops.gpencil.draw.poly"),
            wired("Annotate Eraser", "ops.gpencil.draw.eraser"),
        ],
        head: 0,
    }
}

fn uv_tool_groups() -> Vec<Vec<ToolSlot>> {
    vec![
        vec![
            ToolSlot {
                members: vec![
                    wired("Tweak", "ops.generic.select"),
                    wired("Select Box", "ops.generic.select_box"),
                    wired("Select Circle", "ops.generic.select_circle"),
                    wired("Select Lasso", "ops.generic.select_lasso"),
                ],
                head: 1,
            },
            single(wired("Cursor", "ops.generic.cursor")),
        ],
        vec![
            single(wired("Move", "ops.transform.translate")),
            single(wired("Rotate", "ops.transform.rotate")),
            single(wired("Scale", "ops.transform.resize")),
            single(wired("Transform", "ops.transform.transform")),
        ],
        vec![annotate_slot()],
        vec![single(wired("Rip Region", "ops.mesh.rip"))],
        vec![
            single(wired("Grab", "brush.uv_sculpt.grab")),
            single(wired("Relax", "brush.uv_sculpt.relax")),
            single(wired("Pinch", "brush.uv_sculpt.pinch")),
        ],
    ]
}

fn mask_tool(tool: MaskEditorTool) -> ToolEntry {
    wired(tool.title(), tool.icon())
}

fn mask_tool_groups() -> Vec<Vec<ToolSlot>> {
    vec![
        vec![
            ToolSlot {
                members: vec![
                    mask_tool(MaskEditorTool::Tweak),
                    mask_tool(MaskEditorTool::SelectBox),
                    mask_tool(MaskEditorTool::SelectCircle),
                    mask_tool(MaskEditorTool::SelectLasso),
                ],
                head: 1,
            },
            single(mask_tool(MaskEditorTool::Cursor)),
        ],
        vec![
            single(mask_tool(MaskEditorTool::Move)),
            single(mask_tool(MaskEditorTool::Rotate)),
            single(mask_tool(MaskEditorTool::Scale)),
            single(mask_tool(MaskEditorTool::Transform)),
        ],
        vec![annotate_slot()],
    ]
}

fn paint_tool_groups() -> Vec<Vec<ToolSlot>> {
    vec![
        vec![
            single(wired("Brush", "brush.paint_texture.draw")),
            single(wired("Blur", "brush.paint_texture.soften")),
            single(wired("Smear", "brush.paint_texture.smear")),
            single(wired("Clone", "brush.paint_texture.clone")),
            single(wired("Fill", "brush.paint_texture.fill")),
            single(wired("Mask", "brush.paint_texture.mask")),
        ],
        vec![annotate_slot()],
    ]
}

pub fn tool_groups(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> Vec<Vec<ToolSlot>> {
    if snapshot.is_uv_editor {
        return if snapshot.in_edit_mode { uv_tool_groups() } else { Vec::new() };
    }

    match settings.mode(snapshot.in_texture_paint) {
        ImageEditorMode::Paint => paint_tool_groups(),
        ImageEditorMode::Mask => mask_tool_groups(),
        ImageEditorMode::View => vec![vec![single(wired(SAMPLE_TOOL, "ops.paint.sample")), annotate_slot()]],
    }
}

pub fn active_tool_title(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> Option<String> {
    if snapshot.is_uv_editor {
        return snapshot.in_edit_mode.then(|| settings.uv_tool.title().to_owned());
    }

    match settings.mode(snapshot.in_texture_paint) {
        ImageEditorMode::Paint => snapshot.active_paint_tool.clone(),
        ImageEditorMode::Mask => Some(settings.mask_tool.title().to_owned()),
        ImageEditorMode::View => Some(settings.view_tool.title().to_owned()),
    }
}

pub fn paint_tool_icon(title: &str) -> Option<&'static str> {
    paint_tool_groups()
        .into_iter()
        .flatten()
        .flat_map(|slot| slot.members)
        .find(|entry| entry.title == title)
        .map(|entry| entry.icon)
}

pub fn tool_icons() -> Vec<&'static str> {
    let mut icons: Vec<&'static str> = uv_tool_groups()
        .into_iter()
        .chain(paint_tool_groups())
        .chain(mask_tool_groups())
        .flatten()
        .flat_map(|slot| slot.members)
        .map(|entry| entry.icon)
        .collect();

    icons.push("ops.paint.sample");
    icons.sort_unstable();
    icons.dedup();

    icons
}

fn shown_member<'slot>(
    slot: &'slot ToolSlot,
    active: Option<&str>,
    remembered: &[(String, String)],
) -> &'slot ToolEntry {
    let head = &slot.members[slot.head.min(slot.members.len() - 1)];
    let titled = |title: &str| slot.members.iter().find(|member| member.title == title && member.arrives.is_none());
    let recalled = remembered.iter().find(|(group, _)| group == head.title).and_then(|(_, member)| titled(member));

    active.and_then(titled).or(recalled).unwrap_or(head)
}

pub struct ToolColumnInputs<'inputs> {
    pub groups: Vec<Vec<ToolSlot>>,
    pub active: Option<String>,
    pub remembered: &'inputs [(String, String)],
}

fn centred_square(area: PointRect, side_points: f32) -> PointRect {
    PointRect::new(
        (area.x + 0.5 * (area.width - side_points)).round(),
        (area.y + 0.5 * (area.height - side_points)).round(),
        side_points,
        side_points,
    )
}

fn place_slot(painter: &mut ImageEditorPainter<'_>, inputs: &ToolColumnInputs<'_>, slot: &ToolSlot, rect: PointRect) {
    if slot.members.is_empty() {
        return;
    }

    let shown = shown_member(slot, inputs.active.as_deref(), inputs.remembered);
    let head = &slot.members[slot.head.min(slot.members.len() - 1)];
    let selected = inputs.active.as_deref() == Some(shown.title);
    let press = ImageEditorPress::Tool { title: shown.title.to_owned() };
    let tooltip = match shown.arrives {
        Some(arrives) => format!("{} arrives with {arrives}", shown.title),
        None => shown.title.to_owned(),
    };

    let enabled = shown.arrives.is_none();
    let colours = painter.theme.toolbar_item;
    let tint = if selected { colours.text_selected } else { colours.text };

    let look = if selected { RowLook::PLAIN.pressed(true) } else { RowLook::PLAIN.flat() };
    let texts = [("tooltip", tooltip.as_str()), ("enabled", if enabled { SHOWN_TEXT } else { "" })];

    painter.place_table_control(PRESENTED_ACTION, &texts, Some(press.into()), look, rect);
    painter.draw.push(DrawItem::Icon(IconMark {
        rect: centred_square(rect, TOOL_ICON_POINTS),
        icon: shown.icon.to_owned(),
        tint: if enabled { tint } else { faded(tint, DISABLED_OPACITY) },
        is_idle_tool: !selected,
    }));
    if slot.members.len() < 2 || slot.members.iter().all(|member| member.arrives.is_some()) {
        return;
    }

    let choices = slot
        .members
        .iter()
        .filter(|member| member.arrives.is_none())
        .map(|member| OperationChoice {
            option: choice_option(member.title, member.title, Some(member.icon)),
            operation: PressedOperation::ImagePress(ImageEditorPress::GroupTool {
                head: head.title.to_owned(),
                title: member.title.to_owned(),
            }),
        })
        .collect();
    let menu_id = format!("{TOOL_GROUP_PREFIX}{}", head.title);
    let corner = PointRect::new(
        rect.max_x() - FLYOUT_CORNER_POINTS,
        rect.max_y() - FLYOUT_CORNER_POINTS,
        FLYOUT_CORNER_POINTS,
        FLYOUT_CORNER_POINTS,
    );

    painter.push_hit(HitTarget {
        rect: corner,
        widget: widget_id_of(&menu_id),
        kind: WidgetKind::Menu,
        control_id: menu_id.clone(),
        tooltip: Some(format!("{}: more tools", head.title)),
        action: HitAction::ChooseOperation { choices },
        enabled: true,
        ..HitTarget::default()
    });

    if let Some(polygon) = hold_action_polygon(rect, tint) {
        painter.push_polygon(polygon);
    }
}

pub fn lay_out_tool_column(painter: &mut ImageEditorPainter<'_>, inputs: &ToolColumnInputs<'_>, area: PointRect) {
    if inputs.groups.iter().all(Vec::is_empty) || area.height < TOOL_BUTTON_POINTS {
        return;
    }

    let column_x = area.x + COLUMN_MARGIN_POINTS + BACKDROP_PADDING_POINTS;
    let top = area.y + COLUMN_MARGIN_POINTS;
    let backdrop_index = painter.draw.items.len();
    let mut y = top + BACKDROP_PADDING_POINTS;
    let mut last_bottom = y;

    'groups: for (group_index, group) in inputs.groups.iter().enumerate() {
        if group_index > 0 {
            let line_y = (y + 0.5 * (GROUP_SEPARATOR_POINTS - TOOL_GAP_POINTS)).round() + 0.5;

            painter.push_line(
                RegionPoint { x: column_x + 4.0, y: line_y },
                RegionPoint { x: column_x + TOOL_BUTTON_POINTS - 4.0, y: line_y },
                1.0,
                TOOL_SEPARATOR,
            );
            y += GROUP_SEPARATOR_POINTS;
        }

        for slot in group {
            if y + TOOL_BUTTON_POINTS > area.max_y() - BACKDROP_PADDING_POINTS {
                break 'groups;
            }

            place_slot(painter, inputs, slot, PointRect::new(column_x, y, TOOL_BUTTON_POINTS, TOOL_BUTTON_POINTS));
            last_bottom = y + TOOL_BUTTON_POINTS;
            y += TOOL_BUTTON_POINTS + TOOL_GAP_POINTS;
        }
    }

    let backdrop = PointRect::new(
        area.x + COLUMN_MARGIN_POINTS,
        top,
        TOOL_BUTTON_POINTS + 2.0 * BACKDROP_PADDING_POINTS,
        last_bottom + BACKDROP_PADDING_POINTS - top,
    );

    painter.draw.items.insert(
        backdrop_index,
        DrawItem::RoundBox(RoundBox {
            rect: backdrop,
            radius_points: BACKDROP_RADIUS_POINTS,
            corners: RoundedCorners::ALL,
            fill_top: TOOL_BACKDROP,
            fill_bottom: TOOL_BACKDROP,
            outline: TRANSPARENT,
            emboss: None,
        }),
    );
}
