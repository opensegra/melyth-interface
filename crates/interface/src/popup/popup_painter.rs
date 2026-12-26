use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetId, WidgetKind};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::drawn_values::DrawnNumber;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, FilledPolygon, IconMark, LineSegment, PictureId, PictureMark, RoundBox, RoundedCorners,
    StyledTextRun, TextFace, TextRun,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::popup_colours::{SHADOW, TRANSPARENT, with_alpha};

pub const UNIT_POINTS: f32 = 20.0;
pub const ICON_POINTS: f32 = 16.0;
pub const CHECKED_ICON: &str = "CHECKBOX_HLT";
pub const UNCHECKED_ICON: &str = "CHECKBOX_DEHLT";
pub const CHOSEN_ICON: &str = "RADIOBUT_ON";
pub const UNCHOSEN_ICON: &str = "RADIOBUT_OFF";
pub const ICON_TRIANGLE_TIP_SHARE: f32 = 0.05;
pub const ICON_TRIANGLE_HALF_BASE_SHARE: f32 = 0.15;
pub const ICON_TRIANGLE_BACK_SHARE: f32 = 0.25;
pub const SHADOW_STEPS: usize = 6;

static SHADOW_WIDTH: DrawnNumber = DrawnNumber::new("user_interface.menu_shadow_width", 6.0);
static SHADOW_STRENGTH: DrawnNumber = DrawnNumber::new("user_interface.menu_shadow_fac", 0.2);

pub fn shadow_room_points() -> f32 {
    SHADOW_WIDTH.drawn()
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaidOutPopup {
    pub draw: DrawList,
    pub hits: HitList,
}

pub struct PopupPainter<'atlas> {
    pub atlas: &'atlas mut TextMeasure,
    draw: DrawList,
    hits: HitList,
}

impl<'atlas> PopupPainter<'atlas> {
    pub fn new(atlas: &'atlas mut TextMeasure) -> Self {
        Self { atlas, draw: DrawList::default(), hits: HitList::default() }
    }

    pub fn finish(self) -> LaidOutPopup {
        LaidOutPopup { draw: self.draw, hits: self.hits }
    }

    pub fn round_box(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
        self.rounded_box(rect, radius_points, RoundedCorners::ALL, fill, outline);
    }

