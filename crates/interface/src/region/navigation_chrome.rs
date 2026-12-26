use crate::components::tab_button::{TabButton, tab_button_row};
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetStates;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::layout::widget_identity::widget_id_of;
use crate::operations::properties_tab_id::tab_control_id;
use crate::panels::panel_row::PanelRow;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::header_side::HeaderSide;
use crate::region::properties_header::HEADER_HEIGHT_POINTS;
use crate::region::properties_navigation::{NavigationTab, PropertiesNavigation};

const TAB_SCALE: f32 = 1.4;
const RAIL_TOP_UNITS: f32 = 0.4;
const TAB_GAP_UNITS: f32 = 0.0;
const GROUP_GAP_UNITS: f32 = 0.3;
const TAB_ICON_UNITS: f32 = 0.8;

const fn hex_colour(packed: u32) -> Rgba {
    Rgba::new(
        ((packed >> 24) & 0xff) as f32 / 255.0,
        ((packed >> 16) & 0xff) as f32 / 255.0,
        ((packed >> 8) & 0xff) as f32 / 255.0,
        (packed & 0xff) as f32 / 255.0,
    )
}

const RAIL_EDGE: Rgba = hex_colour(0x1616_16ff);

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EditorFrames {
    pub header: PointRect,
    pub rail: PointRect,
    pub context_row: PointRect,
    pub content: PointRect,
}

impl EditorFrames {
    pub fn of(
        navigation: Option<&PropertiesNavigation>,
        side: HeaderSide,
        width_points: f32,
        height_points: f32,
    ) -> Self {
        let Some(navigation) = navigation else {
            return Self { content: PointRect::new(0.0, 0.0, width_points, height_points), ..Self::default() };
        };

        let whole = PointRect::new(0.0, 0.0, width_points, height_points);
        let (header, body) = side.split(whole, HEADER_HEIGHT_POINTS);
        let rail_width = navigation.rail_width_points.clamp(0.0, width_points);
        let rail_x = if navigation.rail_on_right { width_points - rail_width } else { 0.0 };
        let content_x = if navigation.rail_on_right { 0.0 } else { rail_width };
        let content_width = (width_points - rail_width).max(0.0);
        let context_height = navigation.context_height_points.clamp(0.0, body.height);

        Self {
            header,
            rail: PointRect::new(rail_x, body.y, rail_width, body.height),
            context_row: PointRect::new(content_x, body.y, content_width, context_height),
            content: PointRect::new(
                content_x,
                body.y + context_height,
                content_width,
                (body.height - context_height).max(0.0),
            ),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RailMetrics {
    pub tab_side_points: f32,
    pub tab_gap_points: f32,
    pub group_gap_points: f32,
    pub rail_top_points: f32,
    pub icon_side_points: f32,
}

impl RailMetrics {
    pub fn of_widget_unit(widget_unit_points: f32) -> Self {
        let unit = widget_unit_points.max(1.0);

        Self {
            tab_side_points: TAB_SCALE * unit,
            tab_gap_points: TAB_GAP_UNITS * unit,
            group_gap_points: GROUP_GAP_UNITS * unit,
            rail_top_points: RAIL_TOP_UNITS * unit,
            icon_side_points: TAB_ICON_UNITS * unit,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RailSlot {
    pub tab_id: String,
    pub rect: PointRect,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RailPlacement {
    pub slots: Vec<RailSlot>,
    pub icon_side_points: f32,
}

impl RailPlacement {
    pub fn of(navigation: &PropertiesNavigation, rail: PointRect, widget_unit_points: f32) -> Self {
        let metrics = RailMetrics::of_widget_unit(widget_unit_points);
        let mut placement = Self { icon_side_points: metrics.icon_side_points, ..Self::default() };
        if rail.width <= 0.0 {
            return placement;
        }

        let tab_width = metrics.tab_side_points.min(rail.width);
        let tab_x = rail.x + (rail.width - tab_width) / 2.0;
        let mut y = rail.y + metrics.rail_top_points;

        for (index, group) in navigation.groups.iter().enumerate() {
            if index > 0 {
                y += metrics.group_gap_points;
            }

            for tab in group {
                placement.slots.push(RailSlot {
                    tab_id: tab.id.clone(),
                    rect: PointRect::new(tab_x, y, tab_width, metrics.tab_side_points),
                });
                y += metrics.tab_side_points + metrics.tab_gap_points;
            }
        }

        placement
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RailShown<'shown> {
    pub shown_tab: &'shown str,
    pub hovered_tab: Option<&'shown str>,
    pub unmatched_tabs: &'shown [String],
    pub widget_unit_points: f32,
}

pub fn lay_out_rail(
    navigation: &PropertiesNavigation,
    placement: &RailPlacement,
    rail: PointRect,
    shown: RailShown<'_>,
    atlas: &mut TextMeasure,
) -> LaidOutRegion {
    let mut laid = LaidOutRegion::default();
    if rail.width <= 0.0 {
        return laid;
    }

    let theme = default_theme();
    let states = WidgetStates {
        hovered: shown.hovered_tab.map(|tab| widget_id_of(&tab_control_id(tab))),
        ..WidgetStates::default()
    };
    let values = ShownRowValues::default();
    let edge_x = if rail.x > 0.0 { rail.x } else { rail.max_x() - 0.5 };

    laid.draw.push(DrawItem::RoundBox(flat_box(rail, theme.sidebar_tab_back)));
    laid.draw.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: edge_x, y: rail.y },
        to: RegionPoint { x: edge_x, y: rail.max_y() },
        width_points: 1.0,
        colour: RAIL_EDGE,
    }));

    let slots: Vec<(&RailSlot, &NavigationTab)> = placement.slots.iter().zip(navigation.tabs()).collect();

    for (index, (slot, tab)) in slots.iter().enumerate() {
        let touches = |other: Option<&(&RailSlot, &NavigationTab)>| {
            other.is_some_and(|(neighbour, _)| {
                (neighbour.rect.max_y() - slot.rect.y).abs() < 0.5 || (slot.rect.max_y() - neighbour.rect.y).abs() < 0.5
            })
        };
        let neighbours = LeafNeighbours {
            above: index > 0 && touches(slots.get(index - 1)),
            below: touches(slots.get(index + 1)),
            ..LeafNeighbours::default()
        };
        let paint = RowPaint { states: &states, theme: &theme, atlas: &mut *atlas };
        let painted = values.painted(&rail_tab_row(tab, &shown), slot.rect, neighbours, paint);

        laid.draw.items.extend(painted.draw.items);
        laid.hits.targets.extend(painted.hits.targets);
    }

    laid
}

fn rail_tab_row(tab: &NavigationTab, shown: &RailShown<'_>) -> PanelRow {
    let look = RowLook::PLAIN.tab().typed_icon().flat().pressed(tab.id == shown.shown_tab);

    tab_button_row(&TabButton {
        operation: PressedOperation::PropertiesTab { tab: tab.tab },
        title: &tab.title,
        label: "",
        icon: Some(&tab.icon),
        look: if tab.dimmed { look.dimmed() } else { look },
        enabled: true,
        matched: !shown.unmatched_tabs.contains(&tab.id),
    })
}

fn flat_box(rect: PointRect, fill: Rgba) -> RoundBox {
    RoundBox {
        rect,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: fill,
        fill_bottom: fill,
        outline: fill,
        emboss: None,
    }
}
