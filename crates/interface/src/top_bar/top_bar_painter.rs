use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, HitTarget, WidgetStates};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::layout::shown_row_values::{RowPaint, ShownRowValues};
use crate::panels::panel_row::PanelRow;
use crate::tree::shown_reads::ShownReads;
use crate::window_bars::bar_cells::{BarCell, bar_cell_layout};
use melyth_action_values::data_keys::DataKey;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, HorizontalFade, RoundBox, RoundedCorners};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::top_bar::top_bar_colours::TRANSPARENT;

pub struct TopBarPainter<'frame> {
    pub draw: &'frame mut DrawList,
    pub hits: &'frame mut HitList,
    pub atlas: &'frame mut TextMeasure,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    pub placer: crate::tree::placed_tree::WidgetPlacer,
    pub shown: ShownReads,
    shown_values: ShownRowValues,
}

impl<'frame> TopBarPainter<'frame> {
    pub fn placed_reading<Placed>(&mut self, reads: &[DataKey], place: impl FnOnce(&mut Self) -> Placed) -> Placed {
        let first = self.draw.items.len();
        let placed = place(self);
        let last = self.draw.items.len();

        self.shown.record(first..last, reads);

        placed
    }

    pub fn new(
        draw: &'frame mut DrawList,
        hits: &'frame mut HitList,
        atlas: &'frame mut TextMeasure,
        theme: &'frame InterfaceTheme,
        states: &'frame WidgetStates,
    ) -> Self {
        Self {
            draw,
            hits,
            atlas,
            theme,
            states,
            placer: crate::tree::placed_tree::WidgetPlacer::default(),
            shown: ShownReads::default(),
            shown_values: ShownRowValues::default(),
        }
    }

    pub fn show_value(&mut self, path: &str, shown: ShownValue) {
        self.shown_values.show(path, shown);
    }

    pub fn place_row(&mut self, row: &PanelRow, rect: PointRect, neighbours: LeafNeighbours, touchable: PointRect) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        let paint = RowPaint { states: self.states, theme: self.theme, atlas: &mut *self.atlas };
        let painted = self.shown_values.painted(row, rect, neighbours, paint);

        self.draw.items.extend(painted.draw.items);

        for mut target in painted.hits.targets.into_iter() {
            let left = target.rect.x.max(touchable.x);
            let right = target.rect.max_x().min(touchable.max_x());

            if right <= left {
                continue;
            }

            target.rect = PointRect::new(left, target.rect.y, right - left, target.rect.height);
            self.push_hit(target);
        }
    }

    pub fn place_choice_row(
        &mut self,
        row: &PanelRow,
        choices: &[OperationChoice],
        (rect, touchable): (PointRect, PointRect),
        neighbours: LeafNeighbours,
    ) {
        let first = self.hits.targets.len();

        self.place_row(row, rect, neighbours, touchable);

        for target in &mut self.hits.targets[first..] {
            if matches!(target.action, HitAction::SetProperty { control: PropertyControl::Choice { .. }, .. }) {
                target.action = HitAction::ChooseOperation { choices: choices.to_vec() };
            }
        }
    }

    pub fn place_cell(
        &mut self,
        cell: &BarCell<'_>,
        rect: PointRect,
        neighbours: LeafNeighbours,
        touchable: PointRect,
    ) {
        let layout = bar_cell_layout(cell);

        for panel in layout.panels.iter() {
            for row in &panel.body {
                self.place_row(row, rect, neighbours, touchable);
            }
        }
    }

    pub fn place_choice_cell(
        &mut self,
        cell: &BarCell<'_>,
        choices: &[OperationChoice],
        rects: (PointRect, PointRect),
        neighbours: LeafNeighbours,
    ) {
        let layout = bar_cell_layout(cell);

        for panel in layout.panels.iter() {
            for row in &panel.body {
                self.place_choice_row(row, choices, rects, neighbours);
            }
        }
    }

    pub fn unit(&self) -> f32 {
        self.theme.widget_unit_points
    }

    pub fn push_hit(&mut self, target: HitTarget) {
        self.placer.note_hit(&target.control_id, self.draw.items.len(), self.hits.targets.len());
        self.hits.targets.push(target);
    }

    pub fn push_flat_box(&mut self, rect: PointRect, fill: Rgba) {
        self.push_round_box(RoundBox {
            rect,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: fill,
            fill_bottom: fill,
            outline: TRANSPARENT,
            emboss: None,
        });
    }

    pub fn push_horizontal_fade(&mut self, rect: PointRect, opaque: Rgba, strength: f32, opaque_on_right: bool) {
        let shown = Rgba { alpha: opaque.alpha * strength, ..opaque };
        let clear = Rgba { alpha: 0.0, ..opaque };
        let (left, right) = if opaque_on_right { (clear, shown) } else { (shown, clear) };

        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::HorizontalFade(HorizontalFade { rect, left, right }));
    }

    pub fn push_round_box(&mut self, round_box: RoundBox) {
        if round_box.rect.width <= 0.0 || round_box.rect.height <= 0.0 {
            return;
        }

        self.draw.push(DrawItem::RoundBox(round_box));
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
}
