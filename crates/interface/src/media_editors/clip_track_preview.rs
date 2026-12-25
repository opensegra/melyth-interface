use glam::Vec2;
use melyth_action_values::tracking::tracker::marker::TrackingMarker;
use melyth_action_values::tracking::tracker::track::{TrackSettings, TrackingTrack};
use melyth_action_values::video_editing::tracking::movie_clip::{MovieClip, MovieClipSource};
use melyth_engine_session::preview_pictures::ClipPicture;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface_draw::draw_list::PictureId;

use crate::media_editors::media_area_settings::ClipPictureLook;
use crate::media_editors::melyth_media_editors_clip_content::{ClipPicturePixels, display_byte, pixel_in_look};
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_texts::{TemplateText, template_text};
use crate::region::clip_marker_rows::{active_marker_of, current_clip_frame};

const PREVIEW_SIDE_PIXELS: usize = 128;
const PREVIEW_SEED: u64 = 0x8422_2325_cbf2_9ce4;
const PREVIEW_PRIME: u64 = 0x100_0000_01b3;
const DISABLED_PIXEL: [u8; 4] = [179, 77, 77, 77];
const CROSS_MARK: [u8; 4] = [255, 255, 0, 255];
const CROSS_OUTLINE: [u8; 4] = [0, 0, 0, 255];
const CROSS_REACH: i32 = 10;
const CROSS_DASH_PIXELS: i32 = 3;

fn preview_look(settings: &TrackSettings) -> ClipPictureLook {
    ClipPictureLook {
        channels: [settings.use_red_channel, settings.use_green_channel, settings.use_blue_channel],
        grayscale: settings.use_grayscale_preview,
        muted: false,
    }
}

fn preview_id(
    clip: &MovieClip,
    (clip_frame, load): (i32, u64),
    track: &TrackingTrack,
    marker: &TrackingMarker,
) -> PictureId {
    let look = preview_look(&track.settings);
    let places = marker.pattern_corners.into_iter().chain([marker.position, track.offset]);
    let place_bits = places.flat_map(|place| [place.x.to_bits(), place.y.to_bits()]).map(u64::from);
    let flags = look.channels.into_iter().chain([look.grayscale, marker.disabled]).map(u64::from);
    let parts = [clip.id.0, clip_frame as i64 as u64, load].into_iter().chain(place_bits).chain(flags);

    PictureId(parts.fold(PREVIEW_SEED, |mixed, part| (mixed ^ part).wrapping_mul(PREVIEW_PRIME)))
}

fn pattern_point(corners: &[Vec2; 4], along: Vec2) -> Vec2 {
    let bottom = corners[0].lerp(corners[1], along.x);
    let top = corners[3].lerp(corners[2], along.x);

    bottom.lerp(top, along.y)
}

fn anchor_along(corners: &[Vec2; 4]) -> Option<Vec2> {
    let across = corners[1] - corners[0];
    let up = corners[3] - corners[0];
    let area = across.perp_dot(up);
    let to_anchor = -corners[0];

    (area.abs() > f32::EPSILON).then(|| Vec2::new(to_anchor.perp_dot(up) / area, across.perp_dot(to_anchor) / area))
}

fn sampled_pixel(loaded: &ClipPicture<'_>, frame_point: Vec2) -> [f32; 4] {
    let size = Vec2::new(loaded.width as f32, loaded.height as f32);
    let place = frame_point * size - Vec2::splat(0.5);
    let corner = place.floor();
    let along = place - corner;
    let weights = [
        (0.0, 0.0, (1.0 - along.x) * (1.0 - along.y)),
        (1.0, 0.0, along.x * (1.0 - along.y)),
        (0.0, 1.0, (1.0 - along.x) * along.y),
        (1.0, 1.0, along.x * along.y),
    ];
    let mut mixed = [0.0; 4];

    for (right, up, weight) in weights {
        let taken = (corner + Vec2::new(right, up)).clamp(Vec2::ZERO, size - Vec2::ONE);
        let start = (taken.y as usize * loaded.width + taken.x as usize) * 4;
        let Some(pixel) = loaded.rgba.get(start..start + 4) else { continue };

        for (total, channel) in mixed.iter_mut().zip(pixel) {
            *total += channel * weight;
        }
    }

    mixed
}

