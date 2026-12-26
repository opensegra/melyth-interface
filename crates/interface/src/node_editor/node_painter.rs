use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetId, WidgetStates};
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowOutput, RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::node_editor::node_editor_colours::TRANSPARENT;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub struct NodePainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    pub draw_canvas: PointRect,
    shown_values: ShownRowValues,
}

impl<'frame> NodePainter<'frame> {
    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        states: &'frame WidgetStates,
    ) -> Self {
        Self {
            draw,
            hits,
            atlas,
            theme,
            states,
            draw_canvas: PointRect::default(),
            shown_values: ShownRowValues::default(),
        }
    }

    pub fn show_value(&mut self, path: &str, shown: ShownValue) {
        self.shown_values.show(path, shown);
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, zoom: f32) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let paint = RowPaint { states: self.states, theme: self.theme, atlas: &mut *self.atlas };

        self.shown_values.paint_zoomed_into(
            row,
            rect,
            LeafNeighbours::default(),
            paint,
            zoom,
            RowOutput { draw: &mut *self.draw, hits: &mut *self.hits },
        );
    }

    pub fn is_hovered(&self, widget: WidgetId) -> bool {
        self.states.hovered == Some(widget)
    }

    pub fn is_pressed(&self, widget: WidgetId) -> bool {
        self.states.pressed == Some(widget)
    }

    pub fn is_editing(&self, widget: WidgetId) -> bool {
        self.states.editing.widget == Some(widget)
    }

    pub fn push_hit(&mut self, target: HitTarget) {
        self.hits.targets.push(target);
    }

    pub fn push_flat_box(&mut self, rect: PointRect, fill: Rgba) {
        self.push_rounded(rect, 0.0, fill, TRANSPARENT);
    }

    pub fn push_rounded(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points,
            corners: if radius_points > 0.0 { RoundedCorners::ALL } else { RoundedCorners::NONE },
            fill_top: fill,
            fill_bottom: fill,
            outline,
            emboss: None,
        }));
    }

    pub fn push_round_box(&mut self, round_box: RoundBox) {
        if round_box.rect.width <= 0.0 || round_box.rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(round_box));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_clip(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn measure(&mut self, text: &str, size_points: f32) -> f32 {
        self.atlas.measure_width_points(text, size_points)
    }

    pub fn baseline_in(&self, rect: PointRect, size_points: f32) -> f32 {
        let metrics = self.atlas.line_metrics(size_points);
        let text_height = metrics.ascent_points - metrics.descent_points;
        let offset = (0.5 * (rect.height - text_height)).ceil().max(0.0);

        rect.max_y() - offset
    }

    pub fn push_text_at(&mut self, text: String, baseline_origin: RegionPoint, size_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));
    }

    pub fn push_text(
        &mut self,
        text: &str,
        rect: PointRect,
        size_points: f32,
        alignment: TextAlignment,
        colour: Rgba,
    ) -> f32 {
        if text.is_empty() || rect.width <= 0.0 || size_points <= 0.0 {
            return 0.0;
        }

        let fitted = self.atlas.fitted_text(text, size_points, rect.width);
        if fitted.is_empty() {
            return 0.0;
        }

        let text_width = self.measure(&fitted, size_points);
        let x = match alignment {
            TextAlignment::Left => rect.x,
            TextAlignment::Center => rect.x + (0.5 * (rect.width - text_width)).floor().max(0.0),
            TextAlignment::Right => rect.x + (rect.width - text_width).max(0.0),
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(rect, size_points) };

        self.push_text_at(fitted, baseline_origin, size_points, colour);

        text_width
    }
}
