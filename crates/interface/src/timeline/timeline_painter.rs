use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::region::frame_clock::FrameClock;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::frame_ruler::ruler_labels::widest_label_points;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::timeline::timeline_colours::TRANSPARENT;

pub struct TimelinePainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
}

impl<'frame> TimelinePainter<'frame> {
    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        states: &'frame WidgetStates,
    ) -> Self {
        Self { draw, hits, atlas, theme, states }
    }

    pub fn text_size(&self) -> f32 {
        self.theme.text_size_points
    }

    pub fn text_height(&self) -> f32 {
        let metrics = self.atlas.line_metrics(self.text_size());

        metrics.ascent_points - metrics.descent_points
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
}
