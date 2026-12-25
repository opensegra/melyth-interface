use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

const STYLE_UNIT_POINTS: f32 = 20.0;
const BASIS_RADIUS_FACTOR: f32 = 0.2;
const SOCKET_SIZE_FACTOR: f32 = 0.25;
const TITLE_INSET_FACTOR: f32 = 1.2;
const HEADER_ICON_FACTOR: f32 = 0.8;
const ICON_RUN_INSET_FACTOR: f32 = 0.35;
const COLLAPSED_CHEVRON_FACTOR: f32 = 0.1;
const MULTI_INPUT_GAP_FACTOR: f32 = 0.25;
const GRID_UNIT_POINTS: f32 = 20.0;
const CHEVRON_INSET_DIVISOR: f32 = 3.0;
const PREVIEW_RADIUS_SHARE: f32 = 0.5;

pub const FILL_PADDING_VIEW_UNITS: f32 = 0.5;
pub const PREVIEW_OUTLINE_VIEW_UNITS: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeMetrics {
    unit_points: f32,
}

impl NodeMetrics {
    pub fn of_widget_unit(unit_points: f32) -> Self {
        Self { unit_points: unit_points.max(1.0) }
    }

    pub fn of_theme(theme: &InterfaceTheme) -> Self {
        Self::of_widget_unit(theme.widget_unit_points)
    }

    pub fn unit_points(self) -> f32 {
        self.unit_points
    }

    pub fn pixel_points(self) -> f32 {
        self.unit_points / STYLE_UNIT_POINTS
    }

    pub fn corner_radius_points(self) -> f32 {
        BASIS_RADIUS_FACTOR * self.unit_points
    }

    pub fn preview_corner_radius_points(self) -> f32 {
        self.corner_radius_points() * PREVIEW_RADIUS_SHARE
    }

    pub fn row_height_points(self) -> f32 {
        self.unit_points
    }

    pub fn socket_radius_points(self) -> f32 {
        SOCKET_SIZE_FACTOR * self.unit_points
    }

    pub fn title_inset_points(self) -> f32 {
        TITLE_INSET_FACTOR * self.unit_points
    }

    pub fn chevron_inset_points(self) -> f32 {
        self.title_inset_points() / CHEVRON_INSET_DIVISOR
    }

    pub fn header_icon_points(self) -> f32 {
        HEADER_ICON_FACTOR * self.unit_points
    }

    pub fn icon_run_inset_points(self) -> f32 {
        ICON_RUN_INSET_FACTOR * self.unit_points
    }

    pub fn collapsed_chevron_offset_points(self) -> f32 {
        COLLAPSED_CHEVRON_FACTOR * self.unit_points
    }

    pub fn collapsed_title_margin_points(self) -> f32 {
        2.0 * self.unit_points
    }

    pub fn multi_input_gap_points(self) -> f32 {
        MULTI_INPUT_GAP_FACTOR * self.unit_points
    }

    pub fn grid_step_points(self) -> f32 {
        GRID_UNIT_POINTS * reference_scale_roots().ui_scale_factor
    }
}
