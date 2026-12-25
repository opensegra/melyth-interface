use bytemuck::{Pod, Zeroable};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PaintShape {
    RoundBox,
    Line,
    Glyph,
    Icon,
    Picture,
    Triangle,
    PictureTriangle,
    MenuChevron,
    HorizontalFade,
}

impl PaintShape {
    pub fn shader_code(self) -> f32 {
        match self {
            Self::RoundBox => 0.0,
            Self::Line => 1.0,
            Self::Glyph => 2.0,
            Self::Icon => 3.0,
            Self::Picture => 4.0,
            Self::Triangle => 5.0,
            Self::PictureTriangle => 6.0,
            Self::MenuChevron => 7.0,
            Self::HorizontalFade => 8.0,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
pub struct PaintInstance {
    pub shape_pixels: [f32; 4],
    pub corner_radii_pixels: [f32; 4],
    pub fill_top: [f32; 4],
    pub fill_bottom: [f32; 4],
    pub outline: [f32; 4],
    pub emboss: [f32; 4],
    pub atlas_uv: [f32; 4],
    pub clip_pixels: [f32; 4],
    pub shape_parameters: [f32; 4],
}

impl PaintInstance {
    pub const ATTRIBUTES: [wgpu::VertexAttribute; 9] = wgpu::vertex_attr_array![
        0 => Float32x4,
        1 => Float32x4,
        2 => Float32x4,
        3 => Float32x4,
        4 => Float32x4,
        5 => Float32x4,
        6 => Float32x4,
        7 => Float32x4,
        8 => Float32x4,
    ];

    pub const BYTE_SIZE: u64 = std::mem::size_of::<Self>() as u64;

    pub fn vertex_buffer_layout() -> wgpu::VertexBufferLayout<'static> {
        wgpu::VertexBufferLayout {
            array_stride: Self::BYTE_SIZE,
            step_mode: wgpu::VertexStepMode::Instance,
            attributes: &Self::ATTRIBUTES,
        }
    }
}
