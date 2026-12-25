use crate::hit_path::hit_list::HitTarget;
use melyth_interface_draw::draw_list::DrawItem;

#[derive(Clone, Debug, Default, PartialEq)]
pub enum WidgetMark {
    #[default]
    Empty,
    Draw(DrawItem),
    Hit(Box<HitTarget>),
}
