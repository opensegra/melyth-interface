use std::ops::Range;

use crate::glyph_atlas::GlyphAtlas;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::render_interface_painter::interface_painter::InterfacePainter;
use crate::render_interface_painter::paint_batch::{PaintBatch, PaintFrame};
use crate::render_interface_painter::paint_instance::PaintInstance;
use crate::render_interface_painter::pixel_clip::{PixelClip, PixelScissor};
use crate::render_interface_painter::retained_widgets::{BACKGROUND_SLOT, RetainedWidgets};

const BOUNDS_MARGIN_POINTS: f32 = 2.0;
const FIRST_INSTANCE_CAPACITY: u64 = 1024;
const STAGING_CHUNK_BYTES: u64 = 64 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RetainedFrame {
    pub painted: bool,
    pub uploaded_bytes: u64,
    pub widgets_drawn: u32,
    pub damage: Option<PixelScissor>,
}

pub struct RetainedRegion {
    pixels_per_point: f32,
    background: Rgba,
    format: wgpu::TextureFormat,
    surface: wgpu::Texture,
    surface_view: wgpu::TextureView,
    widgets: RetainedWidgets,
    instance_buffer: wgpu::Buffer,
    instance_capacity: u64,
    staging: wgpu::util::StagingBelt,
    scratch_batch: PaintBatch,
    scratch_list: DrawList,
}

impl RetainedRegion {
    pub fn new(
        device: &wgpu::Device,
        format: wgpu::TextureFormat,
        size_pixels: (u32, u32),
        pixels_per_point: f32,
        background: Rgba,
    ) -> RetainedRegion {
        let (surface, surface_view) = created_surface(device, format, size_pixels);

        RetainedRegion {
            pixels_per_point,
            background,
            format,
            surface,
            surface_view,
            widgets: RetainedWidgets::new(size_pixels),
            instance_buffer: created_instance_buffer(device, FIRST_INSTANCE_CAPACITY),
            instance_capacity: FIRST_INSTANCE_CAPACITY,
            staging: wgpu::util::StagingBelt::new(device.clone(), STAGING_CHUNK_BYTES),
            scratch_batch: PaintBatch::default(),
            scratch_list: DrawList::default(),
        }
    }

    pub fn surface(&self) -> &wgpu::Texture {
        &self.surface
    }

    pub fn widgets(&self) -> &RetainedWidgets {
        &self.widgets
    }

    pub fn pixels_per_point(&self) -> f32 {
        self.pixels_per_point
    }

    pub fn surface_bytes(&self) -> u64 {
        let bytes_per_pixel = self.surface.format().block_copy_size(None).unwrap_or(4);
        let (width, height) = self.widgets.size_pixels();

        u64::from(width) * u64::from(height) * u64::from(bytes_per_pixel)
    }

    pub fn take_missing_icons(&mut self) -> Vec<String> {
        std::mem::take(&mut self.scratch_batch.missing_icons).into_iter().collect()
    }

    pub fn instance_count(&self) -> usize {
        self.widgets.instance_count()
    }

    pub fn resized(&mut self, device: &wgpu::Device, size_pixels: (u32, u32)) {
        if size_pixels == self.widgets.size_pixels() {
            return;
        }

        (self.surface, self.surface_view) = created_surface(device, self.format, size_pixels);
        self.widgets.resized(size_pixels);
    }

    pub fn damage_whole(&mut self) {
        self.widgets.damage_whole();
    }

    pub fn set_widget(
        &mut self,
        widget: u64,
        items: &[DrawItem],
        bounds_points: PointRect,
        painter: &InterfacePainter,
        atlas: &mut GlyphAtlas,
    ) {
        let frame = self.paint_frame(painter);

        self.scratch_list.items.clear();
        self.scratch_list.items.extend_from_slice(items);
        self.scratch_batch.collect_list(&self.scratch_list, atlas, painter.paint_sources(), frame);

        let bounds = PixelClip::from_points(widen(bounds_points), self.pixels_per_point);

        self.widgets.set_widget(widget, &self.scratch_batch.instances, &self.scratch_batch.segments, bounds);
    }

