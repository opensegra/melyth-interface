use crate::hit_path::hit_list::WidgetKind;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::aligned_neighbours::AlignedNeighbours;
use crate::layout::layout_colours::emboss_under;
use crate::layout::layout_pass::{BoxPaint, LayoutPass};
use crate::layout::property_widgets::{DISABLED_COLOUR_ALPHA_FACTOR, PropertyNode};
use crate::layout::widget_identity::widget_id_of;
use crate::layout::widget_look::{WidgetFlags, WidgetLook};

const ALPHA_CHECKER_DARK: f32 = 100.0 / 255.0;
const ALPHA_CHECKER_LIGHT: f32 = 160.0 / 255.0;
const ALPHA_CHECKER_SQUARE_POINTS: f32 = 8.0;

const KEYED_BORDER_POINTS: f32 = 3.0;
const ACTIVE_MARK_SHARE: f32 = 0.35;
const LIGHT_COLOUR_SUM: f32 = 1.5;

impl LayoutPass<'_> {
    pub fn paint_palette_swatch(
        &mut self,
        property: &PropertyNode<'_>,
        is_active: bool,
        shown: &ShownValue,
        rect: PointRect,
    ) {
        let channels = match shown {
            ShownValue::Reals(numbers) => numbers.as_slice(),
            _ => &[],
        };
        let channel = |index: usize| channels.get(index).copied().unwrap_or(0.0) as f32;
        let colour = Rgba::new(channel(0), channel(1), channel(2), 1.0);

        self.push_round_box(BoxPaint {
            rect,
            radius: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: colour,
            fill_bottom: colour,
            outline: self.theme.regular.outline,
            emboss: None,
        });

        if is_active {
            let side = rect.height * ACTIVE_MARK_SHARE;
            let is_light = colour.red + colour.green + colour.blue > LIGHT_COLOUR_SUM;
            let shade = if is_light { 0.0 } else { 1.0 };

            self.push_flat_box(
                PointRect::new(rect.x, rect.y, side, side),
                0.0,
                RoundedCorners::NONE,
                Rgba::new(shade, shade, shade, 1.0),
            );
        }

        self.push_property_hit(property, shown, None, rect, widget_id_of(property.path), WidgetKind::Button);
    }

    pub fn paint_swatch(
        &mut self,
        property: &PropertyNode<'_>,
        has_alpha: bool,
        shown: &ShownValue,
        rect: PointRect,
        neighbours: AlignedNeighbours,
    ) {
        let theme = self.theme;
        let widget = widget_id_of(property.path);
        let channels = match shown {
            ShownValue::Reals(numbers) => numbers.as_slice(),
            _ => &[],
        };
        let channel = |index: usize, fallback: f64| channels.get(index).copied().unwrap_or(fallback) as f32;
        let alpha_factor = if property.enabled && !self.inactive { 1.0 } else { DISABLED_COLOUR_ALPHA_FACTOR };
        let shown_alpha = if has_alpha { channel(3, 1.0) } else { 1.0 };
        let colour = Rgba::new(channel(0, 0.0), channel(1, 0.0), channel(2, 0.0), shown_alpha * alpha_factor);
        let whole = neighbours.stitched_rect(rect, self.metrics.pixel);
        let radius = theme.regular.roundness * self.metrics.unit;
        let corners = neighbours.rounded_corners();
        let emboss = emboss_under(neighbours.below, theme.regular.outline);
        let standing = self.states.standings.get(&widget).copied();
        let stitched = if standing.is_some() { whole.inset(KEYED_BORDER_POINTS) } else { whole };

        if standing.is_some() {
            let look = WidgetLook::resolve(&theme.regular, WidgetFlags { standing, ..WidgetFlags::default() });

            self.paint_widget_box(rect, &look, &theme.regular, neighbours);
        }

        if shown_alpha < 1.0 {
            self.paint_alpha_checkers(stitched, radius, corners);
        }

        self.push_round_box(BoxPaint {
            rect: stitched,
            radius,
            corners,
            fill_top: colour,
            fill_bottom: colour,
            outline: theme.regular.outline,
            emboss,
        });
        self.push_property_hit(property, shown, None, rect, widget, WidgetKind::Colour);
    }

    fn paint_alpha_checkers(&mut self, rect: PointRect, radius: f32, corners: RoundedCorners) {
        let side = ALPHA_CHECKER_SQUARE_POINTS * self.metrics.scale_roots.ui_scale_factor;
        let light = Rgba::new(ALPHA_CHECKER_LIGHT, ALPHA_CHECKER_LIGHT, ALPHA_CHECKER_LIGHT, 1.0);
        let dark = Rgba::new(ALPHA_CHECKER_DARK, ALPHA_CHECKER_DARK, ALPHA_CHECKER_DARK, 1.0);
        let columns = (rect.width / side).ceil().max(0.0) as usize;
        let rows = (rect.height / side).ceil().max(0.0) as usize;

        self.push_flat_box(rect, radius, corners, light);
        self.push_clip(rect);

        for row in 0..rows {
            for column in 0..columns {
                if (row + column) % 2 == 0 {
                    continue;
                }

                let top = rect.y + row as f32 * side;
                let left = rect.x + column as f32 * side;
                let square = PointRect::new(
                    left,
                    top,
                    side.min(rect.max_x() - left).max(0.0),
                    side.min(rect.max_y() - top).max(0.0),
                );

                self.push_flat_box(square, 0.0, RoundedCorners::NONE, dark);
            }
        }

        self.pop_clip();
    }
}
