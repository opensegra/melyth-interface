use std::path::Path;

use crate::headless_painter::PaintedPixels;
use crate::ui_shot_error::UiShotError;

pub fn write_rgba_png(path: &Path, painted: &PaintedPixels) -> Result<(), UiShotError> {
    let mut bytes = Vec::new();
    let encoded = encoded_png(&mut bytes, painted);

    if let Err(source) = encoded {
        return Err(UiShotError::UnencodableShot { path: path.to_owned(), source });
    }

    std::fs::write(path, &bytes).map_err(|source| UiShotError::UnwritableShot { path: path.to_owned(), source })
}

fn encoded_png(bytes: &mut Vec<u8>, painted: &PaintedPixels) -> Result<(), png::EncodingError> {
    let mut encoder = png::Encoder::new(bytes, painted.width_pixels, painted.height_pixels);

    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);

    let mut writer = encoder.write_header()?;

    writer.write_image_data(&painted.rgba)?;

    writer.finish()
}

pub struct PictureRect {
    pub left_pixels: u32,
    pub top_pixels: u32,
    pub width_pixels: u32,
    pub height_pixels: u32,
}

struct DecodedPicture {
    bytes: Vec<u8>,
    width_pixels: u32,
    height_pixels: u32,
    line_size: usize,
    colour: png::ColorType,
    depth: png::BitDepth,
}

pub fn crop_png_file(path: &Path, rect: PictureRect, window_height_pixels: u32) -> Result<(), UiShotError> {
    let whole = decoded_png(path)?;
    let title_bar_pixels = whole.height_pixels.saturating_sub(window_height_pixels);
    let left = rect.left_pixels.min(whole.width_pixels);
    let top = (rect.top_pixels + title_bar_pixels).min(whole.height_pixels);
    let width = rect.width_pixels.min(whole.width_pixels - left);
    let height = rect.height_pixels.min(whole.height_pixels - top);

    if width == 0 || height == 0 {
        return Err(UiShotError::EmptyCrop { path: path.to_owned() });
    }

    let samples = whole.colour.samples();
    let mut cropped = Vec::with_capacity(width as usize * height as usize * samples);

    for row in 0..height {
        let starts = (top + row) as usize * whole.line_size + left as usize * samples;

        cropped.extend_from_slice(&whole.bytes[starts..starts + width as usize * samples]);
    }

    let mut bytes = Vec::new();
    let encoded = encoded_crop(&mut bytes, &cropped, width, height, whole.colour, whole.depth);

    if let Err(source) = encoded {
        return Err(UiShotError::UnencodableShot { path: path.to_owned(), source });
    }

    std::fs::write(path, &bytes).map_err(|source| UiShotError::UnwritableShot { path: path.to_owned(), source })
}

fn decoded_png(path: &Path) -> Result<DecodedPicture, UiShotError> {
    let opened =
        std::fs::File::open(path).map_err(|source| UiShotError::UnreadablePicture { path: path.to_owned(), source })?;
    let mut decoder = png::Decoder::new(std::io::BufReader::new(opened));

    decoder.set_transformations(png::Transformations::normalize_to_color8());

    let mut reader =
        decoder.read_info().map_err(|source| UiShotError::UndecodablePicture { path: path.to_owned(), source })?;
    let room = reader.output_buffer_size().ok_or_else(|| UiShotError::EmptyCrop { path: path.to_owned() })?;
    let mut bytes = vec![0_u8; room];
    let frame = reader
        .next_frame(&mut bytes)
        .map_err(|source| UiShotError::UndecodablePicture { path: path.to_owned(), source })?;

    Ok(DecodedPicture {
        width_pixels: frame.width,
        height_pixels: frame.height,
        line_size: frame.line_size,
        colour: frame.color_type,
        depth: frame.bit_depth,
        bytes,
    })
}

fn encoded_crop(
    bytes: &mut Vec<u8>,
    cropped: &[u8],
    width_pixels: u32,
    height_pixels: u32,
    colour: png::ColorType,
    depth: png::BitDepth,
) -> Result<(), png::EncodingError> {
    let mut encoder = png::Encoder::new(bytes, width_pixels, height_pixels);

    encoder.set_color(colour);
    encoder.set_depth(depth);

    let mut writer = encoder.write_header()?;

    writer.write_image_data(cropped)?;

    writer.finish()
}
