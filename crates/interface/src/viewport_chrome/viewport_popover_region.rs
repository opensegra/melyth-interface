use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;

use crate::panels::panel_row::RegionLayout;
use crate::viewport_chrome::last_operation_layout::last_operation_values;
use crate::viewport_chrome::panel_surface::{PanelSurface, SurfacePlacement};
use crate::viewport_chrome::popover_transform::expanded_transform_values;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_popup_kind::ViewportPopup;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;

pub const POPOVER_MAXIMUM_HEIGHT_POINTS: f32 = 600.0;

const BLOCK_MARGIN_UNIT_FACTOR: f32 = 0.5;

pub fn shown_values_of(snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    expanded_transform_values(&snapshot.panels.values)
}

fn values_of(popup: ViewportPopup, snapshot: &ViewportChromeSnapshot) -> HashMap<String, ShownValue> {
    match popup {
        ViewportPopup::LastOperation => last_operation_values(snapshot),
        _ => shown_values_of(snapshot),
    }
}

pub struct ViewportPopoverRegion {
    popup: ViewportPopup,
    snapshot: ViewportChromeSnapshot,
    layout: RegionLayout,
    values: HashMap<String, ShownValue>,
    surface: PanelSurface,
    laid_out: Option<LaidOutRegion>,
    view: RegionView,
    theme: DrawnTheme,
    painted: bool,
}

impl ViewportPopoverRegion {
    pub fn new(popup: ViewportPopup) -> Self {
        let snapshot = ViewportChromeSnapshot::default();

        Self {
            popup,
            layout: popup.layout_of(&snapshot),
            values: values_of(popup, &snapshot),
            snapshot,
            surface: PanelSurface::new(),
            laid_out: None,
            view: RegionView::default(),
            theme: default_theme(),
            painted: false,
        }
    }

    pub fn popup(&self) -> ViewportPopup {
        self.popup
    }

    pub fn layout(&self) -> &RegionLayout {
        &self.layout
    }

    pub fn snapshot(&self) -> &ViewportChromeSnapshot {
        &self.snapshot
    }

    pub fn adopt(&mut self, snapshot: ViewportChromeSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.layout = self.popup.layout_of(&snapshot);
        self.values = values_of(self.popup, &snapshot);
        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn width_points(&self) -> f32 {
        reference_scale_roots().popover_width_points(self.popup.width_units(), self.theme.text_size_points)
    }

    fn block_margin_points(&self) -> f32 {
        self.theme.widget_unit_points * BLOCK_MARGIN_UNIT_FACTOR
    }

    pub fn preferred_size(&self, atlas: &mut TextMeasure) -> (f32, f32) {
        let margin = self.block_margin_points();
        let block_width = self.width_points();
        let block_height = self.surface.measure_height_at(&self.layout, block_width, &self.theme, atlas);

        (block_width + 2.0 * margin, (block_height + 2.0 * margin).min(POPOVER_MAXIMUM_HEIGHT_POINTS))
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if *view != self.view {
            self.view = *view;
            self.forget_layout();
        }
        if self.laid_out.is_none() {
            let rect = PointRect::new(0.0, 0.0, view.width_points, view.height_points);
            let block = rect.inset(self.block_margin_points());
            let mut draw = DrawList { background: None, items: Vec::new() };

            draw.push(DrawItem::RoundBox(RoundBox {
                rect,
                radius_points: self.theme.menu.roundness * self.theme.widget_unit_points,
                corners: RoundedCorners::ALL,
                fill_top: self.theme.menu.inner,
                fill_bottom: self.theme.menu.inner,
                outline: self.theme.menu.outline,
                emboss: None,
            }));
            self.surface.lay_out_into(
                SurfacePlacement { layout: &self.layout, values: &self.values, theme: &self.theme, rect: block },
                atlas,
                &mut draw,
            );
            self.laid_out = Some(LaidOutRegion {
                draw,
                hits: self.surface.hits().clone(),
                content_height_points: self.surface.content_height_points() + 2.0 * self.block_margin_points(),
            });
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let RegionEvent::Resized { width_points, height_points, .. } = event {
            self.view.width_points = *width_points;
            self.view.height_points = *height_points;
            self.forget_layout();
        }

        let reply = self.surface.respond(event);

        if reply.redraw {
            self.forget_layout();
        }

        reply
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.surface.states().hovered?;

        self.surface.hits().targets.iter().find(|target| target.widget == hovered)?.tooltip.as_deref()
    }

    fn forget_layout(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_s_block_margin_unit_factor_is_drawn() {
        assert_eq!(BLOCK_MARGIN_UNIT_FACTOR, 0.5, "interface_region_popover.cc:143 (U.widget_unit / 2)");
    }
}
