use melyth_interface_draw::point_rect::PointRect;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlyphQuad {
    pub rect: PointRect,
    pub atlas_uv: [f32; 4],
}
