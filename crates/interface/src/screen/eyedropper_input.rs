use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_foundation::interface_draw_list::rgba::Rgba;

const CANCEL_KEY: &str = "escape";
const CONFIRM_KEY: &str = "return";
const OPAQUE_ALPHA: f32 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EyedropperInput {
    Confirm(RegionPoint),
    Cancel,
    Hold,
}

pub fn eyedropper_input_of(event: &RegionEvent, last_point: Option<RegionPoint>) -> EyedropperInput {
    match event {
        RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, .. } => {
            EyedropperInput::Confirm(*point)
        }
        RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. } => EyedropperInput::Cancel,
        RegionEvent::KeyPressed { key, .. } if key == CANCEL_KEY => EyedropperInput::Cancel,
        RegionEvent::KeyPressed { key, .. } if key == CONFIRM_KEY => {
            last_point.map_or(EyedropperInput::Hold, EyedropperInput::Confirm)
        }
        _ => EyedropperInput::Hold,
    }
}

pub fn drawn_colour_at(drawn: &[DrawItem], point: RegionPoint) -> Option<[f32; 3]> {
    drawn.iter().rev().find_map(|drawn_item| match drawn_item {
        DrawItem::RoundBox(filled)
            if filled.rect.contains(point)
                && filled.fill_top.alpha >= OPAQUE_ALPHA
                && filled.fill_bottom.alpha >= OPAQUE_ALPHA =>
        {
            let along = match filled.rect.height > 0.0 {
                true => ((point.y - filled.rect.y) / filled.rect.height).clamp(0.0, 1.0),
                false => 0.0,
            };

            Some(blended(filled.fill_top, filled.fill_bottom, along))
        }
        _ => None,
    })
}

fn blended(top: Rgba, bottom: Rgba, along: f32) -> [f32; 3] {
    let channel = |from: f32, to: f32| from + (to - from) * along;

    [channel(top.red, bottom.red), channel(top.green, bottom.green), channel(top.blue, bottom.blue)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hit_path::region_event::KeyModifiers;
    use melyth_interface_draw::draw_list::{RoundBox, RoundedCorners};
    use melyth_interface_draw::point_rect::PointRect;

    fn swatch(rect: PointRect, colour: Rgba) -> DrawItem {
        DrawItem::RoundBox(RoundBox {
            rect,
            radius_points: 0.0,
            corners: RoundedCorners::ALL,
            fill_top: colour,
            fill_bottom: colour,
            outline: colour,
            emboss: None,
        })
    }

    #[test]
    fn a_release_confirms_escape_and_the_secondary_button_cancel_and_the_rest_is_held() {
        let modifiers = KeyModifiers::default();
        let point = RegionPoint { x: 4.0, y: 5.0 };
        let released = RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers };
        let secondary =
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, modifiers, clicks: 1 };
        let escape = RegionEvent::KeyPressed { key: CANCEL_KEY.to_owned(), modifiers };
        let enter = RegionEvent::KeyPressed { key: CONFIRM_KEY.to_owned(), modifiers };
        let moved = RegionEvent::PointerMoved { point, modifiers };

        assert_eq!(eyedropper_input_of(&released, None), EyedropperInput::Confirm(point));
        assert_eq!(eyedropper_input_of(&secondary, None), EyedropperInput::Cancel);
        assert_eq!(eyedropper_input_of(&escape, None), EyedropperInput::Cancel);
        assert_eq!(eyedropper_input_of(&enter, Some(point)), EyedropperInput::Confirm(point));
        assert_eq!(eyedropper_input_of(&enter, None), EyedropperInput::Hold);
        assert_eq!(eyedropper_input_of(&moved, Some(point)), EyedropperInput::Hold);
    }

    #[test]
    fn the_topmost_opaque_fill_under_the_point_gives_its_display_colour() {
        let back = swatch(PointRect::new(0.0, 0.0, 100.0, 100.0), Rgba::new(0.1, 0.1, 0.1, 1.0));
        let red = swatch(PointRect::new(10.0, 10.0, 20.0, 20.0), Rgba::new(1.0, 0.0, 0.0, 1.0));
        let veil = swatch(PointRect::new(0.0, 0.0, 100.0, 100.0), Rgba::new(0.0, 0.0, 1.0, 0.5));
        let drawn = [back, red, veil];

        assert_eq!(drawn_colour_at(&drawn, RegionPoint { x: 15.0, y: 15.0 }), Some([1.0, 0.0, 0.0]));
        assert_eq!(drawn_colour_at(&drawn, RegionPoint { x: 50.0, y: 50.0 }), Some([0.1, 0.1, 0.1]));
        assert_eq!(drawn_colour_at(&drawn, RegionPoint { x: 150.0, y: 50.0 }), None);
    }
}