    pub fn rounded_box(
        &mut self,
        rect: PointRect,
        radius_points: f32,
        corners: RoundedCorners,
        fill: Rgba,
        outline: Rgba,
    ) {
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

    pub fn gradient_box(&mut self, rect: PointRect, radius_points: f32, top: Rgba, bottom: Rgba, outline: Rgba) {
        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points,
            corners: RoundedCorners::ALL,
            fill_top: top,
            fill_bottom: bottom,
            outline,
            emboss: None,
        }));
    }

    pub fn panel(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
        self.rounded_panel(rect, radius_points, RoundedCorners::ALL, fill, outline);
    }

    pub fn rounded_panel(
        &mut self,
        rect: PointRect,
        radius_points: f32,
        corners: RoundedCorners,
        fill: Rgba,
        outline: Rgba,
    ) {
        let mut covered = 0.0;

        for step in 0..SHADOW_STEPS {
            let spread = shadow_room_points() * (1.0 - step as f32 / SHADOW_STEPS as f32);
            let coverage = shadow_coverage((step + 1) as f32 / SHADOW_STEPS as f32);
            let ring = PointRect::new(rect.x - spread, rect.y, rect.width + 2.0 * spread, rect.height + spread);
            let alpha = 1.0 - (1.0 - coverage) / (1.0 - covered);

            self.rounded_box(ring, radius_points + spread, corners, with_alpha(SHADOW, alpha), TRANSPARENT);

            covered = coverage;
        }

        self.rounded_box(rect, radius_points, corners, fill, outline);
    }

    pub fn baseline_in(&self, rect: PointRect, size_points: f32) -> f32 {
        let metrics = self.atlas.line_metrics(size_points);

        rect.y + 0.5 * (rect.height + metrics.ascent_points + metrics.descent_points)
    }

    pub fn measure(&mut self, text: &str, size_points: f32) -> f32 {
        self.atlas.measure_width_points(text, size_points)
    }

    pub fn text_at(&mut self, x: f32, baseline_y: f32, text: &str, size_points: f32, colour: Rgba) {
        if text.is_empty() {
            return;
        }

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x, y: baseline_y },
            text: text.to_owned(),
            size_points,
            colour,
            clip: None,
            style: self.atlas.worn_style(),
        }));
    }

    pub fn faced_text_at(
        &mut self,
        face: TextFace,
        x: f32,
        baseline_y: f32,
        text: &str,
        size_points: f32,
        colour: Rgba,
    ) {
        if text.is_empty() {
            return;
        }

        let run = TextRun {
            baseline_origin: RegionPoint { x, y: baseline_y },
            text: text.to_owned(),
            size_points,
            colour,
            clip: None,
            style: self.atlas.worn_style(),
        };

        self.draw.push(DrawItem::StyledText(StyledTextRun { run, face, quarter_turns: 0 }));
    }

    pub fn text_in(&mut self, rect: PointRect, x: f32, text: &str, colour: Rgba) -> f32 {
        let room = rect.max_x() - x;
        if room <= 0.0 {
            return x;
        }

        let shown = self.atlas.fitted_text(text, widget_text_points(), room);
        let width = self.measure(&shown, widget_text_points());
        let baseline = self.baseline_in(rect, widget_text_points());

        self.text_at(x, baseline, &shown, widget_text_points(), colour);

        x + width
    }

    pub fn text_right_in(&mut self, rect: PointRect, right_x: f32, text: &str, colour: Rgba) -> f32 {
        let width = self.measure(text, widget_text_points());
        let left = right_x - width;
        let baseline = self.baseline_in(rect, widget_text_points());

        self.text_at(left, baseline, text, widget_text_points(), colour);

        left
    }

    pub fn text_centred_in(&mut self, rect: PointRect, text: &str, colour: Rgba) {
        let shown = self.atlas.fitted_text(text, widget_text_points(), rect.width);
        let width = self.measure(&shown, widget_text_points());
        let baseline = self.baseline_in(rect, widget_text_points());

        self.text_at(rect.x + 0.5 * (rect.width - width), baseline, &shown, widget_text_points(), colour);
    }

    pub fn icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn icon_centred_in(&mut self, rect: PointRect, icon: &str, side_points: f32, tint: Rgba) {
        let square = PointRect::new(
            (rect.x + 0.5 * (rect.width - side_points)).floor(),
            (rect.y + 0.5 * (rect.height - side_points)).floor(),
            side_points,
            side_points,
        );

        self.icon(square, icon, tint);
    }

    pub fn picture(&mut self, rect: PointRect, picture: PictureId, tint: Rgba) {
        self.draw.push(DrawItem::Picture(PictureMark { rect, picture, tint }));
    }

    pub fn right_pointing_triangle(&mut self, centre: RegionPoint, width: f32, height: f32, colour: Rgba) {
        let points = vec![
            RegionPoint { x: centre.x + 0.5 * width, y: centre.y },
            RegionPoint { x: centre.x - 0.5 * width, y: centre.y - 0.5 * height },
            RegionPoint { x: centre.x - 0.5 * width, y: centre.y + 0.5 * height },
        ];

        self.draw.push(DrawItem::Polygon(FilledPolygon { points, colour }));
    }

    pub fn icon_triangle(&mut self, at: RegionPoint, upwards: bool, colour: Rgba) {
        let tip_points = ICON_TRIANGLE_TIP_SHARE * UNIT_POINTS;
        let half_base_points = ICON_TRIANGLE_HALF_BASE_SHARE * UNIT_POINTS;
        let back_points = ICON_TRIANGLE_BACK_SHARE * UNIT_POINTS;
        let (tip_y, base_y) =
            if upwards { (at.y - tip_points, at.y + back_points) } else { (at.y + back_points, at.y - tip_points) };
        let points = vec![
            RegionPoint { x: at.x, y: tip_y },
            RegionPoint { x: at.x - half_base_points, y: base_y },
            RegionPoint { x: at.x + half_base_points, y: base_y },
        ];

        self.draw.push(DrawItem::Polygon(FilledPolygon { points, colour }));
    }

    pub fn line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn clip_push(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn clip_pop(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn hit(&mut self, rect: PointRect, control_id: &str, kind: WidgetKind, label: &str, enabled: bool) {
        let widget = WidgetId(self.hits.targets.len() as u32);

        self.hits.targets.push(HitTarget {
            rect,
            widget,
            kind,
            control_id: control_id.to_owned(),
            tooltip: Some(label.to_owned()),
            action: HitAction::ShowTooltip,
            enabled,
            ..HitTarget::default()
        });
    }
}

fn shadow_coverage(reach: f32) -> f32 {
    SHADOW_STRENGTH.drawn() * (0.722 * reach * reach + 0.277 * reach)
}
