use std::collections::HashMap;

use crate::glyph_atlas::GlyphAtlas;
use melyth_interface_draw::draw_list::{DrawList, PictureId};

use crate::render_interface_painter::colour_space::TargetColourSpace;
use crate::render_interface_painter::interface_painter_error::InterfacePainterError;
use crate::render_interface_painter::paint_batch::{PaintBatch, PaintFrame, PaintSources};
use crate::render_interface_painter::paint_instance::PaintInstance;
use crate::render_interface_painter::painter_textures::PainterTextures;
use crate::render_interface_painter::picture_textures::{PicturePixels, PictureTextures};

const FIRST_INSTANCE_CAPACITY: u64 = 1024;

pub struct InterfaceSurfaceTarget<'target> {
    pub view: &'target wgpu::TextureView,
    pub size_pixels: (u32, u32),
    pub pixels_per_point: f32,
}

pub struct InterfacePainter {
    pub pipeline: wgpu::RenderPipeline,
    pub textures: PainterTextures,
    pub pictures: PictureTextures,
    instance_buffer: wgpu::Buffer,
    instance_capacity: u64,
    pub colour_space: TargetColourSpace,
    pub batch: PaintBatch,
    pub icons: HashMap<String, [f32; 4]>,
}

impl InterfacePainter {
    pub fn new(device: &wgpu::Device, target_format: wgpu::TextureFormat) -> Self {
        let colour_space = TargetColourSpace::for_format(target_format);
        let textures = PainterTextures::created(device, colour_space);
        let pictures = PictureTextures::created(device, colour_space);
        let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("interface painter"),
            source: wgpu::ShaderSource::Wgsl(include_str!("interface_painter.wgsl").into()),
        });
        let layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("interface painter"),
            bind_group_layouts: &[Some(&textures.layout), Some(&pictures.layout)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("interface painter"),
            layout: Some(&layout),
            vertex: wgpu::VertexState {
                module: &module,
                entry_point: Some("interface_vs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                buffers: &[Some(PaintInstance::vertex_buffer_layout())],
            },
            primitive: wgpu::PrimitiveState {
                topology: wgpu::PrimitiveTopology::TriangleStrip,
                ..wgpu::PrimitiveState::default()
            },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some("interface_fs"),
                compilation_options: wgpu::PipelineCompilationOptions::default(),
                targets: &[Some(wgpu::ColorTargetState {
                    format: target_format,
                    blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
            }),
            multiview_mask: None,
            cache: None,
        });
        let instance_buffer = created_instance_buffer(device, FIRST_INSTANCE_CAPACITY);

        Self {
            pipeline,
            textures,
            pictures,
            instance_buffer,
            instance_capacity: FIRST_INSTANCE_CAPACITY,
            colour_space,
            batch: PaintBatch::default(),
            icons: HashMap::new(),
        }
    }

    pub fn set_icon_atlas(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        rgba_pixels: &[u8],
        width: u32,
        height: u32,
        icons: HashMap<String, [f32; 4]>,
    ) -> Result<(), InterfacePainterError> {
        let expected_bytes = u64::from(width) * u64::from(height) * 4;
        if width == 0 || height == 0 || rgba_pixels.len() as u64 != expected_bytes {
            return Err(InterfacePainterError::IconAtlasSize { width, height, byte_count: rgba_pixels.len() });
        }

        self.textures.upload_icon_atlas(device, queue, (rgba_pixels, width, height));
        self.icons = icons;

        Ok(())
    }

    pub fn take_missing_icons(&mut self) -> Vec<String> {
        std::mem::take(&mut self.batch.missing_icons).into_iter().collect()
    }

    pub fn set_picture(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        picture: PictureId,
        pixels: PicturePixels,
    ) -> Result<(), InterfacePainterError> {
        self.batch.missing_pictures.remove(&picture);

        self.pictures.upload(device, queue, picture, pixels)
    }

    pub fn forget_picture(&mut self, picture: PictureId) {
        self.pictures.forget(picture);
    }

    pub fn picture_revision(&self, picture: PictureId) -> Option<u64> {
        self.pictures.shown(picture).and_then(|shown| shown.revision)
    }

    pub fn set_picture_revision(&mut self, picture: PictureId, revision: u64) {
        self.pictures.set_revision(picture, revision);
    }

    pub fn take_missing_pictures(&mut self) -> Vec<PictureId> {
        std::mem::take(&mut self.batch.missing_pictures).into_iter().collect()
    }

    pub fn paint_whole_list(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        target: InterfaceSurfaceTarget,
        list: &DrawList,
        atlas: &mut GlyphAtlas,
    ) {
        if target.size_pixels.0 == 0 || target.size_pixels.1 == 0 {
            return;
        }

        let frame = PaintFrame {
            size_pixels: target.size_pixels,
            pixels_per_point: target.pixels_per_point,
            colour_space: self.colour_space,
        };
        let sources = PaintSources { icons: &self.icons, pictures: &self.pictures };

        self.batch.collect_list(list, atlas, sources, frame);
        self.textures.upload_glyph_atlas(device, queue, atlas.atlas_pixels(), atlas.atlas_revision());
        self.upload_instances(device, queue);

        let viewport = [target.size_pixels.0 as f32, target.size_pixels.1 as f32, 0.0, 0.0];

        queue.write_buffer(&self.textures.viewport_buffer, 0, bytemuck::cast_slice(&viewport));
        self.encode_pass(encoder, &target, list);
    }

    fn upload_instances(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        let needed_capacity = self.batch.instances.len() as u64;
        if needed_capacity == 0 {
            return;
        }

        if needed_capacity > self.instance_capacity {
            self.instance_capacity = needed_capacity.next_power_of_two();
            self.instance_buffer = created_instance_buffer(device, self.instance_capacity);
        }

        queue.write_buffer(&self.instance_buffer, 0, bytemuck::cast_slice(&self.batch.instances));
    }

    fn encode_pass(&self, encoder: &mut wgpu::CommandEncoder, target: &InterfaceSurfaceTarget, list: &DrawList) {
        let load = match list.background {
            Some(background) => wgpu::LoadOp::Clear(self.colour_space.clear_colour(background)),
            None => wgpu::LoadOp::Load,
        };
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("interface painter"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: target.view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        if self.batch.segments.is_empty() {
            return;
        }

        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.textures.bind_group, &[]);
        pass.set_vertex_buffer(0, self.instance_buffer.slice(..));

        let mut bound_picture = None;

        pass.set_bind_group(1, self.pictures.bind_group(None), &[]);

        for segment in &self.batch.segments {
            let scissor = segment.scissor;
            let width = scissor.width.min(target.size_pixels.0.saturating_sub(scissor.x));
            let height = scissor.height.min(target.size_pixels.1.saturating_sub(scissor.y));
            if width == 0 || height == 0 {
                continue;
            }

            if segment.picture.is_some() && segment.picture != bound_picture {
                pass.set_bind_group(1, self.pictures.bind_group(segment.picture), &[]);
                bound_picture = segment.picture;
            }

            pass.set_scissor_rect(scissor.x, scissor.y, width, height);
            pass.draw(0..4, segment.instances.clone());
        }
    }
}

fn created_instance_buffer(device: &wgpu::Device, capacity: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("interface painter instances"),
        size: capacity * PaintInstance::BYTE_SIZE,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
