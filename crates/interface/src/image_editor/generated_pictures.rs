use crate::panels::scope_shape::ScopeCurve;
use melyth_interface_draw::draw_list::PictureId;
use melyth_foundation::interface_draw_list::rgba::Rgba;

use crate::image_editor::image_area_settings::{ImageAreaSettings, ScopeChannel};
use crate::image_editor::image_editor_shown::{HistogramShown, ScopesShown, WaveformModeShown};
use crate::image_editor::image_editor_snapshot::UvMeshShown;

const GENERATED_FLAG: u64 = 1 << 63;
const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;
const STRETCH_LONGEST_SIDE_PIXELS: f32 = 512.0;
const SMALLEST_TRIANGLE_AREA: f32 = 1e-12;

#[derive(Clone, Debug, PartialEq)]
pub struct GeneratedPicture {
    pub id: PictureId,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub rgba: Vec<u8>,
}

impl GeneratedPicture {
    fn of(width_pixels: u32, height_pixels: u32, rgba: Vec<u8>) -> Self {
        let hash = rgba
            .iter()
            .chain(width_pixels.to_le_bytes().iter())
            .fold(FNV_OFFSET_BASIS, |hash, byte| (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME));

        Self { id: PictureId(GENERATED_FLAG | (hash >> 1)), width_pixels, height_pixels, rgba }
    }
}

pub fn is_generated(picture: PictureId) -> bool {
    picture.0 & GENERATED_FLAG != 0
}

pub fn histogram_curves(histogram: &HistogramShown, channel: ScopeChannel) -> Vec<ScopeCurve> {
    let white = Rgba::new(1.0, 1.0, 1.0, 1.0);
    let red = Rgba::new(1.0, 0.2, 0.2, 1.0);
    let green = Rgba::new(0.2, 1.0, 0.2, 1.0);
    let blue = Rgba::new(0.3, 0.4, 1.0, 1.0);

    match channel {
        ScopeChannel::Luma => vec![ScopeCurve { heights: histogram.luma.clone(), colour: white }],
        ScopeChannel::Rgb => {
            vec![
                ScopeCurve { heights: histogram.red.clone(), colour: red },
                ScopeCurve { heights: histogram.green.clone(), colour: green },
                ScopeCurve { heights: histogram.blue.clone(), colour: blue },
            ]
        }
        ScopeChannel::Red => vec![ScopeCurve { heights: histogram.red.clone(), colour: red }],
        ScopeChannel::Green => vec![ScopeCurve { heights: histogram.green.clone(), colour: green }],
        ScopeChannel::Blue => vec![ScopeCurve { heights: histogram.blue.clone(), colour: blue }],
        ScopeChannel::Alpha => vec![ScopeCurve { heights: histogram.alpha.clone(), colour: white }],
    }
}

fn density_picture(
    grids: &[&[f32]],
    columns: usize,
    rows: usize,
    colours: &[[f32; 3]],
    alpha: f32,
    side_by_side: bool,
) -> Option<GeneratedPicture> {
    if columns == 0 || rows == 0 || grids.is_empty() {
        return None;
    }

    let panels = if side_by_side { grids.len() } else { 1 };
    let width = columns * panels;
    let mut pixels = vec![0_u8; width * rows * 4];

    for (index, grid) in grids.iter().enumerate().filter(|(_, grid)| grid.len() == columns * rows) {
        let offset = if side_by_side { index * columns } else { 0 };
        let colour = colours[index.min(colours.len().saturating_sub(1))];

        for row in 0..rows {
            for column in 0..columns {
                let density = grid[row * columns + column];
                if density <= 0.0 {
                    continue;
                }

                let at = ((rows - 1 - row) * width + offset + column) * 4;
                let strength = (alpha + density).min(1.0);

                for channel in 0..3 {
                    let added = f32::from(pixels[at + channel]) + 255.0 * colour[channel] * strength;
                    pixels[at + channel] = added.min(255.0) as u8;
                }

                pixels[at + 3] = 255;
            }
        }
    }

    Some(GeneratedPicture::of(u32::try_from(width).ok()?, u32::try_from(rows).ok()?, pixels))
}

