use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::region::frame_clock::FrameClock;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::frame_ruler::ruler_labels::widest_label_points;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::editor_colours::TRANSPARENT;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const DIAMOND_DIAGONAL: f32 = std::f32::consts::SQRT_2;

pub struct EditorPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    text_ascent_points: f32,
    text_descent_points: f32,
    shown_values: ShownRowValues,
}

impl<'frame> EditorPainter<'frame> {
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
            shown_values: ShownRowValues::default(),
        }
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
        self.hits.targets.extend(painted.hits.targets);
    }

    pub fn text_size(&self) -> f32 {
        self.theme.text_size_points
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

    pub fn push_outlined_box(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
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

    pub fn push_round_box(&mut self, round_box: RoundBox) {
        if round_box.rect.width <= 0.0 || round_box.rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(round_box));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_vertical_line(&mut self, x: f32, top: f32, bottom: f32, width_points: f32, colour: Rgba) {
        self.push_line(RegionPoint { x, y: top }, RegionPoint { x, y: bottom }, width_points, colour);
    }

    pub fn push_horizontal_line(&mut self, y: f32, left: f32, right: f32, width_points: f32, colour: Rgba) {
        self.push_line(RegionPoint { x: left, y }, RegionPoint { x: right, y }, width_points, colour);
    }

    pub fn push_frame_outline(&mut self, rect: PointRect, width_points: f32, colour: Rgba) {
        let half = 0.5 * width_points;

        self.push_horizontal_line(rect.y + half, rect.x, rect.max_x(), width_points, colour);
        self.push_horizontal_line(rect.max_y() - half, rect.x, rect.max_x(), width_points, colour);
        self.push_vertical_line(rect.x + half, rect.y, rect.max_y(), width_points, colour);
        self.push_vertical_line(rect.max_x() - half, rect.y, rect.max_y(), width_points, colour);
    }

    pub fn push_diamond(&mut self, centre: RegionPoint, half_diagonal: f32, colour: Rgba) {
        let reach = 0.5 * half_diagonal;

        self.push_line(
            RegionPoint { x: centre.x - reach, y: centre.y - reach },
            RegionPoint { x: centre.x + reach, y: centre.y + reach },
            half_diagonal * DIAMOND_DIAGONAL,
            colour,
        );
    }

    pub fn push_clipped_diamond(&mut self, centre: RegionPoint, half_diagonal: f32, half_height: f32, colour: Rgba) {
        let band =
            PointRect::new(centre.x - half_diagonal, centre.y - half_height, 2.0 * half_diagonal, 2.0 * half_height);

        self.push_clip(band);
        self.push_diamond(centre, half_diagonal, colour);
        self.pop_clip();
    }

    pub fn push_disc(&mut self, centre: RegionPoint, radius: f32, fill: Rgba, outline: Rgba) {
        let rect = PointRect::new(centre.x - radius, centre.y - radius, 2.0 * radius, 2.0 * radius);

        self.push_outlined_box(rect, radius, fill, outline);
    }

    pub fn push_square(&mut self, centre: RegionPoint, half_side: f32, fill: Rgba, outline: Rgba) {
        let rect = PointRect::new(centre.x - half_side, centre.y - half_side, 2.0 * half_side, 2.0 * half_side);

        self.push_outlined_box(rect, 0.0, fill, outline);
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

    pub fn measure(&mut self, text: &str) -> f32 {
        let size = self.text_size();

        self.atlas.measure_width_points(text, size)
    }

    pub fn ruler_label_width(&mut self, clock: &FrameClock, [first_frame, last_frame]: [f32; 2]) -> f32 {
        let pixels_per_point = self.atlas.pixels_per_point();
        let labels = [first_frame, last_frame].map(|frame| clock.widest_label(frame));

        widest_label_points(&labels, pixels_per_point, |text| self.measure(text))
    }

    pub fn line_height(&self) -> f32 {
        self.text_ascent_points - self.text_descent_points
    }

    pub fn baseline_in(&self, rect: PointRect) -> f32 {
        let offset = (0.5 * (rect.height - self.line_height())).ceil().max(0.0);

        rect.max_y() - offset
    }

    pub fn push_text_at(&mut self, text: String, baseline_origin: RegionPoint, colour: Rgba) {
        self.push_styled_text_at(text, baseline_origin, colour, TextStyle::Plain);
    }

    fn push_styled_text_at(&mut self, text: String, baseline_origin: RegionPoint, colour: Rgba, style: TextStyle) {
        let size_points = self.text_size();

        self.draw.push(DrawItem::Text(TextRun { baseline_origin, text, size_points, colour, clip: None, style }));
    }

    pub fn push_clipped_text(&mut self, text: &str, rect: PointRect, colour: Rgba) {
        let baseline_y = self.baseline_in(rect);

        self.push_clipped_text_at(text, rect, baseline_y, colour);
    }

    pub fn push_clipped_text_at(&mut self, text: &str, rect: PointRect, baseline_y: f32, colour: Rgba) {
        if text.is_empty() || rect.width <= 0.0 {
            return;
        }

        let size_points = self.text_size();
        let baseline_origin = RegionPoint { x: rect.x, y: baseline_y };

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: text.to_owned(),
            size_points,
            colour,
            clip: Some(rect),
            style: TextStyle::Widget,
        }));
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

        self.push_styled_text_at(fitted, baseline_origin, colour, TextStyle::Widget);
    }
}
