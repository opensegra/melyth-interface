use melyth_interface_draw::draw_list::DrawList;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::render_interface_painter::interface_painter::InterfacePainter;
use melyth_interface::render_interface_painter::retained_region::RetainedRegion;
use melyth_interface_draw::point_rect::PointRect;

use crate::ui_shot_error::UiShotError;
use melyth_render_core::interface_icons::icon_atlas_pack::IconAtlas;

const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const ROW_ALIGNMENT_BYTES: u32 = 256;
const BYTES_PER_PIXEL: u32 = 4;
const SEE_THROUGH: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
const SHOT_WIDGET: u64 = 0;

pub struct PaintedPixels {
    pub rgba: Vec<u8>,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

impl PaintedPixels {
    pub fn top_rows(self, height_pixels: u32) -> Self {
        let kept = height_pixels.clamp(1, self.height_pixels);
        if kept == self.height_pixels {
            return self;
        }

        let row_bytes = (self.width_pixels * BYTES_PER_PIXEL) as usize;
        let mut rgba = self.rgba;

        rgba.truncate(row_bytes * kept as usize);

        Self { rgba, width_pixels: self.width_pixels, height_pixels: kept }
    }
}

pub struct HeadlessPainter {
    device: wgpu::Device,
    queue: wgpu::Queue,
    painter: InterfacePainter,
}

impl HeadlessPainter {
    pub fn created() -> Result<Self, UiShotError> {
        let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
            backends: wgpu::Backends::METAL,
            ..wgpu::InstanceDescriptor::new_without_display_handle()
        });
        let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))
            .map_err(|_unavailable| UiShotError::NoMetalAdapter)?;
        let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))
            .map_err(|refused| UiShotError::DeviceRefused { reason: refused.to_string() })?;
        let painter = InterfacePainter::new(&device, TARGET_FORMAT);

        Ok(Self { device, queue, painter })
    }

    pub fn adopt_icons(&mut self, icons: &IconAtlas) -> Result<(), UiShotError> {
        self.painter
            .set_icon_atlas(
                &self.device,
                &self.queue,
                &icons.rgba,
                icons.width_pixels,
                icons.height_pixels,
                icons.cells.clone(),
            )
            .map_err(|source| UiShotError::RefusedIconAtlas { source })
    }

    pub fn take_missing_icons(&mut self) -> Vec<String> {
        self.painter.take_missing_icons()
    }

    pub fn painted_pixels(
        &mut self,
        list: &DrawList,
        size_pixels: (u32, u32),
        pixels_per_point: f32,
        glyphs: &mut GlyphAtlas,
    ) -> Result<PaintedPixels, UiShotError> {
        let (width_pixels, height_pixels) = (size_pixels.0.max(1), size_pixels.1.max(1));
        let tight_row_bytes = width_pixels * BYTES_PER_PIXEL;
        let padded_row_bytes = tight_row_bytes.div_ceil(ROW_ALIGNMENT_BYTES) * ROW_ALIGNMENT_BYTES;
        let extent = wgpu::Extent3d { width: width_pixels, height: height_pixels, depth_or_array_layers: 1 };
        let background = list.background.unwrap_or(SEE_THROUGH);
        let mut shot =
            RetainedRegion::new(&self.device, TARGET_FORMAT, (width_pixels, height_pixels), pixels_per_point, background);
        let whole =
            PointRect::new(0.0, 0.0, width_pixels as f32 / pixels_per_point, height_pixels as f32 / pixels_per_point);
        let readback = self.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui-shots readback"),
            size: u64::from(padded_row_bytes) * u64::from(height_pixels),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder =
            self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("ui-shots") });

        shot.set_widget(SHOT_WIDGET, &list.items, whole, &self.painter, glyphs);
        shot.damage_whole();
        shot.render(&self.device, &self.queue, &mut encoder, &mut self.painter, glyphs);

        let texture = shot.surface();

        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &readback,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(padded_row_bytes),
                    rows_per_image: None,
                },
            },
            extent,
        );
        self.queue.submit([encoder.finish()]);
        readback.slice(..).map_async(wgpu::MapMode::Read, |_mapped| {});
        self.device
            .poll(wgpu::PollType::wait_indefinitely())
            .map_err(|waited| UiShotError::UnreadableTarget { reason: waited.to_string() })?;

        let mapped = readback
            .slice(..)
            .get_mapped_range()
            .map_err(|refused| UiShotError::UnreadableTarget { reason: refused.to_string() })?;
        let mut rgba = Vec::with_capacity((tight_row_bytes * height_pixels) as usize);

        for row in 0..height_pixels {
            let start = (row * padded_row_bytes) as usize;

            rgba.extend_from_slice(&mapped[start..start + tight_row_bytes as usize]);
        }

        Ok(PaintedPixels { rgba, width_pixels, height_pixels })
    }
}
