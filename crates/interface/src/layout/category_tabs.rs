use crate::components::tab_button::{TabButton, tab_button_row};
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::node_placement::TURNED_LABEL_PADDING_POINTS;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::row_look::RowLook;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

const TAB_GAP_POINTS: f32 = 4.0;
const DOWNWARD_QUARTER_TURNS: u8 = 1;
const UPWARD_QUARTER_TURNS: u8 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct CategoryTab {
    pub title: String,
    pub operation: PressedOperation,
    pub active: bool,
    pub enabled: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabSide {
    LeftOfRegion,
    RightOfRegion,
}

impl TabSide {
    fn quarter_turns(self) -> u8 {
        match self {
            TabSide::LeftOfRegion => UPWARD_QUARTER_TURNS,
            TabSide::RightOfRegion => DOWNWARD_QUARTER_TURNS,
        }
    }
}

pub struct CategoryRail<'frame> {
    pub column: PointRect,
    pub side: TabSide,
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
}

pub fn tab_length_points(title: &str, theme: &InterfaceTheme, atlas: &mut TextMeasure) -> f32 {
    atlas.measure_width_points(title, theme.text_size_points).ceil() + 2.0 * TURNED_LABEL_PADDING_POINTS
}

pub fn lay_out_category_tabs(tabs: &[CategoryTab], rail: &CategoryRail<'_>, atlas: &mut TextMeasure) -> LaidOutRegion {
    let values = ShownRowValues::default();
    let look = RowLook::PLAIN.tab().text_turned(rail.side.quarter_turns());
    let mut laid = LaidOutRegion { draw: DrawList::default(), hits: HitList::default(), content_height_points: 0.0 };
    let mut y = rail.column.y + TAB_GAP_POINTS;

    for tab in tabs {
        let length = tab_length_points(&tab.title, rail.theme, atlas);
        let rect = PointRect::new(rail.column.x, y, rail.column.width, length);
        let row = tab_button_row(&TabButton {
            operation: tab.operation.clone(),
            title: &tab.title,
            label: &tab.title,
            icon: None,
            look: look.pressed(tab.active),
            enabled: tab.enabled,
            matched: true,
        });

        let paint = RowPaint { states: rail.states, theme: rail.theme, atlas: &mut *atlas };
        let painted = values.painted(&row, rect, LeafNeighbours::default(), paint);

        laid.draw.items.extend(painted.draw.items);
        laid.hits.targets.extend(painted.hits.targets);
        y += length + TAB_GAP_POINTS;
    }

    laid.content_height_points = y - rail.column.y;

    laid
}
