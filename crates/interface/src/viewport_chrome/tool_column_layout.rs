use crate::hit_path::hit_list::WidgetKind;
use crate::layout::header_strip::arrives_tooltip;
use crate::layout::toolbar_width_rule::toolbar_arrangement_of;
use crate::layout::widget_shape_presets::hold_action_polygon;
use melyth_interface_draw::draw_list::{DrawItem, RoundedCorners};
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

use crate::layout::header_strip::HeaderStrip;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::panels::row_look::RowLook;
use crate::viewport_chrome::chrome_canvas::{ButtonSpec, ChromeCanvas};
use crate::viewport_chrome::chrome_colours::tool_backdrop;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::default_tool::{DefaultToolContext, shown_tool_title_in};
use crate::viewport_chrome::tool_slots::{ToolEntry, ToolSlot};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

const TOOLBAR_ICON_POINTS: f32 = 32.0;
const COLUMN_MARGIN_FACTOR: f32 = 0.5;
const COLUMN_WIDTH_FACTOR: f32 = 1.25;
const COLUMN_MARGIN_POINTS: f32 = COLUMN_MARGIN_FACTOR * TOOLBAR_ICON_POINTS;
const COLUMN_WIDTH_POINTS: f32 = COLUMN_WIDTH_FACTOR * TOOLBAR_ICON_POINTS;
const TILE_HEIGHT_UNIT_FACTOR: f32 = 1.75;
const GROUP_SEPARATOR_POINTS: f32 = 6.0;
const FLYOUT_CORNER_POINTS: f32 = 10.0;
const BACKDROP_RADIUS_POINTS: f32 = 6.0;

struct TilePlace {
    rect: PointRect,
    corners: RoundedCorners,
    labelled: bool,
}

pub struct RememberedMember<'memory> {
    pub group_head: &'memory str,
    pub member: &'memory str,
}

pub struct ToolColumn {
    pub right_x: f32,
    pub band: PointRect,
}

pub struct ToolColumnBand {
    pub top: f32,
    pub bottom: f32,
    pub width_points: f32,
}

fn tile_height_points() -> f32 {
    reference_scale_roots().widget_unit_points() * TILE_HEIGHT_UNIT_FACTOR
}

fn tile_corners_of(index: usize, count: usize) -> RoundedCorners {
    let top = if index == 0 { RoundedCorners::TOP_LEFT.0 | RoundedCorners::TOP_RIGHT.0 } else { 0 };
    let bottom = if index + 1 == count { RoundedCorners::BOTTOM_LEFT.0 | RoundedCorners::BOTTOM_RIGHT.0 } else { 0 };

    RoundedCorners(top | bottom)
}

pub fn lay_out_tool_column(
    canvas: &mut ChromeCanvas<'_>,
    snapshot: &ViewportChromeSnapshot,
    remembered: &[RememberedMember<'_>],
    shown: &ToolColumnBand,
    strip: &mut HeaderStrip,
) -> ToolColumn {
    let groups: Vec<_> = snapshot.tool_groups.iter().filter(|group| !group.slots.is_empty()).collect();
    let (top, bottom) = (shown.top, shown.bottom);
    let tile_height = tile_height_points();
    if groups.is_empty() || bottom - top < tile_height {
        return ToolColumn { right_x: 0.0, band: PointRect::default() };
    }

    let arrangement = toolbar_arrangement_of(shown.width_points);
    let columns = arrangement.columns.max(1) as usize;
    let row_count: usize = groups.iter().map(|group| group.slots.len().div_ceil(columns)).sum();
    let content_points = row_count as f32 * tile_height + (groups.len() - 1) as f32 * GROUP_SEPARATOR_POINTS;
    let band_width = (shown.width_points - COLUMN_MARGIN_POINTS).max(COLUMN_WIDTH_POINTS);
    let tile_width = if arrangement.labelled { band_width } else { COLUMN_WIDTH_POINTS };
    let band = PointRect::new(COLUMN_MARGIN_POINTS, top, band_width, (bottom - top).min(content_points));
    let first_target = canvas.hits.targets.len();

    strip.adopt_measured(content_points, bottom - top);

    let mut y = top - strip.offset_points();

    canvas.push_fill(band, BACKDROP_RADIUS_POINTS, RoundedCorners::ALL, tool_backdrop());
    canvas.draw.push(DrawItem::ClipPush(band));

    for (group_index, group) in groups.iter().enumerate() {
        if group_index > 0 {
            y += GROUP_SEPARATOR_POINTS;
        }

        let rows = group.slots.len().div_ceil(columns);

        for (slot_index, slot) in group.slots.iter().enumerate() {
            let (row, column) = (slot_index / columns, slot_index % columns);
            let x = COLUMN_MARGIN_POINTS + column as f32 * COLUMN_WIDTH_POINTS;

            push_tool_slot(
                canvas,
                snapshot,
                slot,
                remembered,
                TilePlace {
                    rect: PointRect::new(x, y + row as f32 * tile_height, tile_width, tile_height),
                    corners: tile_corners_of(row, rows),
                    labelled: arrangement.labelled,
                },
            );
        }

        y += rows as f32 * tile_height;
    }

    canvas.draw.push(DrawItem::ClipPop);
    keep_targets_inside(canvas, first_target, band);

    ToolColumn { right_x: band.max_x(), band }
}

fn keep_targets_inside(canvas: &mut ChromeCanvas<'_>, first_target: usize, band: PointRect) {
    let mut index = first_target;

    while index < canvas.hits.targets.len() {
        let rect = canvas.hits.targets[index].rect;
        let shown_top = rect.y.max(band.y);
        let shown_bottom = rect.max_y().min(band.max_y());

        if shown_bottom > shown_top {
            canvas.hits.targets[index].rect = PointRect::new(rect.x, shown_top, rect.width, shown_bottom - shown_top);
            index += 1;
        } else {
            canvas.hits.targets.remove(index);
        }
    }
}

fn shown_member<'slot>(
    slot: &'slot ToolSlot,
    snapshot: &ViewportChromeSnapshot,
    remembered: &[RememberedMember<'_>],
) -> Option<&'slot ToolEntry> {
    let head = slot.head()?;
    let context = DefaultToolContext { mode: snapshot.mode, object_kind: snapshot.object_kind };
    let shown_tool = shown_tool_title_in(context, snapshot.active_tool.as_deref(), &snapshot.tool_groups);
    let active = shown_tool.and_then(|title| slot.member_titled(title));
    let recalled = remembered
        .iter()
        .find(|memory| memory.group_head == head.title)
        .and_then(|memory| slot.member_titled(memory.member));

    Some(active.or(recalled).unwrap_or(head))
}

