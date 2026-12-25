#[derive(Clone, Copy, Debug, Default, PartialEq)]
#[repr(C)]
pub struct PaintInstance {
    pub rect: [f32; 4],
    pub colour: [u8; 4],
    pub corner_radius: f32,
    pub atlas_region: [u16; 4],
    pub kind: u32,
    pub clip_index: u32,
}

pub const PAINT_INSTANCE_BYTES: usize = std::mem::size_of::<PaintInstance>();
