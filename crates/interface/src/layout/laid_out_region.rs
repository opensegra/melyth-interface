use crate::hit_path::hit_list::HitList;
use melyth_interface_draw::draw_list::DrawList;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct LaidOutRegion {
    pub draw: DrawList,
    pub hits: HitList,
    pub content_height_points: f32,
}
