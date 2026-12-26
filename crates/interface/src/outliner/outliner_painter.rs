use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, TextEditing, WidgetKind, WidgetStates};
use crate::interface_widgets::text_editing::selected_char_range;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::region_frame::RegionType;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::layout::widget_identity::widget_id_of;
use crate::outliner::outliner_operator::OutlinerOperator;
use crate::panels::panel_row::PanelRow;
use crate::tree::placed_tree::PlacedWidget;
use crate::tree::section_cuts::{DrawnSection, SectionCuts};
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, IconMark, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::outliner::outliner_colours::{
    TEXT_SELECTION, TRANSPARENT, field_inner, field_outline, text, text_highlight,
};
use crate::outliner::outliner_geometry::{
    ROW_HEIGHT_POINTS, TEXT_BASELINE_FROM_BOTTOM_POINTS, TEXT_GAP_POINTS, UNIT_POINTS,
};

const COUNT_TEXT_FACTOR: f32 = 0.8;
const FIELD_RADIUS_POINTS: f32 = 4.0;

pub struct OutlinerPainter<'atlas> {
    pub draw: DrawList,
    pub hits: HitList,
    pub records_hits: bool,
    pub atlas: &'atlas mut TextMeasure,
    sections: SectionCuts,
}

pub fn filled_box(rect: PointRect, radius_points: f32, colour: Rgba) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points,
        corners: if radius_points > 0.0 { RoundedCorners::ALL } else { RoundedCorners::NONE },
        fill_top: colour,
        fill_bottom: colour,
        outline: TRANSPARENT,
        emboss: None,
    })
}

pub fn outlined_box(rect: PointRect, radius_points: f32, colour: Rgba) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points,
        corners: if radius_points > 0.0 { RoundedCorners::ALL } else { RoundedCorners::NONE },
        fill_top: TRANSPARENT,
        fill_bottom: TRANSPARENT,
        outline: colour,
        emboss: None,
    })
}

pub struct OutlinerRowPaint<'paint> {
    pub theme: &'paint InterfaceTheme,
    pub values: &'paint ShownRowValues,
    pub editing: Option<&'paint TextEditing>,
}

