use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::header_strip::arrives_tooltip;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::panels::row_look::RowLook;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::category_tabs::{CategoryRail, CategoryTab, TabSide, lay_out_category_tabs};
use crate::layout::layout_leaf::LeafNeighbours;
use crate::media_editors::media_colours::{TOOLBAR_BACK, region_edge, tab_strip_back};
use crate::window_bars::bar_cells::BarCell;

use crate::media_editors::media_editor_snapshot::{SidebarTab, ToolButton};
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::sidebar_panels::PanelSide;

const TOOL_BUTTON_POINTS: f32 = 32.0;
const COLUMN_PADDING_POINTS: f32 = 4.0;
const TOOL_GAP_POINTS: f32 = 2.0;

pub fn lay_out_tool_column(
    painter: &mut MediaPainter<'_>,
    column: PointRect,
    tools: &[ToolButton],
    chosen: Option<&str>,
) {
    if tools.is_empty() || column.width <= 0.0 {
        return;
    }

    let used_height = 2.0 * COLUMN_PADDING_POINTS + tools.len() as f32 * (TOOL_BUTTON_POINTS + TOOL_GAP_POINTS);

    painter
        .push_flat_box(PointRect::new(column.x, column.y, column.width, used_height.min(column.height)), TOOLBAR_BACK);

    let mut y = column.y + COLUMN_PADDING_POINTS;

    for tool in tools {
        if y + TOOL_BUTTON_POINTS > column.max_y() {
            break;
        }

        let rect = PointRect::new(column.x + COLUMN_PADDING_POINTS, y, TOOL_BUTTON_POINTS, TOOL_BUTTON_POINTS);
        let arrives = tool.arrives.as_deref();
        let press = PressedOperation::MediaWidget(MediaWidgetPress::Tool { title: tool.title.clone() });
        let tooltip = arrives.map_or_else(|| tool.title.clone(), |issue| arrives_tooltip(&tool.title, issue));
        let button = BarCell {
            cell: "media.toggle",
            look: RowLook::PLAIN.flat().pressed(chosen == Some(tool.title.as_str())),
            press: Some(press),
            icon: &tool.icon,
            tooltip: &tooltip,
            disabled: tool.arrives.is_some(),
            ..BarCell::default()
        };

        painter.place_cell(&button, rect, LeafNeighbours::default());
        y += TOOL_BUTTON_POINTS + TOOL_GAP_POINTS;
    }
}

fn press_on_tab(side: PanelSide, tab: &str) -> MediaWidgetPress {
    let tab = tab.to_owned();

    match side {
        PanelSide::Sidebar => MediaWidgetPress::SidebarTab { tab },
        PanelSide::Toolbar => MediaWidgetPress::ToolbarTab { tab },
    }
}

pub fn lay_out_tab_strip(
    painter: &mut MediaPainter<'_>,
    strip: PointRect,
    (side, tabs): (PanelSide, &[SidebarTab]),
    shown_tab: &str,
) {
    if strip.width <= 0.0 || strip.height <= 0.0 {
        return;
    }

    let (edge_x, text_side) = match side {
        PanelSide::Sidebar => (strip.x + 0.5, TabSide::RightOfRegion),
        PanelSide::Toolbar => (strip.max_x() - 0.5, TabSide::LeftOfRegion),
    };

    painter.push_flat_box(strip, tab_strip_back());
    painter.push_vertical_line(edge_x, strip.y, strip.max_y(), 1.0, region_edge());
    painter.push_clip(strip);

    let category_tabs: Vec<CategoryTab> = tabs
        .iter()
        .map(|tab| CategoryTab {
            title: tab.title.clone(),
            operation: PressedOperation::MediaWidget(press_on_tab(side, &tab.tab)),
            active: tab.tab == shown_tab,
            enabled: true,
        })
        .collect();
    let states = painter.widget_states();
    let rail = CategoryRail {
        column: PointRect::new(strip.x + 2.0, strip.y, strip.width - 4.0, strip.height),
        side: text_side,
        states: &states,
        theme: painter.theme,
    };
    let laid = lay_out_category_tabs(&category_tabs, &rail, painter.atlas);

    painter.place_laid(laid);
    painter.pop_clip();
}
