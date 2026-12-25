use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use melyth_foundation::interface_theme::reference_themes::reference_theme;
use melyth_foundation::interface_theme::theme_choice::ThemeShade;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::render_interface_region::retained_window::{RegionAlpha, RetainedWindow};
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::PointRect;
use melyth_render::renderer_core_viewport_new::gpu::shared_context;
use thiserror::Error;

use crate::detached_layer::DetachedLayer;
use crate::interface_component::{InterfaceComponent, PaintContext};
use melyth_interface::glyph_atlas::glyph_atlas_error::GlyphAtlasError;

#[derive(Debug, Error)]
pub enum ComponentShotError {
    #[error("this machine has no GPU the interface can draw on")]
    NoGpu,
    #[error("the detached layer gave no drawing surface")]
    NoSurface,
    #[error("the painter could not be built for a {width} by {height} point surface")]
    NoPainter { width: f32, height: f32 },
    #[error("the painted component read back no pixels")]
    NoPixels,
    #[error("the shot could not be written: {0}")]
    NotWritten(#[from] std::io::Error),
    #[error("the shot could not be encoded: {0}")]
    NotEncoded(#[from] png::EncodingError),
    #[error("the interface font could not be read: {0}")]
    NoFont(#[from] GlyphAtlasError),
}

pub type PaintedPixels = (Vec<u8>, u32, u32);

pub fn offscreen_surface_with_alpha(
    width_points: f32,
    height_points: f32,
    pixels_per_point: f32,
) -> Result<(RetainedWindow, DetachedLayer), ComponentShotError> {
    let context = shared_context().ok_or(ComponentShotError::NoGpu)?;
    let layer = DetachedLayer::sized(width_points, height_points, pixels_per_point);
    let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer.pointer());
    let drawn = unsafe { context.instance.create_surface_unsafe(target) }.map_err(|_| ComponentShotError::NoSurface)?;
    let painter = RetainedWindow::with_alpha(
        drawn,
        width_points,
        height_points,
        pixels_per_point,
        INTERFACE_FONT_BYTES,
        RegionAlpha::PostMultiplied,
    )
    .ok_or(ComponentShotError::NoPainter { width: width_points, height: height_points })?;

    Ok((painter, layer))
}

pub fn offscreen_surface(
    width_points: f32,
    height_points: f32,
    pixels_per_point: f32,
) -> Result<(RetainedWindow, DetachedLayer), ComponentShotError> {
    let context = shared_context().ok_or(ComponentShotError::NoGpu)?;
    let layer = DetachedLayer::sized(width_points, height_points, pixels_per_point);
    let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer.pointer());
    let drawn = unsafe { context.instance.create_surface_unsafe(target) }.map_err(|_| ComponentShotError::NoSurface)?;
    let painter = RetainedWindow::new(drawn, width_points, height_points, pixels_per_point, INTERFACE_FONT_BYTES)
        .ok_or(ComponentShotError::NoPainter { width: width_points, height: height_points })?;

    Ok((painter, layer))
}

pub fn painted_component<Shown: InterfaceComponent>(
    properties: &Shown::Properties,
    shade: ThemeShade,
    width_points: f32,
    height_points: f32,
    pixels_per_point: f32,
) -> Result<PaintedPixels, ComponentShotError> {
    let context = shared_context().ok_or(ComponentShotError::NoGpu)?;
    let layer = DetachedLayer::sized(width_points, height_points, pixels_per_point);
    let target = wgpu::SurfaceTargetUnsafe::CoreAnimationLayer(layer.pointer());
    let surface =
        unsafe { context.instance.create_surface_unsafe(target) }.map_err(|_| ComponentShotError::NoSurface)?;
    let mut painter = RetainedWindow::new(surface, width_points, height_points, pixels_per_point, INTERFACE_FONT_BYTES)
        .ok_or(ComponentShotError::NoPainter { width: width_points, height: height_points })?;

    let theme = reference_theme(shade);
    let mut atlas = GlyphAtlas::new(INTERFACE_FONT_BYTES, pixels_per_point)?;
    let mut context = PaintContext { theme: &theme, atlas: &mut atlas, pixels_per_point };
    let inside = PointRect::new(0.0, 0.0, width_points, height_points);
    let layout = Shown::laid_out(properties, inside, &mut context);
    let mut list = DrawList::default();

    Shown::painted(properties, &layout, &mut context, &mut list);

    painter.painted_rgba(&list).ok_or(ComponentShotError::NoPixels)
}

pub fn written_shot(rgba: &[u8], width: u32, height: u32, into: &Path) -> Result<(), ComponentShotError> {
    write_png(rgba, width, height, BufWriter::new(File::create(into)?))
}

pub fn encoded_png(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, ComponentShotError> {
    let mut encoded = Vec::new();

    write_png(rgba, width, height, &mut encoded)?;

    Ok(encoded)
}

fn write_png(rgba: &[u8], width: u32, height: u32, into: impl Write) -> Result<(), ComponentShotError> {
    let mut encoder = png::Encoder::new(into, width, height);

    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);

    let mut writer = encoder.write_header()?;

    writer.write_image_data(rgba)?;

    Ok(())
}
