use crate::layout::header_strip::HeaderStrip;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::space_colours::EDITOR_BORDER;
use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::header_bars::header_bar_rows;
use crate::panels::panel_row::PanelRow;
use crate::top_bar::top_bar_colours::bar_back;
use crate::top_bar::top_bar_header_rows::{TOP_BAR_HEADER_REGION, TOP_BAR_SPACE, TopBarHeaderValues, pressed_of};
use crate::top_bar::top_bar_operation::TopBarOperation;
use crate::top_bar::top_bar_operators::{
    ADD_ICON, ADD_VIEW_LAYER_CONTROL, AI_CONTROL_ICON, CHECK_VIEWS_ICON, DELETE_ICON, DUPLICATE_ICON,
    NEW_SCENE_CONTROL, NEW_SCENE_KINDS, NEW_VIEW_LAYER_KINDS, PINNED_ICON, SCENE_CONTROL, SCENE_ICON, SCENE_NAME_PATH,
    UNPINNED_ICON, VIEW_LAYER_CONTROL, VIEW_LAYER_ICON, VIEW_LAYER_NAME_PATH, list_kind_options, list_named_options,
};
use crate::top_bar::top_bar_painter::TopBarPainter;
use crate::top_bar::top_bar_shown_reads::{MENU_READS, scene_template_reads, view_layer_template_reads};
use crate::top_bar::top_bar_snapshot::{ButtonShown, TopBarSnapshot, TopBarWorkspace};
use crate::tree::read_keys::{EDITOR_CHOICE_READS, LOG_READS, PREFERENCES_READS, WORKSPACE_READS};
use crate::window_bars::bar_cells::BarCell;
use crate::window_bars::bar_painter::centred_square;
use crate::window_bars::running_jobs_template::{running_job_rows, running_job_width_points};
use crate::window_bars::status_bar_shown_reads::STATUS_JOB_READS;
use crate::window_bars::status_bar_snapshot::RunningJob;
use crate::window_bars::window_bar_icons::WARNING_ICON;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::names::variant_names::named_variant;

const REGION_OFFSET_POINTS: f32 = 4.0;
const ITEM_GAP_POINTS: f32 = 5.0;
const SEPARATOR_WIDTH_POINTS: f32 = 6.0;
const SEPARATOR_ALPHA: f32 = 30.0 / 255.0;
const BUTTON_TOP_POINTS: f32 = 3.0;
const TAB_TOP_POINTS: f32 = 2.0;
const TAB_HEIGHT_UNITS: f32 = 1.1;
const TAB_PAD_UNITS: f32 = 1.0;
const PULLDOWN_PAD_UNITS: f32 = 0.75;
const EDGE_BAND_POINTS: f32 = 0.5;
const OVERFLOW_FADE_POINTS: f32 = 16.0;
const OVERFLOW_TRANSITION_POINTS: f32 = 20.0;
const BROWSE_UNITS: f32 = 1.6;
const ADD_WORKSPACE_TOOLTIP: &str = "Add Workspace";
const NAME_MARGIN_UNITS: f32 = 0.75;
const NAME_LEAST_UNITS: f32 = 4.0;
const NAME_MOST_UNITS: f32 = 16.0;
const PIN_ROOM_UNITS: f32 = 1.0;
const LABEL_PADDING_FACTOR: f32 = 0.4;
const LABEL_ICON_POINTS: f32 = 16.0;
const PIN_SIZE_FACTOR: f32 = 0.8;
const PIN_INSET_FACTOR: f32 = 0.2;
const MEMORY_SAMPLE: &str = "Process memory 8888.8 MiB";
const MEMORY_TOOLTIP: &str = "The whole process's memory footprint. Click for CPU, frame time and the full breakdown";
const CONNECTED_TOOLTIP: &str =
    "AI control is on and clients are connected. Their edits appear in Undo with their name.";
const IDLE_TOOLTIP: &str = "AI control is on, and no client is connected. Turn it off in Settings.";
const CHECK_VIEWS_TOOLTIP: &str = "Compare the model with every reference (\u{21e7}\u{2318}K)";
const PIN_TOOLTIP: &str = "Remember the last used scene for the current workspace and switch to it whenever this \
                           workspace is activated again";

struct RowCursor {
    right_x: f32,
    left_limit: f32,
    y: f32,
    unit: f32,
}

