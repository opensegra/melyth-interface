use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::icon_grid_spec::{CELLS_PER_ROW, IconGridSpec};
use crate::popup::popup_colours::{
    DISABLED_ALPHA, PREVIEW_TINT, TILE_OUTLINE_ACTIVE, TRANSPARENT, menu_back_inner, menu_back_outline,
    menu_back_radius, menu_item_selected, menu_text, menu_text_dimmed, with_alpha,
};
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_painter::{LaidOutPopup, PopupPainter};
use crate::popup::popup_reply::{PickedValue, RegionPopupReply};

pub const CELL_RADIUS_POINTS: f32 = 4.0;

pub struct IconGridRegion {
    spec: IconGridSpec,
    hovered: Option<usize>,
    laid_out: Option<LaidOutPopup>,
}

impl IconGridRegion {
    pub fn new(spec: IconGridSpec) -> Self {
        Self { spec, hovered: None, laid_out: None }
    }

    pub fn spec(&self) -> &IconGridSpec {
        &self.spec
    }

    pub fn size_points(&self) -> (f32, f32) {
        let padding = self.spec.padding_points();

        (
            self.spec.column_count() as f32 * self.spec.cell_width_points() + 2.0 * padding,
            self.spec.row_count() as f32 * self.spec.cell_height_points() + 2.0 * padding,
        )
    }

    pub fn cell_rect(&self, index: usize) -> PointRect {
        let padding = self.spec.padding_points();
        let width = self.spec.cell_width_points();
        let height = self.spec.cell_height_points();

        PointRect::new(
            padding + (index % CELLS_PER_ROW) as f32 * width,
            padding + (index / CELLS_PER_ROW) as f32 * height,
            width,
            height,
        )
    }

    pub fn cell_at(&self, point: RegionPoint) -> Option<usize> {
        (0..self.spec.cells.len()).find(|index| self.cell_rect(*index).contains(point))
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            self.laid_out = Some(self.lay_out(atlas));
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => {
                let hovered = self.cell_at(*point);
                if hovered == self.hovered {
                    return RegionPopupReply::default();
                }

                self.hovered = hovered;
                self.laid_out = None;

                let mut reply = RegionPopupReply::redrawn(true);

                reply.tooltip = hovered.and_then(|index| self.spec.cells.get(index)).map(|cell| cell.label.clone());

                reply
            }
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => match self.cell_at(*point).and_then(|index| self.spec.cells.get(index)) {
                Some(cell) if cell.arrives.is_none() => {
                    RegionPopupReply::picked(cell.identifier.clone(), PickedValue::Pressed, true)
                }
                _ => RegionPopupReply::default(),
            },
            _ => RegionPopupReply::default(),
        }
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> LaidOutPopup {
        let mut painter = PopupPainter::new(atlas);
        let (width, height) = self.size_points();

        painter.panel(
            PointRect::new(0.0, 0.0, width, height),
            menu_back_radius(),
            menu_back_inner(),
            menu_back_outline(),
        );

        for (index, cell) in self.spec.cells.iter().enumerate() {
            let rect = self.cell_rect(index);
            let chosen = self.spec.chosen.as_deref() == Some(cell.identifier.as_str());
            let usable = cell.arrives.is_none();
            let alpha = if usable { 1.0 } else { DISABLED_ALPHA };
            let face = PointRect::new(rect.x, rect.y, rect.width, self.spec.cell_width_points());

            if chosen {
                painter.round_box(rect, CELL_RADIUS_POINTS, menu_item_selected(), TILE_OUTLINE_ACTIVE);
            } else if self.hovered == Some(index) && usable {
                painter.round_box(rect, CELL_RADIUS_POINTS, with_alpha(menu_text(), 0.08), TRANSPARENT);
            }

            painter.picture(face, PictureId(cell.picture), with_alpha(PREVIEW_TINT, alpha));

            if self.spec.shows_labels {
                let label = PointRect::new(rect.x, face.max_y(), rect.width, rect.max_y() - face.max_y());

                painter.text_centred_in(label, &cell.label, with_alpha(menu_text_dimmed(), alpha));
            }

            painter.hit(rect, &cell.identifier, WidgetKind::Toggle, &cell.label, usable);
        }

        painter.finish()
    }
}
