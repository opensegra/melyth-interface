use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetId, WidgetStates};
use crate::layout::category_tabs::{CategoryRail, CategoryTab, TabSide, lay_out_category_tabs};
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::tree::kept_region::KeptRegion;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, FilledPolygon, IconMark, LineSegment, PictureId, PictureMark, RoundBox, RoundedCorners,
    StyledTextRun, TextFace, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor_drawing::image_editor_colours::{TRANSPARENT, WHITE};
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const UPRIGHT_QUARTER_TURNS: u8 = 0;

pub struct ImageEditorPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    pub embedded: &'frame mut std::collections::HashMap<String, KeptRegion>,
    text_ascent_points: f32,
    text_descent_points: f32,
    shown_values: ShownRowValues,
}

impl<'frame> ImageEditorPainter<'frame> {
    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        states: &'frame WidgetStates,
        embedded: &'frame mut std::collections::HashMap<String, KeptRegion>,
    ) -> Self {
        let metrics = atlas.line_metrics(theme.text_size_points);

        Self {
            draw,
            hits,
            atlas,
            theme,
            states,
            embedded,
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

    pub fn place_category_tabs(&mut self, tabs: &[CategoryTab], column: PointRect) {
        let rail = CategoryRail { column, side: TabSide::RightOfRegion, states: self.states, theme: self.theme };
        let laid = lay_out_category_tabs(tabs, &rail, self.atlas);

        self.draw.items.extend(laid.draw.items);
        self.hits.targets.extend(laid.hits.targets);
    }

    pub fn unit(&self) -> f32 {
        self.theme.widget_unit_points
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

    pub fn push_round_box(&mut self, round_box: RoundBox) {
        if round_box.rect.width <= 0.0 || round_box.rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(round_box));
    }

    pub fn push_dot(&mut self, centre: RegionPoint, side_points: f32, fill: Rgba) {
        let half = 0.5 * side_points;

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect: PointRect::new(centre.x - half, centre.y - half, side_points, side_points),
            radius_points: half,
            corners: RoundedCorners::ALL,
            fill_top: fill,
            fill_bottom: fill,
            outline: TRANSPARENT,
            emboss: None,
        }));
    }

    pub fn push_outline_box(&mut self, rect: PointRect, outline: Rgba) {
        let corners = [
            RegionPoint { x: rect.x, y: rect.y },
            RegionPoint { x: rect.max_x(), y: rect.y },
            RegionPoint { x: rect.max_x(), y: rect.max_y() },
            RegionPoint { x: rect.x, y: rect.max_y() },
        ];

        for index in 0..corners.len() {
            self.push_line(corners[index], corners[(index + 1) % corners.len()], 1.0, outline);
        }
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_dashed_line(&mut self, from: RegionPoint, to: RegionPoint, dash_points: f32, colour: Rgba) {
        self.push_wide_dashed_line([from, to], 1.0, dash_points, colour);
    }

    pub fn push_wide_dashed_line(
        &mut self,
        [from, to]: [RegionPoint; 2],
        width_points: f32,
        dash_points: f32,
        colour: Rgba,
    ) {
        let length = (to.x - from.x).hypot(to.y - from.y);
        if length <= 0.0 || dash_points <= 0.0 {
            return;
        }

        let steps = (length / dash_points).ceil() as usize;

        for step in (0..steps).step_by(2) {
            let start = step as f32 * dash_points / length;
            let end = ((step + 1) as f32 * dash_points / length).min(1.0);

            self.push_line(
                RegionPoint { x: from.x + (to.x - from.x) * start, y: from.y + (to.y - from.y) * start },
                RegionPoint { x: from.x + (to.x - from.x) * end, y: from.y + (to.y - from.y) * end },
                width_points,
                colour,
            );
        }
    }

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_polygon(&mut self, polygon: FilledPolygon) {
        self.draw.push(DrawItem::Polygon(polygon));
    }

    pub fn push_picture(&mut self, rect: PointRect, picture: PictureId) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::Picture(PictureMark { rect, picture, tint: WHITE }));
    }

    pub fn push_clip(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn measure(&mut self, text: &str) -> f32 {
        let size = self.theme.text_size_points;

        self.atlas.measure_width_points(text, size)
    }

    pub fn measure_monospaced(&mut self, text: &str, size_points: f32) -> f32 {
        self.atlas.measure_width_points_in(TextFace::Monospace, text, size_points)
    }

    pub fn monospaced_line_height_points(&self, size_points: f32) -> f32 {
        let metrics = self.atlas.line_metrics_in(TextFace::Monospace, size_points);

        metrics.ascent_points - metrics.descent_points
    }

    pub fn monospaced_descent_points(&self, size_points: f32) -> f32 {
        self.atlas.line_metrics_in(TextFace::Monospace, size_points).descent_points
    }

    pub fn push_monospaced_text_at(
        &mut self,
        text: String,
        baseline_origin: RegionPoint,
        size_points: f32,
        colour: Rgba,
    ) {
        if text.is_empty() {
            return;
        }

        let run = TextRun { baseline_origin, text, size_points, colour, clip: None, style: TextStyle::Plain };

        self.draw.push(DrawItem::StyledText(StyledTextRun {
            run,
            face: TextFace::Monospace,
            quarter_turns: UPRIGHT_QUARTER_TURNS,
        }));
    }

    pub fn baseline_in(&self, rect: PointRect) -> f32 {
        let text_height = self.text_ascent_points - self.text_descent_points;
        let offset = (0.5 * (rect.height - text_height)).ceil().max(0.0);

        rect.max_y() - offset
    }

    pub fn push_text_at(&mut self, text: String, baseline_origin: RegionPoint, colour: Rgba) {
        let size_points = self.theme.text_size_points;

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    pub fn push_text(&mut self, text: &str, rect: PointRect, alignment: TextAlignment, colour: Rgba) {
        if text.is_empty() || rect.width <= 0.0 {
            return;
        }

        let size = self.theme.text_size_points;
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