    pub fn remove_widget(&mut self, widget: u64) {
        self.widgets.remove_widget(widget);
    }

    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        painter: &mut InterfacePainter,
        atlas: &mut GlyphAtlas,
    ) -> RetainedFrame {
        let Some(damage) = self.widgets.take_damage() else { return RetainedFrame::default() };

        self.write_background(damage.scissor, painter, atlas);

        let uploaded_bytes = self.upload_changed(device, encoder);

        self.staging.finish_and_recall_on_submit(encoder);

        painter.prepare_retained_frame(device, queue, atlas, self.widgets.size_pixels());

        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("retained interface region"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &self.surface_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: None,
            timestamp_writes: None,
            occlusion_query_set: None,
            multiview_mask: None,
        });
        let scissor = damage.scissor;

        painter.bind_retained_pass(&mut pass, &self.instance_buffer);
        pass.set_scissor_rect(scissor.x, scissor.y, scissor.width, scissor.height);
        pass.draw(0..4, BACKGROUND_SLOT..BACKGROUND_SLOT + 1);

        let (widgets_drawn, segments) = self.widgets.segments_in(&damage);

        for segment in segments {
            let clipped = segment.scissor;

            painter.bind_retained_picture(&mut pass, segment.picture);
            pass.set_scissor_rect(clipped.x, clipped.y, clipped.width, clipped.height);
            pass.draw(0..4, segment.instances.clone());
        }

        RetainedFrame { painted: true, uploaded_bytes, widgets_drawn, damage: Some(scissor) }
    }

    fn paint_frame(&self, painter: &InterfacePainter) -> PaintFrame {
        PaintFrame {
            size_pixels: self.widgets.size_pixels(),
            pixels_per_point: self.pixels_per_point,
            colour_space: painter.colour_space(),
        }
    }

    fn write_background(&mut self, scissor: PixelScissor, painter: &InterfacePainter, atlas: &mut GlyphAtlas) {
        let scale = self.pixels_per_point;
        let covered = PointRect::new(
            (scissor.x as f32 - 1.0) / scale,
            (scissor.y as f32 - 1.0) / scale,
            (scissor.width as f32 + 2.0) / scale,
            (scissor.height as f32 + 2.0) / scale,
        );
        let backdrop = DrawItem::RoundBox(RoundBox {
            rect: covered,
            radius_points: 0.0,
            corners: RoundedCorners::NONE,
            fill_top: self.background,
            fill_bottom: self.background,
            outline: self.background,
            emboss: None,
        });

        self.scratch_list.items.clear();
        self.scratch_list.items.push(backdrop);
        self.scratch_batch.collect_list(&self.scratch_list, atlas, painter.paint_sources(), self.paint_frame(painter));

        if let Some(instance) = self.scratch_batch.instances.first() {
            self.widgets.set_background(*instance);
        }
    }

    fn staged_write(&mut self, encoder: &mut wgpu::CommandEncoder, written: Range<u32>) -> u64 {
        let offset_bytes = u64::from(written.start) * PaintInstance::BYTE_SIZE;
        let bytes: &[u8] =
            bytemuck::cast_slice(&self.widgets.instances()[written.start as usize..written.end as usize]);
        let Some(size) = wgpu::BufferSize::new(bytes.len() as u64) else { return 0 };

        self.staging.write_buffer(encoder, &self.instance_buffer, offset_bytes, size).copy_from_slice(bytes);

        size.get()
    }

    fn upload_changed(&mut self, device: &wgpu::Device, encoder: &mut wgpu::CommandEncoder) -> u64 {
        let needed = self.widgets.instance_count() as u64;

        if needed > self.instance_capacity {
            self.instance_capacity = needed.next_power_of_two();
            self.instance_buffer = created_instance_buffer(device, self.instance_capacity);
            self.widgets.change_every_instance();
        }

        self.widgets.take_uploads().into_iter().map(|range| self.staged_write(encoder, range)).sum()
    }
}

fn created_surface(
    device: &wgpu::Device,
    format: wgpu::TextureFormat,
    size_pixels: (u32, u32),
) -> (wgpu::Texture, wgpu::TextureView) {
    let surface = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("retained interface surface"),
        size: wgpu::Extent3d { width: size_pixels.0.max(1), height: size_pixels.1.max(1), depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let surface_view = surface.create_view(&wgpu::TextureViewDescriptor::default());

    (surface, surface_view)
}

fn widen(rect: PointRect) -> PointRect {
    PointRect::new(
        rect.x - BOUNDS_MARGIN_POINTS,
        rect.y - BOUNDS_MARGIN_POINTS,
        rect.width + 2.0 * BOUNDS_MARGIN_POINTS,
        rect.height + 2.0 * BOUNDS_MARGIN_POINTS,
    )
}

fn created_instance_buffer(device: &wgpu::Device, capacity: u64) -> wgpu::Buffer {
    device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("retained interface instances"),
        size: capacity * PaintInstance::BYTE_SIZE,
        usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    })
}
