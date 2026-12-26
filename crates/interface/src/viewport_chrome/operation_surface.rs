use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::viewport_chrome::last_operation_layout::{last_operation_layout, last_operation_values};
use crate::viewport_chrome::panel_surface::{PanelSurface, SurfacePlacement};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;

const REDO_WIDTH_POINTS: f32 = 260.0;
const REDO_MARGIN_POINTS: f32 = 10.0;
const REDO_MAXIMUM_HEIGHT_POINTS: f32 = 420.0;

pub struct OperationSurfacePlace<'pass> {
    pub snapshot: &'pass ViewportChromeSnapshot,
    pub area: PointRect,
    pub theme: &'pass InterfaceTheme,
}

pub fn lay_out_operation_surface(
    surface: &mut PanelSurface,
    place: &OperationSurfacePlace<'_>,
    atlas: &mut TextMeasure,
    draw: &mut DrawList,
) -> bool {
    let OperationSurfacePlace { snapshot, area, theme } = *place;
    let width = REDO_WIDTH_POINTS.min(area.width - 2.0 * REDO_MARGIN_POINTS);
    let values = last_operation_values(snapshot);
    let layout = last_operation_layout(snapshot, &values).filter(|_| width > 0.0);

    let Some(layout) = layout else {
        surface.hide();

        return false;
    };

    let height = surface.measure_height_at(&layout, width, theme, atlas).min(REDO_MAXIMUM_HEIGHT_POINTS);
    let rect = PointRect::new(area.x + REDO_MARGIN_POINTS, area.max_y() - REDO_MARGIN_POINTS - height, width, height);

    surface.lay_out_into(SurfacePlacement { layout: &layout, values: &values, theme, rect }, atlas, draw);

    true
}