impl RowCursor {
    fn take_from_right(&mut self, width: f32) -> Option<PointRect> {
        let x = self.right_x - width;
        if x < self.left_limit {
            return None;
        }

        self.right_x = x - ITEM_GAP_POINTS;

        Some(PointRect::new(x, self.y, width, self.unit))
    }

    fn region_left_x(&self, width: f32) -> f32 {
        let content_left = self.right_x + ITEM_GAP_POINTS;
        if content_left >= width - REGION_OFFSET_POINTS {
            return width;
        }

        content_left - REGION_OFFSET_POINTS
    }
}

struct IdTemplate<'spec> {
    selector_control: &'spec str,
    name_path: &'spec str,
    new_control: &'spec str,
    icon: &'spec str,
    names: &'spec [String],
    active: &'spec str,
    kinds: &'spec [(&'spec str, &'spec str)],
    delete_operation: TopBarOperation,
    activate: fn(String) -> TopBarOperation,
    create: fn(&str) -> Option<TopBarOperation>,
    browse_tooltip: &'spec str,
    new_tooltip: &'spec str,
    delete_tooltip: &'spec str,
    name_tooltip: &'spec str,
    pinned: Option<bool>,
}

pub fn lay_out_top_bar(
    painter: &mut TopBarPainter<'_>,
    snapshot: &TopBarSnapshot,
    shows_menus: bool,
    width: f32,
    height: f32,
    strip: &mut HeaderStrip,
) -> PointRect {
    if width <= 0.0 || height <= 0.0 {
        return PointRect::default();
    }

    let unit = painter.unit();
    let left_edge = snapshot.leading_inset_points.max(0.0);
    let band_top = (height - EDGE_BAND_POINTS).max(0.0);
    let mut cursor = RowCursor {
        right_x: width - REGION_OFFSET_POINTS,
        left_limit: left_edge + REGION_OFFSET_POINTS,
        y: BUTTON_TOP_POINTS,
        unit,
    };

    painter.push_flat_box(PointRect::new(0.0, 0.0, width, band_top), bar_back());
    painter.push_flat_box(PointRect::new(0.0, band_top, width, height - band_top), EDITOR_BORDER);
    place_right_group(painter, snapshot, &mut cursor);

    let left_region = PointRect::new(left_edge, 0.0, (cursor.region_left_x(width) - left_edge).max(0.0), band_top);

    painter.push_clip(left_region);

    let content_width = place_left_header(painter, snapshot, shows_menus, left_region, strip.offset_points());

    strip.adopt_measured(content_width + 2.0 * REGION_OFFSET_POINTS, left_region.width);
    place_overflow_fade(painter, left_region, strip);
    painter.pop_clip();

    left_region
}

fn label_button_width(painter: &mut TopBarPainter<'_>, text: &str, has_icon: bool) -> f32 {
    let padding = LABEL_PADDING_FACTOR * painter.unit();
    let icon_width = if has_icon { LABEL_ICON_POINTS + 0.5 * padding } else { 0.0 };

    (painter.measure(text) + icon_width + 2.0 * padding).ceil()
}

fn label_button_cell<'cell>(
    press: PressedOperation,
    text: &'cell str,
    icon: &'cell str,
    tooltip: &'cell str,
    bordered: bool,
) -> BarCell<'cell> {
    BarCell {
        cell: "top.label_button",
        press: Some(press),
        text,
        icon,
        tooltip,
        look: if bordered { RowLook::PLAIN } else { RowLook::PLAIN.flat() },
        ..BarCell::default()
    }
}

fn place_left_header(
    painter: &mut TopBarPainter<'_>,
    snapshot: &TopBarSnapshot,
    shows_menus: bool,
    region: PointRect,
    scrolled_points: f32,
) -> f32 {
    let start = region.x + REGION_OFFSET_POINTS - scrolled_points;
    let values = TopBarHeaderValues::left_side(shows_menus, snapshot.area_maximized);
    let rows = header_bar_rows(TOP_BAR_SPACE, TOP_BAR_HEADER_REGION, &values.bar_values());
    let mut x = start;

    for row in rows.iter().flat_map(|bar| bar.child_rows()) {
        x = place_left_row(painter, snapshot, row, x, region);
    }

    x - start
}

