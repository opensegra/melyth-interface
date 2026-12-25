use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_leaf::{LeafNeighbours, paint_layout_leaf, paint_layout_leaf_into};
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::panels::panel_row::PanelRow;
use melyth_interface_draw::draw_list::DrawList;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

#[derive(Clone, Debug, Default)]
pub struct ShownRowValues {
    values: HashMap<String, ShownValue>,
}

pub struct RowPaint<'frame> {
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
    pub atlas: &'frame mut TextMeasure,
}

pub struct RowOutput<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
}

impl ShownRowValues {
    pub fn show(&mut self, path: &str, shown: ShownValue) {
        match self.values.get_mut(path) {
            Some(held) => *held = shown,
            None => {
                self.values.insert(path.to_owned(), shown);
            }
        }
    }

    pub fn painted(
        &self,
        row: &PanelRow,
        rect: PointRect,
        neighbours: LeafNeighbours,
        paint: RowPaint<'_>,
    ) -> LaidOutRegion {
        self.painted_zoomed(row, rect, neighbours, paint, 1.0)
    }

    pub fn painted_zoomed(
        &self,
        row: &PanelRow,
        rect: PointRect,
        neighbours: LeafNeighbours,
        paint: RowPaint<'_>,
        zoom: f32,
    ) -> LaidOutRegion {
        let mut context = LeafPaintContext {
            values: &self.values,
            states: paint.states,
            theme: paint.theme,
            atlas: paint.atlas,
            property_split: false,
            zoom,
        };

        paint_layout_leaf(row, rect, neighbours, &mut context)
    }

    pub fn paint_zoomed_into(
        &self,
        row: &PanelRow,
        rect: PointRect,
        neighbours: LeafNeighbours,
        paint: RowPaint<'_>,
        zoom: f32,
        output: RowOutput<'_>,
    ) {
        let mut context = LeafPaintContext {
            values: &self.values,
            states: paint.states,
            theme: paint.theme,
            atlas: paint.atlas,
            property_split: false,
            zoom,
        };

        paint_layout_leaf_into(row, rect, neighbours, &mut context, output.draw, output.hits);
    }
}