fn paint_cross(rgba: &mut [u8], anchor: Vec2) {
    let side = PREVIEW_SIDE_PIXELS as i32;
    let centre = (anchor * PREVIEW_SIDE_PIXELS as f32).floor().as_ivec2();
    let mut paint = |column: i32, row_up: i32, colour: [u8; 4]| {
        if !(0..side).contains(&column) || !(0..side).contains(&row_up) {
            return;
        }

        let start = ((side - 1 - row_up) * side + column) as usize * 4;

        rgba[start..start + 4].copy_from_slice(&colour);
    };

    for along in -CROSS_REACH..=CROSS_REACH {
        let dash = (along + CROSS_REACH) / CROSS_DASH_PIXELS;
        let colour = if dash % 2 == 1 { CROSS_MARK } else { CROSS_OUTLINE };

        paint(centre.x + along, centre.y, colour);
        paint(centre.x, centre.y + along, colour);
    }
}

fn pattern_pixels(loaded: &ClipPicture<'_>, track: &TrackingTrack, marker: &TrackingMarker) -> Vec<u8> {
    let look = preview_look(&track.settings);
    let anchor = marker.position + track.offset;
    let side = PREVIEW_SIDE_PIXELS as f32;
    let mut rgba = Vec::with_capacity(PREVIEW_SIDE_PIXELS * PREVIEW_SIDE_PIXELS * 4);

    for row in 0..PREVIEW_SIDE_PIXELS {
        for column in 0..PREVIEW_SIDE_PIXELS {
            let along = Vec2::new((column as f32 + 0.5) / side, 1.0 - (row as f32 + 0.5) / side);
            let pixel = sampled_pixel(loaded, anchor + pattern_point(&marker.pattern_corners, along));

            rgba.extend(pixel_in_look(&pixel, look).map(display_byte));
        }
    }
    if let Some(crossed) = anchor_along(&marker.pattern_corners) {
        paint_cross(&mut rgba, crossed);
    }

    rgba
}

fn load_of(loaded: Option<&ClipPicture<'_>>) -> u64 {
    loaded.map_or(0, |picture| picture.load)
}

pub fn track_preview_pixels(
    engine: &dyn SnapshotReads,
    is_uploaded: impl FnOnce(PictureId) -> bool,
) -> Option<ClipPicturePixels> {
    let clip = engine.editors_movie_clip()?;
    let clip_frame = current_clip_frame(engine, clip);
    let (track, marker) = active_marker_of(clip, clip_frame)?;
    let loaded = engine.clip_picture(clip.id, clip_frame).and_then(Result::ok);
    let picture = preview_id(clip, (clip_frame, load_of(loaded.as_ref())), track, marker);

    if is_uploaded(picture) {
        return None;
    }

    let rgba = if marker.disabled {
        DISABLED_PIXEL.repeat(PREVIEW_SIDE_PIXELS * PREVIEW_SIDE_PIXELS)
    } else {
        pattern_pixels(&loaded?, track, marker)
    };

    Some(ClipPicturePixels {
        picture,
        revision: picture.0,
        rgba,
        width_pixels: PREVIEW_SIDE_PIXELS as u32,
        height_pixels: PREVIEW_SIDE_PIXELS as u32,
    })
}

fn shown_file_name(clip: &MovieClip, clip_frame: i32) -> String {
    let name = clip.filepath.rsplit(['/', '\\']).next().unwrap_or_default();
    let (stem, extension) =
        name.rsplit_once('.').map_or((name, String::new()), |(stem, end)| (stem, format!(".{end}")));
    let head = stem.trim_end_matches(|letter: char| letter.is_ascii_digit());
    let digits = &stem[head.len()..];
    let Ok(first) = digits.parse::<i64>() else { return name.to_owned() };
    let number = first + i64::from(clip.file_frame_from_clip_frame(clip_frame)) - 1;

    format!("{head}{number:0width$}{extension}", width = digits.len())
}

fn samples_text(channels: u8, is_float: bool) -> String {
    let names = if channels == 4 { "RGBA" } else { "RGB" };
    let depth = if is_float { "float" } else { "byte" };

    format!(", {names} {depth}")
}

