use melyth_action_values::screen_rect::ScreenRect;

pub struct HeaderMenuRow;

impl HeaderMenuRow {
    pub fn shares(frame: ScreenRect, other: ScreenRect) -> bool {
        (frame.mid_y() - other.mid_y()).abs() < frame.height.abs().min(other.height.abs()) / 2.0
    }
}