fn place_left_row(
    painter: &mut TopBarPainter<'_>,
    snapshot: &TopBarSnapshot,
    row: &PanelRow,
    x: f32,
    region: PointRect,
) -> f32 {
    match row {
        PanelRow::Row { children, .. } => {
            return children.iter().fold(x, |x, child| place_left_row(painter, snapshot, child, x, region));
        }
        PanelRow::Pulldown { children } => {
            return painter.placed_reading(&MENU_READS, |painter| place_editor_menus(painter, children, x, region));
        }
        PanelRow::Separator => {
            let line_x = x + ITEM_GAP_POINTS;

            place_separator_line(painter, line_x);

            return line_x + SEPARATOR_WIDTH_POINTS + ITEM_GAP_POINTS;
        }
        _ => {}
    }

    match pressed_of(row) {
        Some((PressedOperation::Template { template: PanelTemplate::IdTabs, .. }, _, _)) => {
            painter.placed_reading(&WORKSPACE_READS, |painter| place_workspace_tabs(painter, snapshot, x, region))
        }
        Some((PressedOperation::CollapsedMenus { .. }, _, _)) => {
            painter.placed_reading(&MENU_READS, |painter| place_square_row(painter, row, x, region))
        }
        Some((_, label, has_icon)) => painter.placed_reading(&EDITOR_CHOICE_READS, |painter| {
            place_label_row(painter, row, (label, has_icon), x, region)
        }),
        None => x,
    }
}

fn place_editor_menus(painter: &mut TopBarPainter<'_>, menus: &[PanelRow], start: f32, region: PointRect) -> f32 {
    let unit = painter.unit();
    let mut x = start;

    for menu in menus {
        let title = pressed_of(menu).map_or("", |(_, label, _)| label);
        let width = match title.is_empty() {
            true => unit,
            false => painter.measure(title).trunc() + (PULLDOWN_PAD_UNITS * unit).ceil(),
        };

        painter.place_row(menu, PointRect::new(x, BUTTON_TOP_POINTS, width, unit), LeafNeighbours::default(), region);
        x += width;
    }

    x
}

fn place_square_row(painter: &mut TopBarPainter<'_>, row: &PanelRow, start: f32, region: PointRect) -> f32 {
    let unit = painter.unit();

    painter.place_row(row, PointRect::new(start, BUTTON_TOP_POINTS, unit, unit), LeafNeighbours::default(), region);

    start + unit
}

fn place_label_row(
    painter: &mut TopBarPainter<'_>,
    row: &PanelRow,
    (label, has_icon): (&str, bool),
    start: f32,
    region: PointRect,
) -> f32 {
    let width = label_button_width(painter, label, has_icon);

    if start + width > region.max_x() {
        return start;
    }

    let rect = PointRect::new(start, BUTTON_TOP_POINTS, width, painter.unit());

    painter.place_row(row, rect, LeafNeighbours::default(), region);

    start + width
}

fn place_separator_line(painter: &mut TopBarPainter<'_>, x: f32) {
    let middle = x + 0.5 * SEPARATOR_WIDTH_POINTS;
    let line = painter.theme.menu_item.text;
    let colour = Rgba { alpha: SEPARATOR_ALPHA, ..line };
    let top = BUTTON_TOP_POINTS;

    painter.push_flat_box(PointRect::new(middle - 0.5, top, 1.0, painter.unit()), colour);
}

fn place_workspace_tabs(
    painter: &mut TopBarPainter<'_>,
    snapshot: &TopBarSnapshot,
    start: f32,
    region: PointRect,
) -> f32 {
    let unit = painter.unit();
    let height = TAB_HEIGHT_UNITS * unit;
    let mut x = start;

    for workspace in &snapshot.workspaces {
        let width = painter.measure(&workspace.title).trunc() + TAB_PAD_UNITS * unit;
        let rect = PointRect::new(x, TAB_TOP_POINTS, width, height);

        x += width;
        if rect.max_x() <= region.x || rect.x >= region.max_x() {
            continue;
        }

        place_workspace_tab(painter, workspace, workspace.id == snapshot.shown_workspace, rect, region);
    }

    let add_rect = PointRect::new(x, TAB_TOP_POINTS, unit, height);

    if add_rect.max_x() > region.x && add_rect.x < region.max_x() {
        place_add_workspace_tab(painter, add_rect, region);
    }

    x + unit
}

