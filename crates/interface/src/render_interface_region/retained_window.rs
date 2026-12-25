use std::collections::{BTreeSet, HashMap};

use crate::glyph_atlas::GlyphAtlas;
use crate::glyph_atlas::glyph_atlas_error::GlyphAtlasError;
use crate::render_interface_painter::interface_painter::InterfacePainter;
use crate::render_interface_painter::interface_painter_error::InterfacePainterError;
use crate::render_interface_painter::picture_textures::PicturePixels;
use crate::render_interface_painter::retained_region::RetainedRegion;
use crate::screen::paint_group::{PaintGroupId, ScreenPaint};
use melyth_interface_draw::draw_list::{DrawItem, DrawList, PictureId};
use melyth_interface_draw::point_rect::PointRect;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_render::renderer_core_viewport_new::gpu::{Gpu, shared_context};
use melyth_render::renderer_core_viewport_new::window_surface::WindowSurface;
use melyth_render_core::gpu_core::display_space::DisplaySpace;
use melyth_render_core::gpu_core::mapped_buffer_read::read_mapped_buffer;
use melyth_render_core::interface_icons::brush_previews::{BRUSH_PREVIEW_PICTURE_BASE, brush_preview_pixels};
use melyth_render_core::interface_icons::icon_set::drawn_icon_revision;

use crate::render_interface_region::half_float_pixels::byte_from_half;
use melyth_render::renderer_core_viewport_new::window_surface::SurfaceFrame;

const SEE_THROUGH: Rgba = Rgba::new(0.0, 0.0, 0.0, 0.0);
const SHOT_WIDGET: u64 = 0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RegionAlpha {
    #[default]
    Opaque,
    PostMultiplied,
}

pub struct SeeThroughSurface {
    surface: wgpu::Surface<'static>,
    config: wgpu::SurfaceConfiguration,
}

impl SeeThroughSurface {
    fn new(surface: wgpu::Surface<'static>, width: u32, height: u32) -> Option<(Self, Gpu)> {
        let context = shared_context()?;
        let caps = surface.get_capabilities(&context.adapter);
        let (format, color_space) = match DisplaySpace::encoded_extended_format(&caps) {
            Some(extended) => (extended, wgpu::SurfaceColorSpace::ExtendedSrgb),
            None => {
                let standard = caps
                    .formats
                    .iter()
                    .copied()
                    .find(|candidate| candidate.is_srgb())
                    .or(caps.formats.first().copied())?;

                (standard, DisplaySpace::for_surface(&caps, standard).surface_color_space())
            }
        };
        let mut config = surface.get_default_config(&context.adapter, width.max(1), height.max(1))?;

        config.format = format;
        config.color_space = color_space;
        config.present_mode = wgpu::PresentMode::Fifo;
        config.desired_maximum_frame_latency = 1;
        config.alpha_mode = if caps.alpha_modes.contains(&wgpu::CompositeAlphaMode::PostMultiplied) {
            wgpu::CompositeAlphaMode::PostMultiplied
        } else {
            wgpu::CompositeAlphaMode::Auto
        };
        config.usage |= caps.usages & wgpu::TextureUsages::COPY_DST;
        surface.configure(&context.gpu.device, &config);

        Some((Self { surface, config }, context.gpu.clone()))
    }

    fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        let (width, height) = (width.max(1), height.max(1));
        if (width, height) == (self.config.width, self.config.height) {
            return;
        }

        (self.config.width, self.config.height) = (width, height);
        self.surface.configure(&gpu.device, &self.config);
    }

    fn next_texture(&mut self, gpu: &Gpu) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                Some(texture)
            }
            wgpu::CurrentSurfaceTexture::Outdated | wgpu::CurrentSurfaceTexture::Lost => {
                self.surface.configure(&gpu.device, &self.config);

                self.taken_texture()
            }
            _ => None,
        }
    }

    fn taken_texture(&mut self) -> Option<wgpu::SurfaceTexture> {
        match self.surface.get_current_texture() {
            wgpu::CurrentSurfaceTexture::Success(texture) | wgpu::CurrentSurfaceTexture::Suboptimal(texture) => {
                Some(texture)
            }
            _ => None,
        }
    }
}

