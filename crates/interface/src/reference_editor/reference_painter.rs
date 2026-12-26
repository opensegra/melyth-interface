use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::HitList;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, LineSegment, MaskedPictureMark, PictureId, PictureMark, PictureMask, RoundBox, RoundedCorners,
    TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::reference_editor::reference_colours::{ACCENT, TRANSPARENT, WHITE};

pub const PILL_TEXT_POINTS: f32 = 13.0;
const DASH_POINTS: f32 = 6.0;
const DASH_GAP_POINTS: f32 = 4.0;

pub struct ReferencePainter<'atlas> {
    pub draw: DrawList,
    pub hits: HitList,
    pub atlas: &'atlas mut TextMeasure,
    pub placer: crate::tree::placed_tree::WidgetPlacer,
}

impl ReferencePainter<'_> {
    pub fn push_box(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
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

    pub fn push_disc(&mut self, centre: RegionPoint, radius_points: f32, fill: Rgba, outline: Rgba) {
        let rect = PointRect::new(
            centre.x - radius_points,
            centre.y - radius_points,
            2.0 * radius_points,
            2.0 * radius_points,
        );

        self.push_box(rect, radius_points, fill, outline);
    }

    pub fn push_square(&mut self, centre: RegionPoint, half_points: f32, fill: Rgba, outline: Rgba) {
        let rect = PointRect::new(centre.x - half_points, centre.y - half_points, 2.0 * half_points, 2.0 * half_points);

        self.push_box(rect, 0.0, fill, outline);
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_polyline(&mut self, points: &[RegionPoint], width_points: f32, colour: Rgba) {
        for pair in points.windows(2) {
            self.push_line(pair[0], pair[1], width_points, colour);
        }
    }

    pub fn push_dashed_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        let length = (to.x - from.x).hypot(to.y - from.y);
        if length <= 0.0 {
            return;
        }

        let (along_x, along_y) = ((to.x - from.x) / length, (to.y - from.y) / length);
        let mut travelled = 0.0;

        while travelled < length {
            let end = (travelled + DASH_POINTS).min(length);
            let start_point = RegionPoint { x: from.x + along_x * travelled, y: from.y + along_y * travelled };
            let end_point = RegionPoint { x: from.x + along_x * end, y: from.y + along_y * end };

            self.push_line(start_point, end_point, width_points, colour);
            travelled = end + DASH_GAP_POINTS;
        }
    }

    pub fn push_dashed_polyline(&mut self, points: &[RegionPoint], width_points: f32, colour: Rgba) {
        for pair in points.windows(2) {
            self.push_dashed_line(pair[0], pair[1], width_points, colour);
        }
    }

    pub fn push_rect_outline(&mut self, rect: PointRect, width_points: f32, colour: Rgba, dashed: bool) {
        let corners = [
            RegionPoint { x: rect.x, y: rect.y },
            RegionPoint { x: rect.max_x(), y: rect.y },
            RegionPoint { x: rect.max_x(), y: rect.max_y() },
            RegionPoint { x: rect.x, y: rect.max_y() },
            RegionPoint { x: rect.x, y: rect.y },
        ];

        if dashed {
            self.push_dashed_polyline(&corners, width_points, colour);
        } else {
            self.push_polyline(&corners, width_points, colour);
        }
    }

    pub fn push_picture(&mut self, rect: PointRect, picture: PictureId, alpha: f32) {
        self.draw.push(DrawItem::Picture(PictureMark { rect, picture, tint: Rgba::new(1.0, 1.0, 1.0, alpha) }));
    }

    pub fn push_masked_picture(
        &mut self,
        rect: PointRect,
        picture: PictureId,
        mask: PictureMask,
        outside_tint: Option<Rgba>,
    ) {
        let mark = PictureMark { rect, picture, tint: WHITE };

        self.draw.push(DrawItem::MaskedPicture(MaskedPictureMark { mark, mask, outside_tint }));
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

    pub fn push_text(&mut self, left: f32, baseline: f32, text: &str, size_points: f32, colour: Rgba, room: f32) {
        if text.is_empty() || room <= 0.0 {
            return;
        }

        let shown = self.atlas.fitted_text(text, size_points, room);

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: left, y: baseline },
            text: shown,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));
    }

    pub fn push_text_in_box(&mut self, rect: PointRect, text: &str, size_points: f32, colour: Rgba) {
        let metrics = self.atlas.line_metrics(size_points);
        let baseline = rect.y + (rect.height + metrics.ascent_points - metrics.descent_points.abs()) / 2.0;

        self.push_text(rect.x, baseline.round(), text, size_points, colour, rect.width);
    }

    pub fn push_pill(&mut self, canvas: PointRect, text: &str) {
        let width = self.measure(text, PILL_TEXT_POINTS).min(canvas.width - 40.0);
        let height = PILL_TEXT_POINTS + 10.0;
        let rect =
            PointRect::new(canvas.x + (canvas.width - width) / 2.0 - 12.0, canvas.y + 14.0, width + 24.0, height);
        let text_rect = PointRect::new(rect.x + 12.0, rect.y, width + 1.0, height);

        self.push_box(rect, height / 2.0, ACCENT, TRANSPARENT);
        self.push_text_in_box(text_rect, text, PILL_TEXT_POINTS, WHITE);
    }

    pub fn push_badge(&mut self, at: RegionPoint, text: &str, fill: Rgba) {
        let width = self.measure(text, widget_text_points());
        let height = widget_text_points() + 6.0;
        let rect = PointRect::new(at.x, at.y - height / 2.0, width + 10.0, height);

        self.push_box(rect, 4.0, fill, TRANSPARENT);
        self.push_text_in_box(
            PointRect::new(rect.x + 5.0, rect.y, width + 1.0, height),
            text,
            widget_text_points(),
            WHITE,
        );
    }
}
