use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget, WidgetStates};
use crate::layout::default_theme::default_theme;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::window_bars::bar_cells::{BarCell, bar_cell_layout};
use crate::window_bars::bar_pointer::BarPointerStates;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::tree::shown_reads::ShownReads;
use crate::window_bars::bar_colours::TRANSPARENT;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

pub struct BarPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub placer: crate::tree::placed_tree::WidgetPlacer,
    pub shown: ShownReads,
    theme: DrawnTheme,
    shown_values: ShownRowValues,
}

impl<'frame> BarPainter<'frame> {
    pub fn new(draw: &'frame mut DrawList, hits: &'frame mut HitList, atlas: &'frame mut TextMeasure) -> Self {
        Self {
            draw,
            hits,
            atlas,
            placer: crate::tree::placed_tree::WidgetPlacer::default(),
            shown: ShownReads::default(),
            theme: default_theme(),
            shown_values: ShownRowValues::default(),
        }
    }

    pub fn placed_reading<Placed>(&mut self, reads: &[DataKey], place: impl FnOnce(&mut Self) -> Placed) -> Placed {
        let first = self.draw.items.len();
        let placed = place(self);
        let last = self.draw.items.len();

        self.shown.record(first..last, reads);

        placed
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, pointer: BarPointerStates) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let states = WidgetStates { hovered: pointer.hovered, pressed: pointer.pressed, ..WidgetStates::default() };
        let paint = RowPaint { states: &states, theme: &self.theme, atlas: &mut *self.atlas };
        let painted = self.shown_values.painted(row, rect, LeafNeighbours::default(), paint);

        self.draw.items.extend(painted.draw.items);

        for target in painted.hits.targets.into_iter() {
            self.push_hit(target);
        }
    }

    pub fn place_cell(&mut self, cell: &BarCell<'_>, rect: PointRect, pointer: BarPointerStates) {
        let layout = bar_cell_layout(cell);

        for panel in layout.panels.iter() {
            for row in &panel.body {
                self.place_row(row, rect, pointer);
            }
        }
    }

    pub fn push_hit(&mut self, target: HitTarget) {
        self.placer.note_hit(&target.control_id, self.draw.items.len(), self.hits.targets.len());
        self.hits.targets.push(target);
    }

    pub fn push_flat_box(&mut self, rect: PointRect, fill: Rgba) {
        self.push_rounded_box(rect, 0.0, fill, TRANSPARENT);
    }

    pub fn push_rounded_box(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let corners = if radius_points > 0.0 { RoundedCorners::ALL } else { RoundedCorners::NONE };

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points,
            corners,
            fill_top: fill,
            fill_bottom: fill,
            outline,
            emboss: None,
        }));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points: 1.0, colour }));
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

    pub fn push_text(
        &mut self,
        text: &str,
        rect: PointRect,
        alignment: TextAlignment,
        size_points: f32,
        colour: Rgba,
    ) -> f32 {
        if text.is_empty() || rect.width <= 0.0 {
            return 0.0;
        }

        let fitted = self.atlas.fitted_text(text, size_points, rect.width);
        if fitted.is_empty() {
            return 0.0;
        }

        let text_width = self.measure(&fitted, size_points);
        let x = match alignment {
            TextAlignment::Left => rect.x,
            TextAlignment::Center => rect.x + (0.5 * (rect.width - text_width)).max(0.0).floor(),
            TextAlignment::Right => rect.x + (rect.width - text_width).max(0.0),
        };
        let baseline_origin = RegionPoint { x, y: self.baseline_in(rect, size_points) };

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin,
            text: fitted,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));

        text_width
    }
}

pub fn centred_square(rect: PointRect, side_points: f32, pixels_per_point: f32) -> PointRect {
    let floored_to_pixel = |points: f32| (points * pixels_per_point).floor() / pixels_per_point;

    PointRect::new(
        floored_to_pixel(rect.x + 0.5 * (rect.width - side_points)),
        floored_to_pixel(rect.y + 0.5 * (rect.height - side_points)),
        side_points,
        side_points,
    )
}