fn place_add_workspace_tab(painter: &mut TopBarPainter<'_>, rect: PointRect, region: PointRect) {
    let add = BarCell {
        cell: "top.tab",
        look: RowLook::PLAIN.tab().pressed(false),
        press: Some(PressedOperation::Workspace(WorkspaceOperation::AddMenu)),
        icon: ADD_ICON,
        tooltip: ADD_WORKSPACE_TOOLTIP,
        ..BarCell::default()
    };

    painter.place_cell(&add, rect, LeafNeighbours::default(), region);
}

fn place_workspace_tab(
    painter: &mut TopBarPainter<'_>,
    workspace: &TopBarWorkspace,
    shown: bool,
    rect: PointRect,
    region: PointRect,
) {
    let activate = PressedOperation::Workspace(WorkspaceOperation::Activate { workspace: workspace.id.clone() });
    let tab = BarCell {
        cell: "top.tab",
        press: Some(activate),
        text: &workspace.title,
        tooltip: &workspace.tooltip,
        look: RowLook::PLAIN.tab().pressed(shown),
        ..BarCell::default()
    };

    painter.place_cell(&tab, rect, LeafNeighbours::default(), region);
}

fn place_overflow_fade(painter: &mut TopBarPainter<'_>, region: PointRect, strip: &HeaderStrip) {
    let hidden_right = strip.hidden_points() - strip.offset_points();
    let hidden_left = strip.offset_points();
    let back = bar_back();
    let opaque = Rgba { alpha: 1.0, ..back };

    if hidden_right > 0.0 {
        let strength = (hidden_right / OVERFLOW_TRANSITION_POINTS).min(1.0);
        let rect = PointRect::new(region.max_x() - OVERFLOW_FADE_POINTS, region.y, OVERFLOW_FADE_POINTS, region.height);

        painter.push_horizontal_fade(rect, opaque, strength, true);
    }
    if hidden_left > 0.0 {
        let strength = (hidden_left / OVERFLOW_TRANSITION_POINTS).min(1.0);
        let rect = PointRect::new(region.x, region.y, OVERFLOW_FADE_POINTS, region.height);

        painter.push_horizontal_fade(rect, opaque, strength, false);
    }
}

fn place_right_group(painter: &mut TopBarPainter<'_>, snapshot: &TopBarSnapshot, cursor: &mut RowCursor) {
    painter.placed_reading(&PREFERENCES_READS, |painter| place_check_views(painter, snapshot.check_views, cursor));
    if let Some(clients) = snapshot.ai_clients {
        painter.placed_reading(&EDITOR_CHOICE_READS, |painter| place_ai_clients(painter, clients, cursor));
    }
    if !snapshot.active_scene.is_empty() {
        let view_layer_reads = view_layer_template_reads();
        let scene_reads = scene_template_reads();

        painter.placed_reading(&view_layer_reads, |painter| {
            place_id_template(
                painter,
                cursor,
                &IdTemplate {
                    selector_control: VIEW_LAYER_CONTROL,
                    name_path: VIEW_LAYER_NAME_PATH,
                    new_control: ADD_VIEW_LAYER_CONTROL,
                    icon: VIEW_LAYER_ICON,
                    names: &snapshot.view_layers,
                    active: &snapshot.active_view_layer,
                    kinds: &NEW_VIEW_LAYER_KINDS,
                    delete_operation: TopBarOperation::RemoveViewLayer,
                    activate: |name| TopBarOperation::ActivateViewLayer { name },
                    create: |kind| Some(TopBarOperation::AddViewLayer { kind: named_variant(kind)? }),
                    browse_tooltip: "Browse View Layer to be linked",
                    new_tooltip: "Add View Layer",
                    delete_tooltip: "Remove the selected view layer",
                    name_tooltip: "View Layer name: press Return to rename it",
                    pinned: None,
                },
            )
        });
        painter.placed_reading(&scene_reads, |painter| {
            place_id_template(
                painter,
                cursor,
                &IdTemplate {
                    selector_control: SCENE_CONTROL,
                    name_path: SCENE_NAME_PATH,
                    new_control: NEW_SCENE_CONTROL,
                    icon: SCENE_ICON,
                    names: &snapshot.scenes,
                    active: &snapshot.active_scene,
                    kinds: &NEW_SCENE_KINDS,
                    delete_operation: TopBarOperation::DeleteScene,
                    activate: |name| TopBarOperation::ActivateScene { name },
                    create: |kind| Some(TopBarOperation::NewScene { kind: named_variant(kind)? }),
                    browse_tooltip: "Browse Scene to be linked",
                    new_tooltip: "New Scene",
                    delete_tooltip: "Delete active scene",
                    name_tooltip: "Scene name: press Return to rename it",
                    pinned: Some(snapshot.scene_pinned),
                },
            )
        });
    }
    if let Some(job) = &snapshot.running_job {
        painter.placed_reading(&STATUS_JOB_READS, |painter| place_running_job(painter, job, cursor));
    }
    if let Some(banner) = &snapshot.report_banner {
        painter.placed_reading(&LOG_READS, |painter| place_report_banner(painter, banner, cursor));
    }
    if let Some(megabytes) = snapshot.process_footprint_megabytes {
        painter.placed_reading(&EDITOR_CHOICE_READS, |painter| place_process_memory(painter, megabytes, cursor));
    }
}