fn information_lines(clip: &MovieClip, clip_frame: i32, (samples, failed): (&str, bool)) -> Vec<String> {
    let [width, height] = clip.size;
    let is_sequence = clip.source == MovieClipSource::Sequence;
    let ending = if failed {
        ", failed to load".to_owned()
    } else if !is_sequence && clip.fps > 0.0 {
        format!("{samples}, {:.2} fps", clip.fps)
    } else {
        samples.to_owned()
    };
    let is_inside = clip_frame <= clip.frame_duration;
    let frame = if is_inside { clip_frame.to_string() } else { "-".to_owned() };
    let mut lines = vec![format!("{width} x {height}{ending}"), format!("Frame: {frame} / {}", clip.frame_duration)];

    if is_sequence {
        let name = if is_inside { shown_file_name(clip, clip_frame) } else { "-".to_owned() };

        lines.push(format!("File: {name}"));
    }

    lines
}

pub fn add_clip_frame_content(engine: &dyn SnapshotReads, clip: &MovieClip, content: &mut PropertiesContent) {
    let clip_frame = current_clip_frame(engine, clip);
    let loaded = engine.clip_picture(clip.id, clip_frame);
    let failed = loaded.as_ref().is_some_and(Result::is_err);
    let picture = loaded.and_then(Result::ok);
    let samples = picture.as_ref().map(|shown| samples_text(shown.channels, shown.is_float)).unwrap_or_default();
    let information = template_text(TemplateText::ClipInformationKey);
    let lines = information_lines(clip, clip_frame, (&samples, failed));

    content.computed_texts.extend(lines.into_iter().map(|line| (information.to_owned(), line)));

    if let Some((track, marker)) = active_marker_of(clip, clip_frame) {
        let preview = preview_id(clip, (clip_frame, load_of(picture.as_ref())), track, marker);

        content.pictures.push((template_text(TemplateText::TrackPreviewKey).to_owned(), preview.0));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sequence() -> MovieClip {
        MovieClip {
            filepath: "//shots/plate_0101.png".to_owned(),
            source: MovieClipSource::Sequence,
            size: [640, 360],
            frame_duration: 20,
            ..MovieClip::default()
        }
    }

    #[test]
    fn the_information_names_the_size_the_frame_and_the_file() {
        let float = samples_text(4, true);

        assert_eq!(
            information_lines(&sequence(), 3, (&float, false)),
            ["640 x 360, RGBA float", "Frame: 3 / 20", "File: plate_0103.png"]
        );
        assert_eq!(
            information_lines(&sequence(), 21, ("", true)),
            ["640 x 360, failed to load", "Frame: - / 20", "File: -"]
        );
    }

    #[test]
    fn a_movie_names_its_frame_rate() {
        let movie = MovieClip { source: MovieClipSource::Movie, fps: 23.976, ..sequence() };

        assert_eq!(
            information_lines(&movie, 1, (&samples_text(3, false), false)),
            ["640 x 360, RGB byte, 23.98 fps", "Frame: 1 / 20"]
        );
    }

    #[test]
    fn the_preview_samples_the_pattern_and_marks_its_anchor() {
        let marker = TrackingMarker::with_sizes(1, Vec2::splat(0.5), Vec2::splat(0.25), Vec2::splat(0.5));
        let rgba: Vec<f32> = [0.0, 1.0, 0.0, 1.0].repeat(16);
        let loaded = ClipPicture { width: 4, height: 4, rgba: &rgba, channels: 4, is_float: false, load: 1 };
        let pixels = pattern_pixels(&loaded, &TrackingTrack::default(), &marker);
        let pixel_at = |column: usize, row: usize| {
            let start = (row * PREVIEW_SIDE_PIXELS + column) * 4;

            [pixels[start], pixels[start + 1], pixels[start + 2], pixels[start + 3]]
        };

        assert_eq!(anchor_along(&marker.pattern_corners), Some(Vec2::splat(0.5)));
        assert_eq!(pixel_at(0, 0), [0, 255, 0, 255]);
        assert_ne!(pixel_at(64, 63), [0, 255, 0, 255]);
    }
}
