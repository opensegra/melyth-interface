use std::sync::Arc;

use melyth_action_values::mask::data_block::MaskOverlayMode;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::draw_list::{DrawItem, PictureId, PictureMark};
use melyth_interface_draw::point_rect::PointRect;

use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;

const LONGEST_SIDE_PIXELS: u32 = 1024;
const MASK_PICTURE_FLAG: u64 = 3 << 62;
const COMBINED_FLAG: u64 = 1 << 61;
const HEIGHT_SHIFT: u32 = 24;
const REVISION_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const REVISION_PRIME: u64 = 0x0000_0100_0000_01b3;

#[derive(Clone, Debug, PartialEq)]
pub struct MaskOverlayPicture {
    pub id: PictureId,
    pub revision: u64,
    pub width_pixels: u32,
    pub height_pixels: u32,
    pub has_alpha: bool,
    pub rgba: Arc<[u8]>,
}

pub fn overlay_size(frame: [u32; 2]) -> [u32; 2] {
    let longest = frame[0].max(frame[1]);
    if longest <= LONGEST_SIDE_PIXELS {
        return frame;
    }

    let scale = f64::from(LONGEST_SIDE_PIXELS) / f64::from(longest);

    frame.map(|side| ((f64::from(side) * scale).round() as u32).max(1))
}

fn texel_of(level: f32, mode: MaskOverlayMode) -> [u8; 4] {
    let byte = (level.clamp(0.0, 1.0) * 255.0).round() as u8;

    match mode {
        MaskOverlayMode::AlphaChannel => [byte, byte, byte, u8::MAX],
        MaskOverlayMode::Combined => [0, 0, 0, u8::MAX - byte],
    }
}

fn revision_of(texels: &[u8]) -> u64 {
    texels
        .as_chunks::<4>()
        .0
        .iter()
        .fold(REVISION_BASIS, |hash, texel| (hash ^ u64::from(u32::from_le_bytes(*texel))).wrapping_mul(REVISION_PRIME))
}

pub fn mask_overlay_picture(coverage: &[f32], size: [u32; 2], mode: MaskOverlayMode) -> Option<MaskOverlayPicture> {
    let width = size[0] as usize;
    if width == 0 || coverage.is_empty() || coverage.len() != width * size[1] as usize {
        return None;
    }

    let rgba: Arc<[u8]> =
        coverage.chunks_exact(width).rev().flatten().flat_map(|level| texel_of(*level, mode)).collect();
    let mode_flag = if mode == MaskOverlayMode::Combined { COMBINED_FLAG } else { 0 };
    let id = MASK_PICTURE_FLAG | mode_flag | (u64::from(size[1]) << HEIGHT_SHIFT) | u64::from(size[0]);

    Some(MaskOverlayPicture {
        id: PictureId(id),
        revision: revision_of(&rgba),
        width_pixels: size[0],
        height_pixels: size[1],
        has_alpha: mode == MaskOverlayMode::Combined,
        rgba,
    })
}

pub fn mask_overlay_mark(shown: &MaskCanvasShown, rect: PointRect) -> Option<DrawItem> {
    let overlay = shown.overlay.as_ref().filter(|_| shown.shows_overlay)?;
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return None;
    }

    let tint = Rgba::new(1.0, 1.0, 1.0, shown.overlay_opacity());

    Some(DrawItem::Picture(PictureMark { rect, picture: overlay.id, tint }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_frame_is_rasterized_at_the_longest_side() {
        assert_eq!(overlay_size([1920, 1080]), [1024, 576]);
        assert_eq!(overlay_size([640, 480]), [640, 480]);
    }

    #[test]
    fn the_rows_are_turned_top_first_and_combined_darkens_what_the_mask_leaves_out() {
        let coverage = [1.0, 0.0, 0.0, 0.0];
        let alpha = mask_overlay_picture(&coverage, [2, 2], MaskOverlayMode::AlphaChannel)
            .unwrap_or_else(|| panic!("the coverage has every pixel"));
        let combined = mask_overlay_picture(&coverage, [2, 2], MaskOverlayMode::Combined)
            .unwrap_or_else(|| panic!("the coverage has every pixel"));

        assert_eq!(alpha.rgba[8..12], [255, 255, 255, 255]);
        assert_eq!(alpha.rgba[0..4], [0, 0, 0, 255]);
        assert_eq!(combined.rgba[8..12], [0, 0, 0, 0]);
        assert_eq!(combined.rgba[0..4], [0, 0, 0, 255]);
        assert_ne!(alpha.id, combined.id);
    }

    #[test]
    fn a_changed_mask_keeps_its_picture_and_changes_the_revision() {
        let first = mask_overlay_picture(&[0.0, 1.0], [2, 1], MaskOverlayMode::AlphaChannel);
        let second = mask_overlay_picture(&[1.0, 1.0], [2, 1], MaskOverlayMode::AlphaChannel);
        let (Some(first), Some(second)) = (first, second) else { panic!("both coverages have every pixel") };

        assert_eq!(first.id, second.id);
        assert_ne!(first.revision, second.revision);
        assert_eq!(mask_overlay_picture(&[0.0], [2, 1], MaskOverlayMode::AlphaChannel), None);
    }
}
