use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetId, WidgetStates};
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::region_frame::RegionType;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::tree::placed_tree::PlacedWidget;
use crate::tree::section_cuts::SectionCuts;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::data_browsers::browser_colours::TRANSPARENT;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub const ICON_SIDE_POINTS: f32 = 16.0;

pub struct RegionPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    text_ascent_points: f32,
    text_descent_points: f32,
    placed: Vec<PlacedWidget>,
    widget_draw_from: usize,
    shown_values: ShownRowValues,
}

pub fn icon_rect_in(rect: PointRect) -> PointRect {
    PointRect::new(
        (rect.x + 0.5 * (rect.width - ICON_SIDE_POINTS)).floor(),
        (rect.y + 0.5 * (rect.height - ICON_SIDE_POINTS)).floor(),
        ICON_SIDE_POINTS,
        ICON_SIDE_POINTS,
    )
}

impl<'frame> RegionPainter<'frame> {
    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        states: &'frame WidgetStates,
    ) -> Self {
        let metrics = atlas.line_metrics(theme.text_size_points);

        Self {
            draw,
            hits,
            atlas,
            theme,
            states,
            text_ascent_points: metrics.ascent_points,
            text_descent_points: metrics.descent_points,
            placed: Vec::new(),
            widget_draw_from: 0,
            shown_values: ShownRowValues::default(),
        }
    }

    pub fn text_size(&self) -> f32 {
        self.theme.text_size_points
    }

    pub fn unit(&self) -> f32 {
        self.theme.widget_unit_points
    }

    pub fn is_hovered(&self, widget: WidgetId) -> bool {
        self.states.hovered == Some(widget)
    }

    pub fn push_hit(&mut self, target: HitTarget) {
        let draw_to = self.draw.items.len();
        let target_at = self.hits.targets.len();

        self.placed.push(PlacedWidget::of_ranges(
            target.control_id.clone(),
            self.widget_draw_from.min(draw_to)..draw_to,
            target_at..target_at + 1,
        ));
        self.widget_draw_from = draw_to;
        self.hits.targets.push(target);
    }

    pub fn show_value(&mut self, path: &str, shown: ShownValue) {
        self.shown_values.show(path, shown);
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, neighbours: LeafNeighbours) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let paint = RowPaint { states: self.states, theme: self.theme, atlas: &mut *self.atlas };
        let painted = self.shown_values.painted(row, rect, neighbours, paint);

        self.draw.items.extend(painted.draw.items);

        for target in painted.hits.targets.into_iter() {
            self.push_hit(target);
        }
    }

    pub(super) fn cut_section(&self, cuts: &mut SectionCuts, region: RegionType) {
        cuts.cut(region, self.draw.items.len(), self.hits.targets.len());
    }

    pub fn take_placed(&mut self) -> Vec<PlacedWidget> {
        std::mem::take(&mut self.placed)
    }

    pub fn push_flat_box(&mut self, rect: PointRect, fill: Rgba) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: fill,
            fill_bottom: fill,
            outline: TRANSPARENT,
            emboss: None,
        }));
    }

    pub fn push_rounded_fill(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points,
            corners: RoundedCorners::ALL,
            fill_top: fill,
            fill_bottom: fill,
            outline,
            emboss: None,
        }));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points: 1.0, colour }));
    }

    pub fn push_horizontal_line(&mut self, left: f32, right: f32, y: f32, colour: Rgba) {
        self.push_line(RegionPoint { x: left, y }, RegionPoint { x: right, y }, colour);
    }

    pub fn push_vertical_line(&mut self, x: f32, top: f32, bottom: f32, colour: Rgba) {
        self.push_line(RegionPoint { x, y: top }, RegionPoint { x, y: bottom }, colour);
    }

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        if icon.is_empty() {
            return;
        }

        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_clip(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn measure(&mut self, text: &str) -> f32 {
        let size = self.text_size();

        self.atlas.measure_width_points(text, size)
    }

    pub fn baseline_in(&self, rect: PointRect) -> f32 {
        let text_height = self.text_ascent_points - self.text_descent_points;
        let offset = (0.5 * (rect.height - text_height)).ceil().max(0.0);

        rect.max_y() - offset
    }

    pub fn push_text_at(&mut self, text: String, baseline_origin: RegionPoint, colour: Rgba) {
        let size_points = self.text_size();

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));
    }

    pub fn push_clipped_text(&mut self, text: &str, rect: PointRect, alignment: TextAlignment, colour: Rgba) -> f32 {
        if text.is_empty() || rect.width <= 0.0 {
            return 0.0;
        }

        let text_width = self.measure(text);
        let x = match alignment {
            TextAlignment::Left => rect.x,
            TextAlignment::Center => rect.x + (0.5 * (rect.width - text_width)).floor().max(0.0),
            TextAlignment::Right => rect.x + (rect.width - text_width).max(0.0),
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(rect) };
        let size_points = self.text_size();

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: text.to_owned(),
            size_points,
            colour,
            clip: Some(rect),
            style: TextStyle::Widget,
        }));

        text_width
    }

    pub fn push_text(&mut self, text: &str, rect: PointRect, alignment: TextAlignment, colour: Rgba) {
        if text.is_empty() || rect.width <= 0.0 {
            return;
        }

        let size = self.text_size();
        let fitted = self.atlas.fitted_text(text, size, rect.width);
        if fitted.is_empty() {
            return;
        }

        let text_width = if alignment == TextAlignment::Left { 0.0 } else { self.measure(&fitted) };
        let x = match alignment {
            TextAlignment::Left => rect.x,
            TextAlignment::Center => rect.x + (0.5 * (rect.width - text_width)).floor().max(0.0),
            TextAlignment::Right => rect.x + (rect.width - text_width).max(0.0),
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(rect) };

        self.push_text_at(fitted, baseline_origin, colour);
    }
}
