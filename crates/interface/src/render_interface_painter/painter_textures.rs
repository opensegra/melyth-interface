use crate::render_interface_painter::colour_space::TargetColourSpace;

pub struct PainterTexture {
    pub texture: wgpu::Texture,
    pub view: wgpu::TextureView,
    pub width: u32,
    pub height: u32,
}

impl PainterTexture {
    pub fn created(
        device: &wgpu::Device,
        label: &str,
        format: wgpu::TextureFormat,
        (width, height): (u32, u32),
    ) -> Self {
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let view = texture.create_view(&wgpu::TextureViewDescriptor::default());

        Self { texture, view, width, height }
    }

    pub fn write_pixels(&self, queue: &wgpu::Queue, pixels: &[u8], bytes_per_pixel: u32) {
        queue.write_texture(
            self.texture.as_image_copy(),
            pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(self.width * bytes_per_pixel),
                rows_per_image: None,
            },
            wgpu::Extent3d { width: self.width, height: self.height, depth_or_array_layers: 1 },
        );
    }
}

pub struct PainterTextures {
    pub layout: wgpu::BindGroupLayout,
    pub bind_group: wgpu::BindGroup,
    pub viewport_buffer: wgpu::Buffer,
    glyph_texture: PainterTexture,
    glyph_revision: Option<u64>,
    icon_texture: PainterTexture,
    icon_format: wgpu::TextureFormat,
    sampler: wgpu::Sampler,
}

impl PainterTextures {
    pub const GLYPH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::R8Unorm;

    pub fn created(device: &wgpu::Device, colour_space: TargetColourSpace) -> Self {
        let icon_format = match colour_space {
            TargetColourSpace::EncodedByTarget => wgpu::TextureFormat::Rgba8UnormSrgb,
            TargetColourSpace::WrittenAsGiven => wgpu::TextureFormat::Rgba8Unorm,
        };
        let layout = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: Some("interface painter"),
            entries: &[
                wgpu::BindGroupLayoutEntry {
                    binding: 0,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Buffer {
                        ty: wgpu::BufferBindingType::Uniform,
                        has_dynamic_offset: false,
                        min_binding_size: None,
                    },
                    count: None,
                },
                sampled_texture_entry(1),
                sampled_texture_entry(2),
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                    count: None,
                },
            ],
        });
        let viewport_buffer = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("interface painter viewport"),
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            label: Some("interface painter atlas"),
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            ..wgpu::SamplerDescriptor::default()
        });
        let glyph_texture = PainterTexture::created(device, "interface glyph atlas", Self::GLYPH_FORMAT, (1, 1));
        let icon_texture = PainterTexture::created(device, "interface icon atlas", icon_format, (1, 1));
        let bind_group =
            created_bind_group(device, &layout, &viewport_buffer, (&glyph_texture, &icon_texture), &sampler);

        Self {
            layout,
            bind_group,
            viewport_buffer,
            glyph_texture,
            glyph_revision: None,
            icon_texture,
            icon_format,
            sampler,
        }
    }

    pub fn upload_glyph_atlas(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (pixels, width, height): (&[u8], u32, u32),
        revision: u64,
    ) {
        if self.glyph_revision == Some(revision) || width == 0 || height == 0 {
            return;
        }

        if self.glyph_texture.width != width || self.glyph_texture.height != height {
            self.glyph_texture =
                PainterTexture::created(device, "interface glyph atlas", Self::GLYPH_FORMAT, (width, height));
            self.rebuild_bind_group(device);
        }

        self.glyph_texture.write_pixels(queue, pixels, 1);
        self.glyph_revision = Some(revision);
    }

    pub fn upload_icon_atlas(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        (pixels, width, height): (&[u8], u32, u32),
    ) {
        if width == 0 || height == 0 {
            return;
        }

        if self.icon_texture.width != width || self.icon_texture.height != height {
            self.icon_texture =
                PainterTexture::created(device, "interface icon atlas", self.icon_format, (width, height));
            self.rebuild_bind_group(device);
        }

        self.icon_texture.write_pixels(queue, pixels, 4);
    }

    fn rebuild_bind_group(&mut self, device: &wgpu::Device) {
        self.bind_group = created_bind_group(
            device,
            &self.layout,
            &self.viewport_buffer,
            (&self.glyph_texture, &self.icon_texture),
            &self.sampler,
        );
    }
}

fn sampled_texture_entry(binding: u32) -> wgpu::BindGroupLayoutEntry {
    wgpu::BindGroupLayoutEntry {
        binding,
        visibility: wgpu::ShaderStages::FRAGMENT,
        ty: wgpu::BindingType::Texture {
            sample_type: wgpu::TextureSampleType::Float { filterable: true },
            view_dimension: wgpu::TextureViewDimension::D2,
            multisampled: false,
        },
        count: None,
    }
}

fn created_bind_group(
    device: &wgpu::Device,
    layout: &wgpu::BindGroupLayout,
    viewport_buffer: &wgpu::Buffer,
    (glyph_texture, icon_texture): (&PainterTexture, &PainterTexture),
    sampler: &wgpu::Sampler,
) -> wgpu::BindGroup {
    device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("interface painter"),
        layout,
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: viewport_buffer.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&glyph_texture.view) },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&icon_texture.view) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(sampler) },
        ],
    })
}
