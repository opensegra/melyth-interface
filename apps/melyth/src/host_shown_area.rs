use melyth_interface_draw::point_rect::PointRect;

pub struct ShownArea {
    pub id: i64,
    pub family: &'static str,
    pub outer: PointRect,
    pub frame: PointRect,
    pub content: PointRect,
}