fn place_running_job(painter: &mut TopBarPainter<'_>, job: &RunningJob, cursor: &mut RowCursor) {
    let rows = running_job_rows(job, painter.atlas);
    let Some(group) = cursor.take_from_right(running_job_width_points(&rows)) else { return };

    for placed in &rows {
        let slot = PointRect::new(group.x + placed.left_points, group.y, placed.width_points, group.height);
        let rect = if placed.square {
            centred_square(slot, placed.width_points.min(group.height), painter.atlas.pixels_per_point())
        } else {
            slot
        };

        painter.place_row(&placed.row, rect, LeafNeighbours::default(), rect);
    }
}

fn place_report_banner(painter: &mut TopBarPainter<'_>, banner: &str, cursor: &mut RowCursor) {
    let width = label_button_width(painter, banner, true);
    let Some(rect) = cursor.take_from_right(width) else { return };

    let cell = BarCell { cell: "top.banner", text: banner, icon: WARNING_ICON, ..BarCell::default() };

    painter.place_cell(&cell, rect, LeafNeighbours::default(), rect);
}

fn place_check_views(painter: &mut TopBarPainter<'_>, shown: ButtonShown, cursor: &mut RowCursor) {
    if shown == ButtonShown::Hidden {
        return;
    }
    let Some(rect) = cursor.take_from_right(cursor.unit) else { return };

    let check = BarCell {
        cell: "top.icon_button",
        press: Some(PressedOperation::TopBar(TopBarOperation::CheckViews)),
        icon: CHECK_VIEWS_ICON,
        tooltip: CHECK_VIEWS_TOOLTIP,
        disabled: shown != ButtonShown::Enabled,
        ..BarCell::default()
    };

    painter.place_cell(&check, rect, LeafNeighbours::default(), rect);
}

fn place_ai_clients(painter: &mut TopBarPainter<'_>, clients: u32, cursor: &mut RowCursor) {
    let text = if clients == 1 { "1 AI client".to_owned() } else { format!("{clients} AI clients") };
    let width = label_button_width(painter, &text, true);
    let Some(rect) = cursor.take_from_right(width) else { return };

    let connected = clients > 0;

    let tooltip = if connected { CONNECTED_TOOLTIP } else { IDLE_TOOLTIP };
    let show = PressedOperation::of_operator(OperatorId::SCREEN_USERPREF_SHOW);

    painter.place_cell(
        &label_button_cell(show, &text, AI_CONTROL_ICON, tooltip, false),
        rect,
        LeafNeighbours::default(),
        rect,
    );
}

fn place_process_memory(painter: &mut TopBarPainter<'_>, megabytes: f64, cursor: &mut RowCursor) {
    let width = label_button_width(painter, MEMORY_SAMPLE, false);
    let Some(rect) = cursor.take_from_right(width) else { return };

    let text = format!("Process memory {megabytes:.1} MiB");

    let statistics = PressedOperation::TopBar(TopBarOperation::ShowStatistics);

    painter.place_cell(
        &label_button_cell(statistics, &text, "", MEMORY_TOOLTIP, false),
        rect,
        LeafNeighbours::default(),
        rect,
    );
}

