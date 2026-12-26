use crate::hit_path::hit_list::WidgetStates;
use crate::layout::category_tabs::{CategoryRail, CategoryTab, TabSide, lay_out_category_tabs};
use crate::layout::header_side::HeaderSide;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::panels::row_look::RowLook;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::kept_l16_strip::KeptL16Strip;
use crate::viewport_chrome::kept_tool_column::KeptToolColumn;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::PointRect;

use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::tool_backdrop;
use crate::viewport_chrome::chrome_header_rows::KeptChromeHeader;
use crate::viewport_chrome::last_operation_layout::{last_operation_layout, last_operation_values};
use crate::viewport_chrome::panel_surface::{PanelSurface, SurfacePlacement};
use crate::viewport_chrome::sidebar_panels::sidebar_layout;
use crate::viewport_chrome::sidebar_tab::SidebarTab;
use crate::viewport_chrome::suggested_steps::SuggestedSteps;
use crate::viewport_chrome::suggestion_strip::SuggestionStrip;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popover_region::shown_values_of;

pub const SIDEBAR_REGION_WIDTH_POINTS: f32 = 280.0;
pub const TOOLBAR_REGION_WIDTH_POINTS: f32 = 56.0;
pub const SIDEBAR_REGION_NAME: &str = "UI";
pub const SIDEBAR_TAB_WIDTH_POINTS: f32 = 20.0;
pub const SIDEBAR_WIDTH_POINTS: f32 = SIDEBAR_REGION_WIDTH_POINTS - SIDEBAR_TAB_WIDTH_POINTS;
const REDO_WIDTH_POINTS: f32 = 260.0;
const REDO_MARGIN_POINTS: f32 = 10.0;
const REDO_MAXIMUM_HEIGHT_POINTS: f32 = 420.0;
pub const SIDEBAR_OPENER_POINTS: f32 = 16.0;
const SIDEBAR_OPENER_ICON: &str = "LEFTARROW";
const SIDEBAR_OPENER_TOOLTIP: &str = "Sidebar (N)";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromeRegionsShown {
    pub tool_header: bool,
    pub toolbar_width_points: Option<f32>,
    pub sidebar_width_points: Option<f32>,
    pub header_side: HeaderSide,
}

