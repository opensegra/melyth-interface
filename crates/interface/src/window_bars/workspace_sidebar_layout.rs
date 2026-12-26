use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::default_theme::default_theme;
use crate::window_bars::bar_cells::BarCell;
use crate::window_bars::bar_colours::{sidebar_back, sidebar_edge, sidebar_section_text};
use crate::window_bars::bar_painter::BarPainter;
use crate::window_bars::bar_pointer::BarPointerStates;
use crate::window_bars::window_bar_icons::ADD_WORKSPACE_ICON;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use crate::window_bars::workspace_sidebar_snapshot::{SidebarWorkspace, WorkspaceSection, WorkspaceSidebarSnapshot};
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

const WIDGET_UNIT_POINTS: f32 = 20.0;
const SIDE_MARGIN_POINTS: f32 = 8.0;
const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
const ROW_HEIGHT_POINTS: f32 = 1.1 * WIDGET_UNIT_POINTS;
const SECTION_GAP_POINTS: f32 = 6.0;
const LABEL_RIGHT_PADDING_POINTS: f32 = 8.0;
const ADD_BUTTON_WIDTH_POINTS: f32 = WIDGET_UNIT_POINTS;
const ADD_BUTTON_HEIGHT_POINTS: f32 = ROW_HEIGHT_POINTS;
const ROW_INSET_POINTS: f32 = 4.0;
const ICON_INSET_POINTS: f32 = 4.0;
const ICON_SIZE_POINTS: f32 = 16.0;
const ICON_LABEL_GAP_POINTS: f32 = 8.0;
const LISTED_TITLE: &str = "Workspaces";
const MELYTH_TITLE: &str = "Melyth";

pub struct SidebarFrame {
    pub width_points: f32,
    pub height_points: f32,
    pub scroll_y_points: f32,
}

struct RowPlace<'snapshot> {
    workspace: &'snapshot SidebarWorkspace,
    shown: bool,
    compact: bool,
    rect: PointRect,
}

pub fn lay_out_workspace_sidebar(
    painter: &mut BarPainter<'_>,
    snapshot: &WorkspaceSidebarSnapshot,
    states: BarPointerStates,
    frame: &SidebarFrame,
) -> f32 {
    let whole = PointRect::new(0.0, 0.0, frame.width_points, frame.height_points);
    if whole.width <= 0.0 || whole.height <= 0.0 {
        return 0.0;
    }

    let compact = whole.width < snapshot.compact_below_points;
    let mut y = -frame.scroll_y_points;

    painter.push_flat_box(whole, sidebar_back());
    painter.push_clip(whole);
    y = place_section(painter, snapshot, states, WorkspaceSection::Listed, compact, whole, y);
    if snapshot.workspaces.iter().any(|workspace| workspace.section == WorkspaceSection::Melyth) {
        y = place_section(painter, snapshot, states, WorkspaceSection::Melyth, compact, whole, y + SECTION_GAP_POINTS);
    }

    painter.pop_clip();
    painter.push_line(
        RegionPoint { x: whole.max_x() - 0.5, y: 0.0 },
        RegionPoint { x: whole.max_x() - 0.5, y: whole.max_y() },
        sidebar_edge(),
    );

    y + frame.scroll_y_points
}

