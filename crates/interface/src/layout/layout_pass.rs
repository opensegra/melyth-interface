use std::collections::HashMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind, WidgetStates};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, FilledPolygon, IconMark, LineSegment, MenuChevron, RoundBox, RoundedCorners, TextRun,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::layout::interface_metrics::InterfaceMetrics;
use crate::layout::layout_colours::TRANSPARENT;
use crate::layout::panel_reordering::PanelReordering;
use crate::panels::row_look::RowLook;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

static MISSING_VALUE: ShownValue = ShownValue::Missing;

pub struct BoxPaint {
    pub rect: PointRect,
    pub radius: f32,
    pub corners: RoundedCorners,
    pub fill_top: Rgba,
    pub fill_bottom: Rgba,
    pub outline: Rgba,
    pub emboss: Option<Rgba>,
}

pub struct HitSpec<'spec> {
    pub rect: PointRect,
    pub widget: WidgetId,
    pub kind: WidgetKind,
    pub control_id: &'spec str,
    pub tooltip: &'spec str,
    pub action: HitAction,
    pub enabled: bool,
}

pub struct LayoutPass<'frame> {
    pub values: &'frame HashMap<String, ShownValue>,
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
    pub atlas: &'frame mut TextMeasure,
    pub metrics: InterfaceMetrics,
    pub property_split: bool,
    pub scroll_y_points: f32,
    pub visible_height_points: f32,
    pub text_ascent_points: f32,
    pub text_descent_points: f32,
    pub draw: DrawList,
    pub hits: HitList,
    pub scratch_text: String,
    pub tooltip_override: Option<String>,
    pub inactive: bool,
    pub pulldown: bool,
    pub reordering: PanelReordering,
    pub recorded: Option<Vec<crate::layout::recorded_leaf::RecordedLeaf>>,
    pub presented: RowLook,
    pub heading: Option<String>,
}

impl<'frame> LayoutPass<'frame> {
    pub fn shown_value_of(&self, path: &str) -> &'frame ShownValue {
        let values = self.values;

        values.get(path).unwrap_or(&MISSING_VALUE)
    }

    pub fn is_hidden(&self, content_rect: PointRect) -> bool {
        content_rect.max_y() < self.scroll_y_points
            || content_rect.y > self.scroll_y_points + self.visible_height_points
    }

    pub fn region_rect(&self, content_rect: PointRect) -> PointRect {
        PointRect::new(content_rect.x, content_rect.y - self.scroll_y_points, content_rect.width, content_rect.height)
    }

    pub fn push_round_box(&mut self, paint: BoxPaint) {
        if paint.rect.width <= 0.0 || paint.rect.height <= 0.0 {
            return;
        }

        let rect = self.region_rect(paint.rect);

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points: paint.radius,
            corners: paint.corners,
            fill_top: paint.fill_top,
            fill_bottom: paint.fill_bottom,
            outline: paint.outline,
            emboss: paint.emboss,
        }));
    }

    pub fn push_flat_box(&mut self, rect: PointRect, radius: f32, corners: RoundedCorners, fill: Rgba) {
        self.push_round_box(BoxPaint {
            rect,
            radius,
            corners,
            fill_top: fill,
            fill_bottom: fill,
            outline: TRANSPARENT,
            emboss: None,
        });
    }

    pub fn push_menu_chevron(&mut self, chevron: MenuChevron) {
        let scrolled = RegionPoint { x: 0.0, y: -self.scroll_y_points };

        self.draw.push(DrawItem::MenuChevron(chevron).moved_by(scrolled));
    }

    pub fn push_polygon(&mut self, polygon: FilledPolygon) {
        let scrolled = RegionPoint { x: 0.0, y: -self.scroll_y_points };

        self.draw.push(DrawItem::Polygon(polygon).moved_by(scrolled));
    }

    pub fn push_clip(&mut self, content_rect: PointRect) {
        let rect = self.region_rect(content_rect);

        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn push_tool_icon(&mut self, content_rect: PointRect, icon: &str, tint: Rgba, is_idle_tool: bool) {
        let rect = self.region_rect(content_rect);

        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool }));
    }

    pub fn push_icon(&mut self, content_rect: PointRect, icon: &str, tint: Rgba) {
        let rect = self.region_rect(content_rect);

        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_vertical_line(&mut self, x: f32, top: f32, bottom: f32, width_points: f32, colour: Rgba) {
        let from = RegionPoint { x, y: top - self.scroll_y_points };
        let to = RegionPoint { x, y: bottom - self.scroll_y_points };

        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn baseline_in(&self, content_rect: PointRect) -> f32 {
        let text_height = self.text_ascent_points - self.text_descent_points;
        let offset = (0.5 * (content_rect.height - text_height)).ceil().max(0.0);

        content_rect.max_y() - offset
    }

    pub fn push_text(&mut self, text: &str, content_rect: PointRect, alignment: TextAlignment, colour: Rgba) {
        if text.is_empty() || content_rect.width <= 0.0 {
            return;
        }

        let size_points = self.metrics.text_size;
        let fitted = self.atlas.fitted_text(text, size_points, content_rect.width);
        if fitted.is_empty() {
            return;
        }

        let text_width =
            if alignment == TextAlignment::Left { 0.0 } else { self.atlas.measure_width_points(&fitted, size_points) };
        let x = match alignment {
            TextAlignment::Left => content_rect.x,
            TextAlignment::Center => content_rect.x + (0.5 * (content_rect.width - text_width)).floor().max(0.0),
            TextAlignment::Right => content_rect.x + (content_rect.width - text_width).max(0.0),
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(content_rect) - self.scroll_y_points };

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: fitted,
            size_points,
            colour,
            clip: None,
            style: self.atlas.worn_style(),
        }));
    }

    pub fn push_clipped_text(&mut self, text: &str, origin_x: f32, content_rect: PointRect, colour: Rgba) {
        let baseline_origin = RegionPoint { x: origin_x, y: self.baseline_in(content_rect) - self.scroll_y_points };
        let clip = Some(self.region_rect(content_rect));

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: text.to_owned(),
            size_points: self.metrics.text_size,
            colour,
            clip,
            style: self.atlas.worn_style(),
        }));
    }

    pub fn push_hit(&mut self, spec: HitSpec<'_>) {
        let rect = self.region_rect(spec.rect);
        let tooltip = match &self.tooltip_override {
            Some(text) => Some(text.clone()),
            None if spec.tooltip.is_empty() => None,
            None => Some(spec.tooltip.to_owned()),
        };

        self.hits.targets.push(HitTarget {
            rect,
            widget: spec.widget,
            kind: spec.kind,
            control_id: spec.control_id.to_owned(),
            tooltip,
            action: spec.action,
            enabled: spec.enabled,
            ..HitTarget::default()
        });
    }

    pub fn is_hovered(&self, widget: WidgetId) -> bool {
        self.states.hovered == Some(widget)
    }

    pub fn is_pressed(&self, widget: WidgetId) -> bool {
        self.states.pressed == Some(widget) || self.states.dragging == Some(widget)
    }

    pub fn is_dragging(&self, widget: WidgetId) -> bool {
        self.states.dragging == Some(widget)
    }

    pub fn is_editing(&self, widget: WidgetId) -> bool {
        self.states.editing.widget == Some(widget)
    }
}
