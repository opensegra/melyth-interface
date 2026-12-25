use std::collections::HashMap;

use melyth_interface_draw::draw_list::PictureId;

use crate::render_interface_painter::colour_space::TargetColourSpace;
use crate::render_interface_painter::interface_painter_error::InterfacePainterError;
use crate::render_interface_painter::painter_textures::PainterTexture;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PicturePixels<'pixels> {
    pub rgba: &'pixels [u8],
    pub width: u32,
    pub height: u32,
    pub shows_transparency: bool,
}

pub struct PictureTexture {
    texture: PainterTexture,
    bind_group: wgpu::BindGroup,
    pub shows_transparency: bool,
    pub revision: Option<u64>,
}

pub struct PictureTextures {
    pub layout: wgpu::BindGroupLayout,
    format: wgpu::TextureFormat,
    blank_bind_group: wgpu::BindGroup,
    pictures: HashMap<PictureId, PictureTexture>,
}

impl PictureTextures {
    pub fn created(device: &wgpu::Device, colour_space: TargetColourSpace) -> Self {
        let format = match colour_space {
            TargetColourSpace::EncodedByTarget => wgpu::TextureFormat::Rgba8UnormSrgb,
            TargetColourSpace::WrittenAsGiven => wgpu::TextureFormat::Rgba8Unorm,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("interface painter picture"),
            entries: &[wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                    view_dimension: wgpu::TextureViewDimension::D2,
                    multisampled: false,
                },
                count: None,
            }],
        });
        let blank = PainterTexture::created(device, "interface blank picture", format, (1, 1));
        let blank_bind_group = created_picture_bind_group(device, &layout, &blank);

        Self { layout, format, blank_bind_group, pictures: HashMap::new() }
    }

    pub fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        picture: PictureId,
        pixels: PicturePixels,
    ) -> Result<(), InterfacePainterError> {
        let PicturePixels { rgba, width, height, shows_transparency } = pixels;
        let expected_bytes = u64::from(width) * u64::from(height) * 4;
        if width == 0 || height == 0 || rgba.len() as u64 != expected_bytes {
            return Err(InterfacePainterError::PictureSize { width, height, byte_count: rgba.len() });
        }

        let largest_side_pixels = device.limits().max_texture_dimension_2d;
        if width > largest_side_pixels || height > largest_side_pixels {
            return Err(InterfacePainterError::PictureTooLarge { width, height, largest_side_pixels });
        }

        let reusable =
            self.pictures.remove(&picture).filter(|held| held.texture.width == width && held.texture.height == height);
        let mut shown = match reusable {
            Some(held) => held,
            None => {
                let texture = PainterTexture::created(device, "interface picture", self.format, (width, height));
                let bind_group = created_picture_bind_group(device, &self.layout, &texture);

                PictureTexture { texture, bind_group, shows_transparency, revision: None }
            }
        };

        shown.texture.write_pixels(queue, rgba, 4);
        shown.shows_transparency = shows_transparency;
        shown.revision = None;
        self.pictures.insert(picture, shown);

        Ok(())
    }

    pub fn forget(&mut self, picture: PictureId) {
        self.pictures.remove(&picture);
    }

    pub fn shown(&self, picture: PictureId) -> Option<&PictureTexture> {
        self.pictures.get(&picture)
    }

    pub fn set_revision(&mut self, picture: PictureId, revision: u64) {
        if let Some(shown) = self.pictures.get_mut(&picture) {
            shown.revision = Some(revision);
        }
    }

    pub fn bind_group(&self, picture: Option<PictureId>) -> &wgpu::BindGroup {
        picture.and_then(|id| self.pictures.get(&id)).map_or(&self.blank_bind_group, |shown| &shown.bind_group)
    }
}

fn created_picture_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    texture: &PainterTexture,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("interface painter picture"),
        layout,
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: wgpu::BindingResource::TextureView(&texture.view) }],
    })
}
