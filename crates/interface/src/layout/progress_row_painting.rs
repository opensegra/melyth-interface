use melyth_interface_draw::draw_list::RoundedCorners;
use melyth_interface_draw::layout_tree::{LabelAlignment, LabelTone};
use melyth_interface_draw::point_rect::PointRect;

use crate::layout::layout_pass::{BoxPaint, LayoutPass};
use crate::layout::progress_bar::painted_progress_bar;

impl LayoutPass<'_> {
    pub fn paint_progress(&mut self, text: &str, fraction: f32, rect: PointRect) {
        let painted = painted_progress_bar(rect, fraction.clamp(0.0, 1.0));

        self.push_round_box(BoxPaint {
            rect: painted.track,
            radius: painted.radius_points,
            corners: RoundedCorners::ALL,
            fill_top: painted.track_inner,
            fill_bottom: painted.track_inner,
            outline: painted.track_outline,
            emboss: None,
        });
        self.push_round_box(BoxPaint {
            rect: painted.filled,
            radius: painted.radius_points,
            corners: RoundedCorners::ALL,
            fill_top: painted.filled_inner,
            fill_bottom: painted.filled_inner,
            outline: painted.filled_inner,
            emboss: None,
        });
        self.paint_styled_label(text, None, LabelAlignment::Left, LabelTone::Normal, rect);
    }
}