fn place_section(
    painter: &mut BarPainter<'_>,
    snapshot: &WorkspaceSidebarSnapshot,
    states: BarPointerStates,
    section: WorkspaceSection,
    compact: bool,
    whole: PointRect,
    top: f32,
) -> f32 {
    let header = PointRect::new(whole.x, top, whole.width, HEADER_HEIGHT_POINTS);
    let title = match section {
        WorkspaceSection::Listed => LISTED_TITLE,
        WorkspaceSection::Melyth => MELYTH_TITLE,
    };
    let mut title_width = header.width - 2.0 * SIDE_MARGIN_POINTS;

    if section == WorkspaceSection::Listed {
        let button = PointRect::new(
            header.max_x() - SIDE_MARGIN_POINTS - ADD_BUTTON_WIDTH_POINTS,
            (header.y + 0.5 * (header.height - ADD_BUTTON_HEIGHT_POINTS)).floor(),
            ADD_BUTTON_WIDTH_POINTS,
            ADD_BUTTON_HEIGHT_POINTS,
        );

        place_add_button(painter, states, button);
        title_width = button.x - header.x - 2.0 * SIDE_MARGIN_POINTS;
    }
    if !compact {
        let title_rect = PointRect::new(header.x + SIDE_MARGIN_POINTS, header.y, title_width.max(0.0), header.height);
        painter.push_text(title, title_rect, TextAlignment::Left, widget_text_points(), sidebar_section_text());
    }

    let mut y = header.max_y();

    for workspace in snapshot.workspaces.iter().filter(|workspace| workspace.section == section) {
        let rect = PointRect::new(whole.x, y, whole.width, ROW_HEIGHT_POINTS);

        if rect.max_y() > whole.y && rect.y < whole.max_y() {
            let shown = workspace.id == snapshot.shown;
            place_row(painter, states, &RowPlace { workspace, shown, compact, rect });
        }

        y += ROW_HEIGHT_POINTS;
    }

    y
}

fn place_add_button(painter: &mut BarPainter<'_>, states: BarPointerStates, button: PointRect) {
    let add = BarCell {
        cell: "workspace.add",
        look: RowLook::PLAIN.flat().menu(),
        press: Some(PressedOperation::Workspace(WorkspaceOperation::AddMenu)),
        icon: ADD_WORKSPACE_ICON,
        ..BarCell::default()
    };

    painter.place_cell(&add, button, states);
}

fn row_text_colour(shown: bool, states: BarPointerStates) -> Rgba {
    let regular = default_theme().regular;

    if shown || states.pressed.is_some() { regular.text_selected } else { regular.text }
}

fn place_row(painter: &mut BarPainter<'_>, states: BarPointerStates, place: &RowPlace<'_>) {
    let rect = place.rect;
    let highlight = PointRect::new(
        rect.x + ROW_INSET_POINTS,
        rect.y + 1.0,
        (rect.width - 2.0 * ROW_INSET_POINTS).max(0.0),
        rect.height - 2.0,
    );
    let workspace = place.workspace;
    let activate = PressedOperation::Workspace(WorkspaceOperation::Activate { workspace: workspace.id.clone() });
    let tooltip = workspace.tooltip(place.compact);
    let button = BarCell {
        cell: if place.compact { "workspace.compact" } else { "workspace.row" },
        press: Some(activate),
        icon: &workspace.icon,
        tooltip: &tooltip,
        look: if place.compact { RowLook::PLAIN.flat() } else { RowLook::PLAIN.flat().text_left() }
            .pressed(place.shown),
        ..BarCell::default()
    };

    painter.place_cell(&button, highlight, states);

    if place.compact {
        return;
    }

    let colour = row_text_colour(place.shown, states);
    let icon_rect = PointRect::new(
        highlight.x + ICON_INSET_POINTS,
        highlight.y + 0.5 * (highlight.height - ICON_SIZE_POINTS),
        ICON_SIZE_POINTS,
        ICON_SIZE_POINTS,
    );

    painter.push_icon(icon_rect, &workspace.icon, colour);

    let arrives = workspace.arrives.as_deref();
    let badge_width =
        arrives.map_or(0.0, |text| painter.measure(text, widget_text_points()).ceil() + LABEL_RIGHT_PADDING_POINTS);
    let label_x = highlight.x + ICON_INSET_POINTS + ICON_SIZE_POINTS + ICON_LABEL_GAP_POINTS;
    let label_right = highlight.max_x() - badge_width - LABEL_RIGHT_PADDING_POINTS;
    let label_rect = PointRect::new(label_x, highlight.y, (label_right - label_x).max(0.0), highlight.height);

    painter.push_text(&workspace.title, label_rect, TextAlignment::Left, widget_text_points(), colour);

    let Some(arrives) = arrives else { return };

    let badge = PointRect::new(highlight.max_x() - badge_width, highlight.y, badge_width, highlight.height);
    let badge_cell = BarCell { cell: "workspace.badge", text: arrives, ..BarCell::default() };

    painter.place_cell(&badge_cell, badge, states);
}