pub fn waveform_picture(scopes: &ScopesShown, settings: &ImageAreaSettings) -> Option<GeneratedPicture> {
    let mode = settings.waveform_mode;
    let grids: Vec<&[f32]> =
        scopes.waveform.iter().map(Vec::as_slice).take(if mode == WaveformModeShown::Luma { 1 } else { 3 }).collect();
    let colours: &[[f32; 3]] = match mode {
        WaveformModeShown::Luma => &[[1.0, 1.0, 1.0]],
        WaveformModeShown::Rgb | WaveformModeShown::RgbParade => &[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
        _ => &[[1.0, 1.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]],
    };
    let side_by_side = !matches!(mode, WaveformModeShown::Luma | WaveformModeShown::Rgb);

    density_picture(
        &grids,
        scopes.waveform_columns,
        scopes.waveform_rows,
        colours,
        settings.waveform_alpha,
        side_by_side,
    )
}

pub fn vectorscope_picture(scopes: &ScopesShown, settings: &ImageAreaSettings) -> Option<GeneratedPicture> {
    density_picture(
        &[scopes.vectorscope.as_slice()],
        scopes.vectorscope_side,
        scopes.vectorscope_side,
        &[[1.0, 1.0, 1.0]],
        settings.vectorscope_alpha,
        false,
    )
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct UvBounds {
    pub low: [f32; 2],
    pub high: [f32; 2],
}

fn stretch_bounds(meshes: &[UvMeshShown]) -> Option<UvBounds> {
    let mut bounds: Option<UvBounds> = None;

    for mesh in meshes.iter().filter(|mesh| mesh.stretch_colours.len() == mesh.uvs.len()) {
        for uv in &mesh.uvs {
            bounds = Some(match bounds {
                Some(found) => UvBounds {
                    low: [found.low[0].min(uv[0]), found.low[1].min(uv[1])],
                    high: [found.high[0].max(uv[0]), found.high[1].max(uv[1])],
                },
                None => UvBounds { low: *uv, high: *uv },
            });
        }
    }

    bounds.filter(|found| found.high[0] > found.low[0] && found.high[1] > found.low[1])
}

fn fill_triangle(corners: [[f32; 2]; 3], colours: [[f32; 3]; 3], pixels: &mut [u8], width: usize, height: usize) {
    let [first, second, third] = corners;
    let area = (second[0] - first[0]) * (third[1] - first[1]) - (third[0] - first[0]) * (second[1] - first[1]);
    if area.abs() <= SMALLEST_TRIANGLE_AREA {
        return;
    }

    let low_x = first[0].min(second[0]).min(third[0]).floor().max(0.0) as usize;
    let low_y = first[1].min(second[1]).min(third[1]).floor().max(0.0) as usize;
    let high_x = (first[0].max(second[0]).max(third[0]).ceil() as usize).min(width.saturating_sub(1));
    let high_y = (first[1].max(second[1]).max(third[1]).ceil() as usize).min(height.saturating_sub(1));

    for row in low_y..=high_y {
        for column in low_x..=high_x {
            let sample = [column as f32 + 0.5, row as f32 + 0.5];
            let weight_first = ((second[0] - sample[0]) * (third[1] - sample[1])
                - (third[0] - sample[0]) * (second[1] - sample[1]))
                / area;
            let weight_second = ((third[0] - sample[0]) * (first[1] - sample[1])
                - (first[0] - sample[0]) * (third[1] - sample[1]))
                / area;
            let weight_third = 1.0 - weight_first - weight_second;
            if weight_first < 0.0 || weight_second < 0.0 || weight_third < 0.0 {
                continue;
            }

            let at = (row * width + column) * 4;

            for channel in 0..3 {
                let blended = weight_first * colours[0][channel]
                    + weight_second * colours[1][channel]
                    + weight_third * colours[2][channel];
                pixels[at + channel] = (blended.clamp(0.0, 1.0) * 255.0) as u8;
            }

            pixels[at + 3] = 255;
        }
    }
}

pub fn stretch_picture(meshes: &[UvMeshShown]) -> Option<(GeneratedPicture, UvBounds)> {
    let bounds = stretch_bounds(meshes)?;
    let span = [bounds.high[0] - bounds.low[0], bounds.high[1] - bounds.low[1]];
    let scale = STRETCH_LONGEST_SIDE_PIXELS / span[0].max(span[1]);
    let width = (span[0] * scale).ceil().max(1.0) as usize;
    let height = (span[1] * scale).ceil().max(1.0) as usize;
    let mut pixels = vec![0_u8; width * height * 4];
    let place = |uv: [f32; 2]| [(uv[0] - bounds.low[0]) * scale, (bounds.high[1] - uv[1]) * scale];

    for mesh in meshes.iter().filter(|mesh| mesh.stretch_colours.len() == mesh.uvs.len()) {
        let mut start = 0_usize;
        for count in &mesh.corner_counts {
            let count = *count as usize;

            for offset in 1..count.saturating_sub(1) {
                let corners = [start, start + offset, start + offset + 1];
                let (Some(first), Some(second), Some(third)) =
                    (mesh.uvs.get(corners[0]), mesh.uvs.get(corners[1]), mesh.uvs.get(corners[2]))
                else {
                    continue;
                };
                let (Some(colour_first), Some(colour_second), Some(colour_third)) = (
                    mesh.stretch_colours.get(corners[0]),
                    mesh.stretch_colours.get(corners[1]),
                    mesh.stretch_colours.get(corners[2]),
                ) else {
                    continue;
                };

                fill_triangle(
                    [place(*first), place(*second), place(*third)],
                    [*colour_first, *colour_second, *colour_third],
                    &mut pixels,
                    width,
                    height,
                );
            }

            start += count;
        }
    }

    let picture = GeneratedPicture::of(u32::try_from(width).ok()?, u32::try_from(height).ok()?, pixels);

    Some((picture, bounds))
}
