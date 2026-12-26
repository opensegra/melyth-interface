use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, HitTarget};
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::tree::placed_tree::{PlacedTree, PlacedWidget};
use crate::tree::section_cuts::{DrawnSection, SectionCuts};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, StyledTextRun, TextFace, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::text_editors::char_advances::{DEFAULT_TAB_WIDTH, with_tabs_as_spaces};
use crate::text_editors::editor_scroll_bar::scroll_thumb_rect;
use crate::text_editors::header_press::HeaderPress;
use crate::text_editors::text_editors_colours::TRANSPARENT;
use melyth_action_values::data_keys::DataKey;

pub fn shown_line_text(line: &str) -> String {
    with_tabs_as_spaces(line, 0, DEFAULT_TAB_WIDTH)
}

pub struct EditorPainter<'pass> {
    pub draw: DrawList,
    pub hits: HitList,
    pub presses: Vec<HeaderPress>,
    embedded_targets: Vec<HitTarget>,
    placed: Vec<PlacedWidget>,
    widget_draw_from: usize,
    sections: SectionCuts,
    pub reads: Vec<DataKey>,
    pub atlas: &'pass mut TextMeasure,
    pub theme: &'pass InterfaceTheme,
}

impl<'pass> EditorPainter<'pass> {
    pub fn new(atlas: &'pass mut TextMeasure, theme: &'pass InterfaceTheme, background: Rgba) -> Self {
        Self {
            draw: DrawList { background: Some(background), items: Vec::new() },
            hits: HitList::default(),
            presses: Vec::new(),
            embedded_targets: Vec::new(),
            placed: Vec::new(),
            widget_draw_from: 0,
            sections: SectionCuts::default(),
            reads: Vec::new(),
            atlas,
            theme,
        }
    }

    pub fn cut_section(&mut self, region: RegionType) {
        self.sections.cut(region, self.draw.items.len(), self.hits.targets.len());
    }

    pub fn finish(
        mut self,
        content_height_points: f32,
    ) -> (LaidOutRegion, Vec<HeaderPress>, PlacedTree, Vec<DrawnSection>) {
        let embedded_from = self.hits.targets.len();

        for target in std::mem::take(&mut self.embedded_targets) {
            self.note_target(&target);
            self.hits.targets.push(target);
        }

        self.sections.attach_hits(RegionType::Ui, embedded_from..self.hits.targets.len());

        for widget in &mut self.placed {
            widget.reads.extend(self.reads.iter().copied());
        }

        let targets: Vec<HitTarget> = self.hits.targets.iter().cloned().collect();
        let tree = PlacedTree::of_placed(&self.draw.items, &targets, &self.placed);

        (
            LaidOutRegion { draw: self.draw, hits: self.hits, content_height_points },
            self.presses,
            tree,
            self.sections.into_sections(),
        )
    }

    fn note_target(&mut self, target: &HitTarget) {
        let draw_to = self.draw.items.len();
        let target_at = self.hits.targets.len();

        self.placed.push(PlacedWidget::of_ranges(
            target.control_id.clone(),
            self.widget_draw_from.min(draw_to)..draw_to,
            target_at..target_at + 1,
        ));
        self.widget_draw_from = draw_to;
    }

    pub fn measure(&mut self, text: &str, size_points: f32) -> f32 {
        self.atlas.measure_width_points(text, size_points)
    }

    pub fn ascent(&self, size_points: f32) -> f32 {
        self.atlas.line_metrics(size_points).ascent_points
    }

    pub fn baseline_centred_in(&self, rect: PointRect, size_points: f32) -> f32 {
        let metrics = self.atlas.line_metrics(size_points);
        let text_height = metrics.ascent_points + metrics.descent_points.abs();

        (rect.y + 0.5 * (rect.height - text_height) + metrics.ascent_points).round()
    }

    pub fn push_fill(&mut self, rect: PointRect, fill: Rgba) {
        self.push_rounded_fill(rect, 0.0, fill);
    }

    pub fn push_rounded_fill(&mut self, rect: PointRect, radius_points: f32, fill: Rgba) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(RoundBox {
            rect,
            radius_points,
            corners: if radius_points > 0.0 { RoundedCorners::ALL } else { RoundedCorners::NONE },
            fill_top: fill,
            fill_bottom: fill,
            outline: TRANSPARENT,
            emboss: None,
        }));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_text(&mut self, text: String, origin: RegionPoint, size_points: f32, colour: Rgba) {
        if text.is_empty() {
            return;
        }

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: origin,
            text,
            size_points,
            colour,
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    pub fn push_mono_text(&mut self, text: String, origin: RegionPoint, size_points: f32, colour: Rgba) {
        if text.is_empty() {
            return;
        }

        let run = TextRun { baseline_origin: origin, text, size_points, colour, clip: None, style: TextStyle::Plain };

        self.draw.push(DrawItem::StyledText(StyledTextRun { run, face: TextFace::Monospace, quarter_turns: 0 }));
    }

    pub fn push_item(&mut self, drawn: DrawItem) {
        self.draw.push(drawn);
    }

    pub fn push_embedded_target(&mut self, target: HitTarget) {
        self.embedded_targets.push(target);
    }

    pub fn push_clip(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn push_target(&mut self, target: HitTarget, press: HeaderPress) {
        self.note_target(&target);
        self.hits.targets.push(target);
        self.presses.push(press);
    }

    pub fn push_scroll_thumb(&mut self, track: PointRect, shown_fraction: f32, scrolled_fraction: f32) {
        if shown_fraction >= 1.0 || track.height <= 0.0 {
            return;
        }

        let scroll = self.theme.scroll;
        let thumb = scroll_thumb_rect(track, shown_fraction, scrolled_fraction);

        self.push_rounded_fill(thumb, scroll.roundness * track.width, scroll.item);
    }
}