impl Default for ChromeRegionsShown {
    fn default() -> Self {
        Self {
            tool_header: true,
            toolbar_width_points: Some(TOOLBAR_REGION_WIDTH_POINTS),
            sidebar_width_points: None,
            header_side: HeaderSide::Top,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChromePanels {
    pub regions: ChromeRegionsShown,
    pub sidebar_tab: SidebarTab,
    pub shows_gltf_variants: bool,
    pub sidebar: PanelSurface,
    pub last_operation: PanelSurface,
    pub tool_fields: PanelSurface,
    pub shows_last_operation: bool,
    pub suggestions: SuggestionStrip,
    pub header: KeptChromeHeader,
    pub tool_settings: KeptChromeHeader,
    pub tool_column: KeptToolColumn,
    pub l16_strip: KeptL16Strip,
}

impl Default for ChromePanels {
    fn default() -> Self {
        Self {
            regions: ChromeRegionsShown::default(),
            sidebar_tab: SidebarTab::default(),
            shows_gltf_variants: false,
            sidebar: PanelSurface::reordered_by_grip(),
            last_operation: PanelSurface::new(),
            tool_fields: PanelSurface::new(),
            shows_last_operation: false,
            suggestions: SuggestionStrip::default(),
            header: KeptChromeHeader::default(),
            tool_settings: KeptChromeHeader::default(),
            tool_column: KeptToolColumn::default(),
            l16_strip: KeptL16Strip::default(),
        }
    }
}

impl ChromePanels {
    pub fn dismiss_suggestions(&mut self, suggested: &SuggestedSteps) -> bool {
        self.suggestions.dismiss(suggested)
    }

    pub fn surfaces_mut(&mut self) -> [&mut PanelSurface; 3] {
        [&mut self.tool_fields, &mut self.sidebar, &mut self.last_operation]
    }

    pub const TOOL_FIELDS_SURFACE: usize = 0;
    pub const LAST_OPERATION_SURFACE: usize = 2;

    pub fn hovered_tooltip(&self) -> Option<&str> {
        [&self.tool_fields, &self.sidebar, &self.last_operation].into_iter().find_map(|surface| {
            let hovered = surface.states().hovered?;

            surface.hits().targets.iter().find(|target| target.widget == hovered)?.tooltip.as_deref()
        })
    }

    pub fn sidebar_shown(&self) -> bool {
        self.regions.sidebar_width_points.is_some()
    }

    pub fn shown_tabs(&self) -> Vec<SidebarTab> {
        SidebarTab::shown_tabs(self.shows_gltf_variants)
    }

    pub fn show_sidebar_tab(&mut self, tab: SidebarTab) {
        self.sidebar_tab = tab;
    }
}

fn push_sidebar_tabs(canvas: &mut ChromeCanvas<'_>, panels: &ChromePanels, column: PointRect) {
    let tabs: Vec<CategoryTab> = panels
        .shown_tabs()
        .into_iter()
        .map(|tab| CategoryTab {
            title: tab.title().to_owned(),
            operation: ChromeCommand::ShowSidebarTab { tab }.into(),
            active: tab == panels.sidebar_tab,
            enabled: true,
        })
        .collect();
    let states =
        WidgetStates { hovered: canvas.states.hovered, pressed: canvas.states.pressed, ..WidgetStates::default() };
    let rail = CategoryRail { column, side: TabSide::RightOfRegion, states: &states, theme: canvas.theme };

    canvas.push_fill(column, 0.0, RoundedCorners::NONE, tool_backdrop());

    let laid = lay_out_category_tabs(&tabs, &rail, canvas.atlas);

    canvas.draw.items.extend(laid.draw.items);
    canvas.hits.targets.extend(laid.hits.targets);
}

fn push_sidebar_opener(canvas: &mut ChromeCanvas<'_>, right: f32, top: f32) {
    let rect = PointRect::new(right - SIDEBAR_OPENER_POINTS, top + 2.0, SIDEBAR_OPENER_POINTS, SIDEBAR_OPENER_POINTS);

    let opener = ChromeButton::new(ChromeCommand::ToggleSidebar.into(), "", Some(SIDEBAR_OPENER_ICON))
        .told(SIDEBAR_OPENER_TOOLTIP)
        .looking(RowLook::PLAIN.flat());

    canvas.place_button(opener, rect, LeafNeighbours::default());
}

pub fn lay_out_sidebar(
    canvas: &mut ChromeCanvas<'_>,
    panels: &mut ChromePanels,
    snapshot: &ViewportChromeSnapshot,
    area: PointRect,
) -> f32 {
    let Some(region_width) = panels.regions.sidebar_width_points.filter(|width| *width <= area.width) else {
        panels.sidebar.hide();
        if area.width > SIDEBAR_OPENER_POINTS {
            push_sidebar_opener(canvas, area.max_x(), area.y);
        }

        return area.max_x();
    };

    let tab_width = SIDEBAR_TAB_WIDTH_POINTS.min(region_width);
    let tabs = PointRect::new(area.max_x() - tab_width, area.y, tab_width, area.height);
    let body_width = region_width - tab_width;
    let body = PointRect::new(tabs.x - body_width, area.y, body_width, area.height);
    let layout = panels.sidebar.ordered_panels(&sidebar_layout(panels.sidebar_tab, snapshot));
    let values = shown_values_of(snapshot);

    canvas.push_fill(body, 0.0, RoundedCorners::NONE, tool_backdrop());
    panels.sidebar.adopt_standings(&snapshot.panels.standings);
    panels.sidebar.lay_out_into(
        SurfacePlacement { layout: &layout, values: &values, theme: canvas.theme, rect: body },
        canvas.atlas,
        &mut canvas.draw,
    );
    push_sidebar_tabs(canvas, panels, tabs);

    body.x
}

pub fn lay_out_last_operation(
    canvas: &mut ChromeCanvas<'_>,
    panels: &mut ChromePanels,
    snapshot: &ViewportChromeSnapshot,
    area: PointRect,
) {
    if snapshot.panels.last_operation.is_none() {
        panels.last_operation.hide();
        panels.shows_last_operation = false;

        return;
    }

    let width = REDO_WIDTH_POINTS.min(area.width - 2.0 * REDO_MARGIN_POINTS);
    if width <= 0.0 {
        panels.last_operation.hide();
        panels.shows_last_operation = false;

        return;
    }

    let values = last_operation_values(snapshot);
    let Some(layout) = last_operation_layout(snapshot, &values) else {
        panels.last_operation.hide();
        panels.shows_last_operation = false;

        return;
    };

    let height = panels
        .last_operation
        .measure_height_at(&layout, width, canvas.theme, canvas.atlas)
        .min(REDO_MAXIMUM_HEIGHT_POINTS);
    let rect = PointRect::new(area.x + REDO_MARGIN_POINTS, area.max_y() - REDO_MARGIN_POINTS - height, width, height);

    panels.last_operation.lay_out_into(
        SurfacePlacement { layout: &layout, values: &values, theme: canvas.theme, rect },
        canvas.atlas,
        &mut canvas.draw,
    );
    panels.shows_last_operation = true;
}