impl OutlinerPainter<'_> {
    pub fn new<'atlas>(
        draw: DrawList,
        hits: HitList,
        records_hits: bool,
        atlas: &'atlas mut TextMeasure,
    ) -> OutlinerPainter<'atlas> {
        OutlinerPainter { draw, hits, records_hits, atlas, sections: SectionCuts::default() }
    }

    pub fn cut_section(&mut self, region: RegionType) {
        self.sections.cut(region, self.draw.items.len(), self.hits.targets.len());
    }

    pub fn into_sections(self) -> Vec<DrawnSection> {
        self.sections.into_sections()
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, paint: &OutlinerRowPaint<'_>) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let states = WidgetStates { editing: paint.editing.cloned().unwrap_or_default(), ..WidgetStates::default() };
        let row_paint = RowPaint { states: &states, theme: paint.theme, atlas: &mut *self.atlas };
        let painted = paint.values.painted(row, rect, LeafNeighbours::default(), row_paint);

        self.draw.items.extend(painted.draw.items);

        if self.records_hits {
            self.hits.targets.extend(painted.hits.targets);
        }
    }

    pub fn placed_lengths(&self) -> (usize, usize) {
        (self.draw.items.len(), self.hits.targets.len())
    }

    pub fn note_ranges(&self, placed: &mut PlacedWidget, (draw_from, targets_from): (usize, usize)) {
        placed.draws.push(draw_from..self.draw.items.len());
        placed.targets.push(targets_from..self.hits.targets.len());
    }

    pub fn push_box(&mut self, rect: PointRect, radius_points: f32, colour: Rgba) {
        self.draw.push(filled_box(rect, radius_points, colour));
    }

    pub fn push_outline(&mut self, rect: PointRect, radius_points: f32, colour: Rgba) {
        self.draw.push(outlined_box(rect, radius_points, colour));
    }

    pub fn push_framed_box(&mut self, rect: PointRect, radius_points: f32, fill: Rgba, outline: Rgba) {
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

    pub fn push_icon(&mut self, rect: PointRect, icon: &str, tint: Rgba) {
        self.draw.push(DrawItem::Icon(IconMark { rect, icon: icon.to_owned(), tint, is_idle_tool: false }));
    }

    pub fn push_line(&mut self, from: RegionPoint, to: RegionPoint, width_points: f32, colour: Rgba) {
        self.draw.push(DrawItem::Line(LineSegment { from, to, width_points, colour }));
    }

    pub fn push_clip(&mut self, rect: PointRect) {
        self.draw.push(DrawItem::ClipPush(rect));
    }

    pub fn pop_clip(&mut self) {
        self.draw.push(DrawItem::ClipPop);
    }

    pub fn measure(&mut self, text: &str) -> f32 {
        self.atlas.measure_width_points(text, widget_text_points())
    }

    pub fn push_text_in_row(&mut self, left: f32, row_top: f32, room: f32, text: &str, colour: Rgba) {
        self.push_fitted_text(left, row_top, room, text, colour, false);
    }

    pub fn push_measured_text(&mut self, left: f32, row_top: f32, room: f32, text: &str, colour: Rgba) -> f32 {
        self.push_fitted_text(left, row_top, room, text, colour, true)
    }

    fn push_fitted_text(
        &mut self,
        left: f32,
        row_top: f32,
        room: f32,
        text: &str,
        colour: Rgba,
        measures: bool,
    ) -> f32 {
        if room <= 0.0 || text.is_empty() {
            return 0.0;
        }

        let shown = self.atlas.fitted_text(text, widget_text_points(), room);
        let width = if measures { self.atlas.measure_width_points(&shown, widget_text_points()) } else { 0.0 };

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: left, y: row_top + ROW_HEIGHT_POINTS - TEXT_BASELINE_FROM_BOTTOM_POINTS },
            text: shown,
            size_points: widget_text_points(),
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));

        width
    }

    pub fn push_count_overlay(&mut self, icon_rect: PointRect, count_text: &str, colour: Rgba) {
        let text_points = self.atlas.measure_width_points(count_text, COUNT_TEXT_FACTOR * widget_text_points());

        self.draw.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: icon_rect.x + UNIT_POINTS - text_points, y: icon_rect.max_y() },
            text: count_text.to_owned(),
            size_points: COUNT_TEXT_FACTOR * widget_text_points(),
            colour,
            clip: None,
            style: TextStyle::Widget,
        }));
    }

    pub fn push_hit(&mut self, rect: PointRect, operator: OutlinerOperator, kind: WidgetKind, tooltip: Option<String>) {
        let control_id = operator.operator_id();

        self.push_target(rect, control_id, HitAction::RunOperator { operation: operator.into() }, kind, tooltip, true);
    }

    pub fn push_entry_hit(
        &mut self,
        rect: PointRect,
        control_id: String,
        kind: WidgetKind,
        tooltip: Option<String>,
        enabled: bool,
    ) {
        self.push_target(rect, control_id, HitAction::ShowTooltip, kind, tooltip, enabled);
    }

    fn push_target(
        &mut self,
        rect: PointRect,
        control_id: String,
        action: HitAction,
        kind: WidgetKind,
        tooltip: Option<String>,
        enabled: bool,
    ) {
        if !self.records_hits {
            return;
        }

        self.hits.targets.push(HitTarget {
            rect,
            widget: widget_id_of(&control_id),
            kind,
            tooltip,
            action,
            control_id,
            enabled,
            ..HitTarget::default()
        });
    }

    pub fn push_text_field(&mut self, rect: PointRect, editing: &TextEditing, placeholder: Option<&str>) {
        self.push_framed_box(rect, FIELD_RADIUS_POINTS, field_inner(), field_outline());

        let text_left = rect.x + TEXT_GAP_POINTS;
        let room = rect.width - 2.0 * TEXT_GAP_POINTS;
        let before_cursor: String = editing.text.chars().take(editing.cursor_chars).collect();

        if let Some((start, end)) = selected_char_range(editing) {
            let before: String = editing.text.chars().take(start).collect();
            let through: String = editing.text.chars().take(end).collect();
            let from_x = text_left + self.measure(&before);
            let to_x = text_left + self.measure(&through);
            let selection = PointRect::new(from_x, rect.y + 3.0, (to_x - from_x).min(room), rect.height - 6.0);

            self.push_box(selection, 0.0, TEXT_SELECTION);
        }
        if editing.text.is_empty() {
            if let Some(placeholder) = placeholder {
                self.push_text_in_row(
                    text_left,
                    rect.y,
                    room,
                    placeholder,
                    crate::outliner::outliner_colours::text_dimmed(),
                );
            }
        } else {
            self.push_text_in_row(text_left, rect.y, room, &editing.text, text_highlight());
        }

        let cursor_x = (text_left + self.measure(&before_cursor)).min(rect.max_x() - TEXT_GAP_POINTS);

        self.push_line(
            RegionPoint { x: cursor_x, y: rect.y + 3.0 },
            RegionPoint { x: cursor_x, y: rect.max_y() - 3.0 },
            1.0,
            text(),
        );
    }
}
