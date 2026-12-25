use crate::glyph_atlas::GlyphAtlas;
use melyth_interface_draw::draw_list::PictureId;

use crate::render_interface_painter::colour_space::TargetColourSpace;
use crate::render_interface_painter::interface_painter::InterfacePainter;
use crate::render_interface_painter::paint_batch::PaintSources;

impl InterfacePainter {
    pub fn paint_sources(&self) -> PaintSources<'_> {
        PaintSources { icons: &self.icons, pictures: &self.pictures }
    }

    pub fn last_instance_count(&self) -> usize {
        self.batch.instances.len()
    }

    pub fn colour_space(&self) -> TargetColourSpace {
        self.colour_space
    }

    pub fn prepare_retained_frame(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        atlas: &GlyphAtlas,
        size_pixels: (u32, u32),
    ) {
        let viewport = [size_pixels.0 as f32, size_pixels.1 as f32, 0.0, 0.0];

        self.textures.upload_glyph_atlas(device, queue, atlas.atlas_pixels(), atlas.atlas_revision());
        queue.write_buffer(&self.textures.viewport_buffer, 0, bytemuck::cast_slice(&viewport));
    }

    pub fn bind_retained_pass(&self, pass: &mut wgpu::RenderPass<'_>, instances: &wgpu::Buffer) {
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &self.textures.bind_group, &[]);
        pass.set_bind_group(1, self.pictures.bind_group(None), &[]);
        pass.set_vertex_buffer(0, instances.slice(..));
    }

    pub fn bind_retained_picture(&self, pass: &mut wgpu::RenderPass<'_>, picture: Option<PictureId>) {
        pass.set_bind_group(1, self.pictures.bind_group(picture), &[]);
    }
}
