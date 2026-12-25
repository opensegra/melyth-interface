use std::collections::HashMap;

use crate::hit_path::hit_list::WidgetStates;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::tree::kept_region::RegionInputs;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};

const EMBEDDED_PANEL_ID: &str = "IMAGE_PT_embedded";

pub struct EmbeddedRows<'rows> {
    pub nodes: Vec<PanelRow>,
    pub values: HashMap<String, ShownValue>,
    pub states: &'rows WidgetStates,
}

pub struct EmbeddedRegion<'region> {
    pub layout: &'region RegionLayout,
    pub values: &'region HashMap<String, ShownValue>,
    pub states: &'region WidgetStates,
}

pub fn lay_out_embedded(
    painter: &mut ImageEditorPainter<'_>,
    kept_key: &str,
    rows: EmbeddedRows<'_>,
    width_points: f32,
    height_points: f32,
) -> LaidOutRegion {
    let layout = RegionLayout {
        panels: vec![PanelLayout {
            id: EMBEDDED_PANEL_ID.to_owned(),
            title: String::new(),
            closed: false,
            hides_header: true,
            header: Vec::new(),
            body: rows.nodes,
            children: Vec::new(),
        }]
        .into(),
        property_split: true,
    };
    let region = EmbeddedRegion { layout: &layout, values: &rows.values, states: rows.states };

    lay_out_embedded_region(painter, kept_key, region, width_points, height_points)
}

pub fn lay_out_embedded_region(
    painter: &mut ImageEditorPainter<'_>,
    kept_key: &str,
    region: EmbeddedRegion<'_>,
    width_points: f32,
    height_points: f32,
) -> LaidOutRegion {
    let view = RegionView { width_points, height_points, scroll_y_points: 0.0 };
    let inputs = RegionInputs {
        layout: region.layout,
        values: region.values,
        states: region.states,
        theme: painter.theme,
        view: &view,
        reordering: PanelReordering::Fixed,
    };

    painter.embedded.entry(kept_key.to_owned()).or_default().laid_out(inputs, painter.atlas).clone()
}

pub fn push_laid_out(painter: &mut ImageEditorPainter<'_>, laid: &LaidOutRegion, rect: PointRect) {
    let offset = RegionPoint { x: rect.x, y: rect.y };

    painter.push_clip(rect);
    painter.draw.items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(offset)));
    painter.pop_clip();

    for target in &laid.hits.targets {
        let mut moved = target.clone();

        moved.rect =
            PointRect::new(target.rect.x + rect.x, target.rect.y + rect.y, target.rect.width, target.rect.height);
        painter.push_hit(moved);
    }
}
