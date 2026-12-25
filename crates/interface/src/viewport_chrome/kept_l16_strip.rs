use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::layout::layout_leaf::LeafNeighbours;
use crate::viewport_chrome::chrome_canvas::ChromeCanvas;
use crate::viewport_chrome::chrome_colours::info_shadow;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::chrome_press::ChromeWidgetStates;
use crate::viewport_chrome::chrome_forms::ChromeButton;
use crate::viewport_chrome::l16_animation_action_rows::choices_button;
use crate::viewport_chrome::l16_tool_layout::{
    l16_object_choices_of, l16_review_choices_of, l16_tool_buttons_of, l16_tool_status_of,
};
use crate::viewport_chrome::viewport_panels_snapshot::ViewportPanelsSnapshot;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;

const STRIP_HEIGHT_POINTS: f32 = 22.0;
const STRIP_MARGIN_POINTS: f32 = 8.0;
const BUTTON_PADDING_POINTS: f32 = 16.0;

#[derive(Clone, Debug, PartialEq)]
struct L16StripKey {
    review_choices: Vec<OperationChoice>,
    object_choices: Vec<OperationChoice>,
    buttons: Vec<(&'static str, ChromeCommand)>,
    status: Option<(String, Rgba)>,
    origin_bits: [u32; 2],
    states: ChromeWidgetStates,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeptL16Strip {
    key: Option<L16StripKey>,
    items: Vec<DrawItem>,
    targets: Vec<HitTarget>,
    builds: u64,
}

impl KeptL16Strip {
    pub fn builds(&self) -> u64 {
        self.builds
    }

    pub fn laid_out(&mut self, canvas: &mut ChromeCanvas<'_>, panels: &ViewportPanelsSnapshot, area: PointRect) {
        let x = area.x + STRIP_MARGIN_POINTS;
        let y = area.max_y() - STRIP_HEIGHT_POINTS - STRIP_MARGIN_POINTS;
        let key = L16StripKey {
            review_choices: l16_review_choices_of(panels),
            object_choices: l16_object_choices_of(panels),
            buttons: l16_tool_buttons_of(panels),
            status: l16_tool_status_of(panels),
            origin_bits: [x.to_bits(), y.to_bits()],
            states: canvas.states,
        };

        if self.key.as_ref() == Some(&key) {
            canvas.draw.items.extend(self.items.iter().cloned());
            canvas.hits.targets.extend(self.targets.iter().cloned());

            return;
        }

        let (first_item, first_target) = (canvas.draw.items.len(), canvas.hits.targets.len());

        lay_out_strip(canvas, &key, x, y);

        self.items = canvas.draw.items[first_item..].to_vec();
        self.targets = canvas.hits.targets[first_target..].to_vec();
        self.key = Some(key);
        self.builds += 1;
    }
}

fn lay_out_strip(canvas: &mut ChromeCanvas<'_>, key: &L16StripKey, x: f32, y: f32) {
    let count = key.buttons.len();
    let mut button_x = x;

    for (menu, label, choices) in [
        ("l16.form.review", "Review Proposal", &key.review_choices),
        ("l16.form.object", "Object Tools", &key.object_choices),
    ] {
        if choices.is_empty() {
            continue;
        }

        let width = canvas.measure_text(label).ceil() + BUTTON_PADDING_POINTS;
        let rect = PointRect::new(button_x, y, width, STRIP_HEIGHT_POINTS);

        canvas.place_button(choices_button(menu, label, choices.clone()), rect, LeafNeighbours::in_row(0, 1));
        button_x += width;
    }

    for (index, (label, command)) in key.buttons.iter().enumerate() {
        let width = canvas.measure_text(label).ceil() + BUTTON_PADDING_POINTS;
        let rect = PointRect::new(button_x, y, width, STRIP_HEIGHT_POINTS);

        canvas.place_button(ChromeButton::new(command.clone().into(), label, None), rect, LeafNeighbours::in_row(index, count));

        button_x += width;
    }

    if let Some((text, colour)) = &key.status {
        let row =
            PointRect::new(button_x + STRIP_MARGIN_POINTS, y, canvas.measure_text(text).ceil(), STRIP_HEIGHT_POINTS);

        canvas.push_text(text, row.x + 1.0, PointRect::new(row.x, row.y + 1.0, row.width, row.height), info_shadow());
        canvas.push_text(text, row.x, row, *colour);
    }
}
