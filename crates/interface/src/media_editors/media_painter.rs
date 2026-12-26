use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetId, WidgetStates};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::region_frame::RegionType;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::region::frame_clock::FrameClock;
use crate::tree::section_cuts::SectionCuts;
use crate::window_bars::bar_cells::{BarCell, bar_cell_layout};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::frame_ruler::ruler_labels::widest_label_points;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::media_colours::TRANSPARENT;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub struct MediaPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub hovered: Option<WidgetId>,
    pub pressed: Option<WidgetId>,
    text_ascent_points: f32,
    text_descent_points: f32,
    pub placer: crate::tree::placed_tree::WidgetPlacer,
    shown_values: ShownRowValues,
}

impl<'frame> MediaPainter<'frame> {
    pub fn cut(&self, cuts: &mut SectionCuts, region: RegionType) {
        cuts.cut(region, self.draw.items.len(), self.hits.targets.len());
    }

    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        hovered: Option<WidgetId>,
        pressed: Option<WidgetId>,
    ) -> Self {
        let metrics = atlas.line_metrics(theme.text_size_points);

        Self {
            draw,
            hits,
            atlas,
            theme,
            hovered,
            pressed,
            text_ascent_points: metrics.ascent_points,
            text_descent_points: metrics.descent_points,
            placer: crate::tree::placed_tree::WidgetPlacer::default(),
            shown_values: ShownRowValues::default(),
        }
    }

    pub fn widget_states(&self) -> WidgetStates {
        WidgetStates { hovered: self.hovered, pressed: self.pressed, ..WidgetStates::default() }
    }

    pub fn place_cell(&mut self, cell: &BarCell<'_>, rect: PointRect, neighbours: LeafNeighbours) {
        let layout = bar_cell_layout(cell);

        for panel in layout.panels.iter() {
            for row in &panel.body {
                self.place_row(row, rect, neighbours);
            }
        }
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, neighbours: LeafNeighbours) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let states = self.widget_states();
        let paint = RowPaint { states: &states, theme: self.theme, atlas: &mut *self.atlas };
        let painted = self.shown_values.painted(row, rect, neighbours, paint);

        self.place_laid(painted);
    }

    pub fn place_laid(&mut self, laid: LaidOutRegion) {
        self.draw.items.extend(laid.draw.items);

        for target in laid.hits.targets.into_iter() {
            self.push_hit(target);
        }
    }

    pub fn text_size(&self) -> f32 {
        self.theme.text_size_points
    }

    pub fn line_height(&self) -> f32 {
        self.text_ascent_points - self.text_descent_points
    }

    pub fn push_hit(&mut self, target: HitTarget) {
        self.placer.note_hit(&target.control_id, self.draw.items.len(), self.hits.targets.len());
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

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_vertical_line(&mut self, x: f32, top: f32, bottom: f32, width_points: f32, colour: Rgba) {
        self.push_line(RegionPoint { x, y: top }, RegionPoint { x, y: bottom }, width_points, colour);
    }

    pub fn push_horizontal_line(&mut self, y: f32, left: f32, right: f32, colour: Rgba) {
        self.push_line(RegionPoint { x: left, y }, RegionPoint { x: right, y }, 1.0, colour);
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

    pub fn push_item(&mut self, draw_item: DrawItem) {
        self.draw.push(draw_item);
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

    pub fn baseline_in(&self, rect: PointRect) -> f32 {
        let offset = (0.5 * (rect.height - self.line_height())).ceil().max(0.0);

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
            style: TextStyle::Plain,
        }));
    }

    pub fn push_clipped_text(&mut self, text: String, rect: PointRect, colour: Rgba) {
        let size_points = self.text_size();
        let baseline_origin = RegionPoint { x: rect.x, y: self.baseline_in(rect) };

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text,
            size_points,
            colour,
            clip: Some(rect),
            style: TextStyle::Plain,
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

        let x = match alignment {
            TextAlignment::Left => rect.x,
            TextAlignment::Center => {
                let text_width = self.measure(&fitted);

                rect.x + (0.5 * (rect.width - text_width)).floor().max(0.0)
            }
            TextAlignment::Right => {
                let text_width = self.measure(&fitted);

                rect.x + (rect.width - text_width).max(0.0)
            }
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(rect) };

        self.push_text_at(fitted, baseline_origin, colour);
    }
}