enum ShownFrame {
    Window(SurfaceFrame),
    SeeThrough(wgpu::SurfaceTexture),
}

pub enum RegionTarget {
    Window(WindowSurface),
    SeeThrough(SeeThroughSurface),
}

impl RegionTarget {
    fn size(&self) -> (u32, u32) {
        match self {
            RegionTarget::Window(window) => window.size(),
            RegionTarget::SeeThrough(see_through) => (see_through.config.width, see_through.config.height),
        }
    }

    fn takes_copies(&self) -> bool {
        match self {
            RegionTarget::Window(window) => window.takes_copies(),
            RegionTarget::SeeThrough(see_through) => see_through.config.usage.contains(wgpu::TextureUsages::COPY_DST),
        }
    }

    fn format(&self) -> wgpu::TextureFormat {
        match self {
            RegionTarget::Window(window) => window.format(),
            RegionTarget::SeeThrough(see_through) => see_through.config.format,
        }
    }

    fn resize(&mut self, gpu: &Gpu, width: u32, height: u32) {
        match self {
            RegionTarget::Window(window) => {
                window.resize(gpu, width, height);
            }
            RegionTarget::SeeThrough(see_through) => see_through.resize(gpu, width, height),
        }
    }
}

pub struct RetainedWindow {
    window: RegionTarget,
    gpu: Gpu,
    painter: InterfacePainter,
    atlas: GlyphAtlas,
    pixels_per_point: f32,
    packed_pictures: PackedPictures,
    retained: Option<RetainedRegion>,
    retained_groups: BTreeSet<PaintGroupId>,
    owes_presentation: bool,
}

impl RetainedWindow {
    pub fn new(
        surface: wgpu::Surface<'static>,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
        font_bytes: &[u8],
    ) -> Option<Self> {
        Self::with_alpha(surface, width_points, height_points, pixels_per_point, font_bytes, RegionAlpha::Opaque)
    }

    pub fn with_alpha(
        surface: wgpu::Surface<'static>,
        width_points: f32,
        height_points: f32,
        pixels_per_point: f32,
        font_bytes: &[u8],
        alpha: RegionAlpha,
    ) -> Option<Self> {
        let (width, height) = pixel_size(width_points, height_points, pixels_per_point);
        let (window, gpu) = match alpha {
            RegionAlpha::Opaque => {
                WindowSurface::new(surface, width, height).map(|(window, gpu)| (RegionTarget::Window(window), gpu))?
            }
            RegionAlpha::PostMultiplied => SeeThroughSurface::new(surface, width, height)
                .map(|(see_through, gpu)| (RegionTarget::SeeThrough(see_through), gpu))?,
        };
        let painter = InterfacePainter::new(&gpu.device, window.format());
        let atlas = GlyphAtlas::new(font_bytes, pixels_per_point).ok()?;

        Some(Self {
            window,
            gpu,
            painter,
            atlas,
            pixels_per_point,
            packed_pictures: PackedPictures::default(),
            retained: None,
            retained_groups: BTreeSet::new(),
            owes_presentation: false,
        })
    }

    pub fn atlas(&mut self) -> &mut GlyphAtlas {
        &mut self.atlas
    }

    pub fn set_icon_atlas(
        &mut self,
        rgba_pixels: &[u8],
        width: u32,
        height: u32,
        icons: HashMap<String, [f32; 4]>,
    ) -> Result<(), InterfacePainterError> {
        self.painter.set_icon_atlas(&self.gpu.device, &self.gpu.queue, rgba_pixels, width, height, icons)
    }

    pub fn take_missing_icons(&mut self) -> Vec<String> {
        self.painter.take_missing_icons()
    }

    pub fn set_monospace_font(&mut self, font_bytes: &[u8]) -> Result<(), GlyphAtlasError> {
        self.atlas.set_monospace_font(font_bytes)
    }

    pub fn set_picture(
        &mut self,
        picture: PictureId,
        rgba_pixels: &[u8],
        width: u32,
        height: u32,
        shows_transparency: bool,
    ) -> Result<(), InterfacePainterError> {
        let pixels = PicturePixels { rgba: rgba_pixels, width, height, shows_transparency };

        self.painter.set_picture(&self.gpu.device, &self.gpu.queue, picture, pixels)
    }