fn name_field_width_points(painter: &mut TopBarPainter<'_>, name: &str, unit: f32) -> f32 {
    let wanted = painter.measure(name).trunc() + (NAME_MARGIN_UNITS * unit).trunc();

    wanted.clamp(NAME_LEAST_UNITS * unit, NAME_MOST_UNITS * unit)
}

fn place_id_template(painter: &mut TopBarPainter<'_>, cursor: &mut RowCursor, template: &IdTemplate<'_>) {
    let unit = cursor.unit;
    let browse_width = (BROWSE_UNITS * unit).trunc();
    let pin_room = if template.pinned.is_some() { PIN_ROOM_UNITS * unit } else { 0.0 };
    let selector_width = browse_width + name_field_width_points(painter, template.active, unit) + pin_room;
    let Some(rect) = cursor.take_from_right(selector_width + 2.0 * unit) else { return };

    let browse_rect = PointRect::new(rect.x, rect.y, browse_width, unit);
    let name_rect = PointRect::new(browse_rect.max_x(), rect.y, selector_width - browse_width, unit);
    let new_rect = PointRect::new(rect.x + selector_width, rect.y, unit, unit);
    let delete_rect = PointRect::new(new_rect.max_x(), rect.y, unit, unit);
    let browse_options = list_named_options(template.names, template.icon);
    let browse_choices: Vec<OperationChoice> = browse_options
        .iter()
        .map(|option| OperationChoice {
            option: option.clone(),
            operation: PressedOperation::TopBar((template.activate)(option.identifier.clone())),
        })
        .collect();
    let new_choices: Vec<OperationChoice> = list_kind_options(template.kinds)
        .into_iter()
        .filter_map(|option| {
            let operation = PressedOperation::TopBar((template.create)(&option.identifier)?);

            Some(OperationChoice { option, operation })
        })
        .collect();
    let new_icon = if template.active.is_empty() { ADD_ICON } else { DUPLICATE_ICON };
    let browse = BarCell {
        cell: "top.choice",
        path: template.selector_control,
        icon: template.icon,
        tooltip: template.browse_tooltip,
        options: browse_options,
        ..BarCell::default()
    };
    let name =
        BarCell { cell: "top.name", path: template.name_path, tooltip: template.name_tooltip, ..BarCell::default() };
    let new = BarCell {
        cell: "top.choice",
        path: template.new_control,
        icon: new_icon,
        tooltip: template.new_tooltip,
        options: list_kind_options(template.kinds),
        ..BarCell::default()
    };
    let delete = BarCell {
        cell: "top.icon_button",
        press: Some(PressedOperation::TopBar(template.delete_operation.clone())),
        icon: DELETE_ICON,
        tooltip: template.delete_tooltip,
        disabled: template.names.len() <= 1,
        ..BarCell::default()
    };

    painter.show_value(template.selector_control, ShownValue::Choice(template.active.to_owned()));
    painter.show_value(template.name_path, ShownValue::Text(template.active.to_owned()));
    painter.show_value(template.new_control, ShownValue::Choice(String::new()));
    painter.place_choice_cell(&browse, &browse_choices, (browse_rect, rect), LeafNeighbours::in_row(0, 4));
    painter.place_cell(&name, name_rect, LeafNeighbours::in_row(1, 4), rect);
    painter.place_choice_cell(&new, &new_choices, (new_rect, rect), LeafNeighbours::in_row(2, 4));
    painter.place_cell(&delete, delete_rect, LeafNeighbours::in_row(3, 4), rect);

    if let Some(pinned) = template.pinned {
        let side = PIN_SIZE_FACTOR * name_rect.height;
        let right = name_rect.max_x() - PIN_INSET_FACTOR * side;
        let slot = PointRect::new(right - side, name_rect.y, side, name_rect.height);
        let pin_icon = if pinned { PINNED_ICON } else { UNPINNED_ICON };
        let toggle = PressedOperation::of_operator(OperatorId::WORKSPACE_SCENE_PIN_TOGGLE);
        let pin = BarCell {
            cell: "top.flat_icon_button",
            look: RowLook::PLAIN.flat(),
            press: Some(toggle),
            icon: pin_icon,
            tooltip: PIN_TOOLTIP,
            ..BarCell::default()
        };

        painter.place_cell(&pin, slot, LeafNeighbours::default(), slot);
    }
}
