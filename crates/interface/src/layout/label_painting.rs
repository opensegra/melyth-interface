use crate::hit_path::hit_list::{HitAction, WidgetKind};
use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::layout::layout_pass::{HitSpec, LayoutPass};
use crate::layout::node_placement::faded;
use crate::layout::property_widgets::LabelWithIcon;
use crate::layout::widget_identity::widget_id_of;
use melyth_action_values::sequencer::strip::effect::TextAlignment;

const LABEL_TOOLTIP_PREFIX: &str = "label.";
const DIMMED_LABEL_ALPHA_FACTOR: f32 = 0.5;

fn dimmed_text(colour: Rgba) -> Rgba {
    Rgba { alpha: colour.alpha * DIMMED_LABEL_ALPHA_FACTOR, ..colour }
}

impl LayoutPass<'_> {
    fn report_colour(&self, tone: LabelTone) -> Option<Rgba> {
        match tone {
            LabelTone::Normal | LabelTone::Dimmed => None,
            LabelTone::Info => Some(self.theme.report_info),
            LabelTone::Warning => Some(self.theme.report_warning),
            LabelTone::Error => Some(self.theme.report_error),
        }
    }

    pub fn paint_styled_label(
        &mut self,
        text: &str,
        icon: Option<&str>,
        alignment: LabelAlignment,
        tone: LabelTone,
        rect: PointRect,
    ) {
        let shown_alignment = match alignment {
            LabelAlignment::Left => TextAlignment::Left,
            LabelAlignment::Right => TextAlignment::Right,
        };
        let colour = match (tone, self.report_colour(tone)) {
            (_, Some(report)) => {
                let radius = self.theme.regular.roundness * self.metrics.unit;

                self.push_flat_box(rect, radius, RoundedCorners::ALL, report);

                self.theme.report_text
            }
            (LabelTone::Dimmed, None) => dimmed_text(self.theme.text),
            _ => self.theme.text,
        };
        let shown_colour = if self.inactive { faded(colour) } else { colour };

        if icon.is_none() {
            let pixel = self.metrics.pixel;
            let text_rect = PointRect::new(rect.x + pixel, rect.y, (rect.width - 2.0 * pixel).max(0.0), rect.height);

            self.push_text(text, text_rect, shown_alignment, shown_colour);
        } else {
            let painted = LabelWithIcon::embossless(text, icon, rect, shown_alignment, shown_colour);

            self.paint_label_with_icon(&painted);
        }

        if self.tooltip_override.is_some() {
            let control_id = format!("{LABEL_TOOLTIP_PREFIX}{text}");
            self.push_hit(HitSpec {
                rect,
                widget: widget_id_of(&control_id),
                kind: WidgetKind::Button,
                control_id: &control_id,
                tooltip: "",
                action: HitAction::ShowTooltip,
                enabled: true,
            });
        }
    }
}