    pub fn forget_picture(&mut self, picture: PictureId) {
        self.painter.forget_picture(picture);
    }

    pub fn picture_revision(&self, picture: PictureId) -> Option<u64> {
        self.painter.picture_revision(picture)
    }

    pub fn set_picture_revision(&mut self, picture: PictureId, revision: u64) {
        self.painter.set_picture_revision(picture, revision);
    }

    pub fn take_missing_pictures(&mut self) -> Vec<PictureId> {
        self.painter.take_missing_pictures()
    }

    pub fn resize(&mut self, width_points: f32, height_points: f32, pixels_per_point: f32) -> bool {
        let (width, height) = pixel_size(width_points, height_points, pixels_per_point);

        self.window.resize(&self.gpu, width, height);

        if pixels_per_point == self.pixels_per_point {
            if let Some(retained) = self.retained.as_mut() {
                retained.resized(&self.gpu.device, self.window.size());
            }

            return true;
        }

        self.retained = None;
        self.retained_groups.clear();
        self.pixels_per_point = pixels_per_point;
        self.atlas.set_pixels_per_point(pixels_per_point);

        false
    }

    pub fn show_again(&mut self) {
        self.owes_presentation = true;
    }

    pub fn owes_presentation(&self) -> bool {
        self.owes_presentation
    }

    pub fn paints_retained(&self) -> bool {
        self.window.takes_copies()
    }

    pub fn paint_retained(&mut self, paint: &ScreenPaint, background: Rgba) -> bool {
        let size = self.window.size();
        let retained = self.retained.get_or_insert_with(|| {
            RetainedRegion::new(&self.gpu.device, self.window.format(), size, self.pixels_per_point, background)
        });
        let shown: BTreeSet<PaintGroupId> = paint.shown.iter().copied().collect();

        for gone in self.retained_groups.difference(&shown) {
            retained.remove_widget(gone.0);
        }

        for group in &paint.changed {
            upload_packed_pictures(&mut self.painter, &self.gpu, &mut self.packed_pictures, &group.items);
            retained.set_widget(group.id.0, &group.items, group.bounds, &self.painter, &mut self.atlas);
        }

        self.retained_groups = shown;

        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());
        let frame =
            retained.render(&self.gpu.device, &self.gpu.queue, &mut encoder, &mut self.painter, &mut self.atlas);
        if !frame.painted && !self.owes_presentation {
            return false;
        }