fn push_tool_slot(
    canvas: &mut ChromeCanvas<'_>,
    snapshot: &ViewportChromeSnapshot,
    slot: &ToolSlot,
    remembered: &[RememberedMember<'_>],
    place: TilePlace,
) {
    let Some(shown) = shown_member(slot, snapshot, remembered) else {
        return;
    };
    let Some(head) = slot.head() else {
        return;
    };

    let rect = place.rect;
    let selected = snapshot.active_tool.as_deref() == Some(shown.title.as_str());
    let tooltip = arrives_tooltip(&shown.title, shown.arrives.as_deref().unwrap_or(""));
    let label = if place.labelled { shown.title.as_str() } else { "" };
    let activate = ChromeCommand::ActivateTool { title: shown.title.clone() }.into();
    let look = RowLook::PLAIN.toolbar_item().flat().pressed(selected);
    let tool = ChromeButton::new(activate, label, Some(&shown.icon))
        .told(&tooltip)
        .looking(look)
        .enabled_when(shown.is_wired());
    let neighbours = LeafNeighbours {
        above: place.corners.0 & RoundedCorners::TOP_LEFT.0 == 0,
        below: place.corners.0 & RoundedCorners::BOTTOM_LEFT.0 == 0,
        ..LeafNeighbours::default()
    };

    canvas.place_button(tool, rect, neighbours);

    if let Some(target) = canvas.hits.targets.last_mut() {
        target.label = Some(shown.title.clone());
    }

    if slot.wired_members().count() < 2 {
        return;
    }

    let corner = PointRect::new(
        rect.max_x() - FLYOUT_CORNER_POINTS,
        rect.max_y() - FLYOUT_CORNER_POINTS,
        FLYOUT_CORNER_POINTS,
        FLYOUT_CORNER_POINTS,
    );
    let options = slot
        .wired_members()
        .map(|member| ChoiceOption {
            identifier: member.title.clone(),
            label: member.title.clone(),
            icon: Some(member.icon.clone()),
            tooltip: None,
            arrives: None,
        })
        .collect();

    canvas.push_bare_target(ButtonSpec {
        rect: corner,
        control_id: format!("viewport.tool_group.{}", head.title),
        kind: WidgetKind::Menu,
        tooltip: Some(format!("{}: more tools", head.title)),
        operation: ChromeCommand::OpenToolGroup { head: head.title.clone(), options }.into(),
    });

    let mark = if selected { canvas.theme.toolbar_item.text_selected } else { canvas.theme.toolbar_item.text };

    if let Some(polygon) = hold_action_polygon(rect, mark) {
        canvas.draw.push(DrawItem::Polygon(polygon));
    }
}