        let shown_frame = match &mut self.window {
            RegionTarget::Window(window) => window.next_frame(&self.gpu).map(ShownFrame::Window),
            RegionTarget::SeeThrough(see_through) => see_through.next_texture(&self.gpu).map(ShownFrame::SeeThrough),
        };
        let extent = wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 };

        match shown_frame {
            Some(ShownFrame::Window(window_frame)) => {
                encoder.copy_texture_to_texture(
                    retained.surface().as_image_copy(),
                    window_frame.texture().as_image_copy(),
                    extent,
                );
                self.gpu.queue.submit([encoder.finish()]);
                WindowSurface::present(&self.gpu, window_frame);
                self.owes_presentation = false;

                true
            }
            Some(ShownFrame::SeeThrough(texture)) => {
                encoder.copy_texture_to_texture(
                    retained.surface().as_image_copy(),
                    texture.texture.as_image_copy(),
                    extent,
                );
                self.gpu.queue.submit([encoder.finish()]);
                self.gpu.queue.present(texture);
                self.owes_presentation = false;

                true
            }
            None => {
                self.gpu.queue.submit([encoder.finish()]);
                self.owes_presentation = true;

                false
            }
        }
    }

    pub fn painted_rgba(&mut self, list: &DrawList) -> Option<(Vec<u8>, u32, u32)> {
        upload_packed_pictures(&mut self.painter, &self.gpu, &mut self.packed_pictures, &list.items);

        let size = self.window.size();
        let background = list.background.unwrap_or(SEE_THROUGH);
        let mut shot = RetainedRegion::new(&self.gpu.device, self.window.format(), size, self.pixels_per_point, background);
        let whole = PointRect::new(0.0, 0.0, size.0 as f32 / self.pixels_per_point, size.1 as f32 / self.pixels_per_point);

        shot.set_widget(SHOT_WIDGET, &list.items, whole, &self.painter, &mut self.atlas);
        shot.damage_whole();

        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        shot.render(&self.gpu.device, &self.gpu.queue, &mut encoder, &mut self.painter, &mut self.atlas);
        self.gpu.queue.submit([encoder.finish()]);

        self.captured_rgba(shot.surface())
    }

    fn captured_rgba(&self, texture: &wgpu::Texture) -> Option<(Vec<u8>, u32, u32)> {
        let (width, height) = (texture.width(), texture.height());
        let half_floats = texture.format() == wgpu::TextureFormat::Rgba16Float;
        let pixel_bytes = if half_floats { 8 } else { 4 };
        let row_bytes =
            (width * pixel_bytes).div_ceil(wgpu::COPY_BYTES_PER_ROW_ALIGNMENT) * wgpu::COPY_BYTES_PER_ROW_ALIGNMENT;
        let buffer = self.gpu.device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("interface region capture"),
            size: u64::from(row_bytes * height),
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        let mut encoder = self.gpu.device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        encoder.copy_texture_to_buffer(
            texture.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &buffer,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row_bytes),
                    rows_per_image: Some(height),
                },
            },
            wgpu::Extent3d { width, height, depth_or_array_layers: 1 },
        );
        self.gpu.queue.submit([encoder.finish()]);

        let keeps_alpha = matches!(self.window, RegionTarget::SeeThrough(_));
        let blue_first =
            matches!(texture.format(), wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
        let pixels = read_mapped_buffer(&self.gpu.device, &buffer, |mapped| {
            let mut rgba = Vec::with_capacity((width * height * 4) as usize);

            for row in mapped.chunks(row_bytes as usize).take(height as usize) {
                if half_floats {
                    for channels in row[..(width * pixel_bytes) as usize].as_chunks::<8>().0 {
                        let alpha = if keeps_alpha { byte_from_half(channels[6], channels[7]) } else { 255 };

                        rgba.extend_from_slice(&[
                            byte_from_half(channels[0], channels[1]),
                            byte_from_half(channels[2], channels[3]),
                            byte_from_half(channels[4], channels[5]),
                            alpha,
                        ]);
                    }

                    continue;
                }

                for [first, green, third, alpha] in row[..(width * 4) as usize].as_chunks::<4>().0 {
                    let (red, blue) = if blue_first { (*third, *first) } else { (*first, *third) };

                    rgba.extend_from_slice(&[red, *green, blue, if keeps_alpha { *alpha } else { 255 }]);
                }
            }

            rgba
        })
        .ok()?;

        Some((pixels, width, height))
    }
}

#[derive(Default)]
struct PackedPictures {
    uploaded: BTreeSet<PictureId>,
    drawn_revision: u64,
}

fn upload_packed_pictures(
    painter: &mut InterfacePainter,
    gpu: &Gpu,
    packed_pictures: &mut PackedPictures,
    items: &[DrawItem],
) {
    let drawn_revision = drawn_icon_revision();

    if packed_pictures.drawn_revision != drawn_revision {
        packed_pictures.uploaded.clear();
        packed_pictures.drawn_revision = drawn_revision;
    }

    for draw_item in items {
        let DrawItem::Picture(mark) = draw_item else { continue };
        if mark.picture.0 < BRUSH_PREVIEW_PICTURE_BASE || packed_pictures.uploaded.contains(&mark.picture) {
            continue;
        }

        packed_pictures.uploaded.insert(mark.picture);
        let Ok(Some(preview)) = brush_preview_pixels(mark.picture.0) else { continue };

        let pixels = PicturePixels { rgba: &preview.rgba, width: preview.width, height: preview.height, shows_transparency: false };

        if painter.set_picture(&gpu.device, &gpu.queue, mark.picture, pixels).is_err() {
            packed_pictures.uploaded.remove(&mark.picture);
        }
    }
}

fn pixel_size(width_points: f32, height_points: f32, pixels_per_point: f32) -> (u32, u32) {
    (
        (width_points * pixels_per_point).round().max(1.0) as u32,
        (height_points * pixels_per_point).round().max(1.0) as u32,
    )
}
