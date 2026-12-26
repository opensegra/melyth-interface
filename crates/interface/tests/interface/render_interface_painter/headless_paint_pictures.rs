use std::collections::HashMap;
use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::render_interface_painter::colour_space::TargetColourSpace;
use melyth_interface::render_interface_painter::interface_painter::{InterfacePainter, InterfaceSurfaceTarget};
use melyth_interface::render_interface_painter::paint_batch::{PaintBatch, PaintFrame, PaintSources};
use melyth_interface::render_interface_painter::picture_textures::{PicturePixels, PictureTextures};
use melyth_interface::render_interface_painter::pixel_clip::PixelClip;
use melyth_interface_draw::draw_list::{
    DrawItem, DrawList, FilledPolygon, IconMark, MaskedPictureMark, PictureId, PictureMark, PictureMask, RoundBox,
    RoundedCorners, StyledTextRun, TextFace, TextRun, TextStyle,
};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const TARGET_WIDTH: u32 = 256;
const TARGET_HEIGHT: u32 = 128;
const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const INTER_FONT: &[u8] = include_bytes!("../../../../../../melyth-engine/crates/io-formats/assets/fonts/Inter.ttf");
const MONOSPACE_FONT_PATH: &str = "/System/Library/Fonts/SFNSMono.ttf";
const BACKGROUND: [u8; 3] = [128, 128, 128];

fn requested_gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;

    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn target_texture(device: &wgpu::Device) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("picture test target"),
        size: wgpu::Extent3d { width: TARGET_WIDTH, height: TARGET_HEIGHT, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TARGET_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn painted_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    painter: &mut InterfacePainter,
    list: &DrawList,
    atlas: &mut GlyphAtlas,
) -> Option<Vec<u8>> {
    let texture = target_texture(device);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bytes_per_row = TARGET_WIDTH * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("picture test readback"),
        size: u64::from(bytes_per_row * TARGET_HEIGHT),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let target =
        InterfaceSurfaceTarget { view: &view, size_pixels: (TARGET_WIDTH, TARGET_HEIGHT), pixels_per_point: 1.0 };

    painter.paint_whole_list(device, queue, &mut encoder, target, list, atlas);
    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: None },
        },
        wgpu::Extent3d { width: TARGET_WIDTH, height: TARGET_HEIGHT, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |mapped| assert!(mapped.is_ok()));
    device.poll(wgpu::PollType::wait_indefinitely()).ok()?;

    Some(readback.slice(..).get_mapped_range().ok()?.to_vec())
}

fn assert_near(pixels: &[u8], (x, y): (u32, u32), expected: [u8; 3]) {
    let offset = ((y * TARGET_WIDTH + x) * 4) as usize;
    let found = [pixels[offset], pixels[offset + 1], pixels[offset + 2]];
    let close = found.iter().zip(expected).all(|(channel, wanted)| channel.abs_diff(wanted) <= 2);

    assert!(close, "pixel ({x}, {y}) is {found:?}, expected {expected:?} within 2");
}

fn picture_mark(rect: PointRect, picture: u64, tint: Rgba) -> DrawItem {
    DrawItem::Picture(PictureMark { rect, picture: PictureId(picture), tint })
}

fn solid_rgba(width: u32, height: u32, texel: [u8; 4]) -> Vec<u8> {
    texel.repeat((width * height) as usize)
}

fn label_run(origin: RegionPoint, text: &str) -> TextRun {
    TextRun {
        baseline_origin: origin,
        text: text.to_owned(),
        size_points: 13.0,
        colour: Rgba::grey(1.0),
        clip: None,
        style: TextStyle::Plain,
    }
}

#[test]
fn a_picture_is_tinted_clipped_kept_in_draw_order_and_shows_the_checker_under_alpha() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the picture test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).unwrap();
    let white =
        PicturePixels { rgba: &solid_rgba(4, 4, [255, 255, 255, 255]), width: 4, height: 4, shows_transparency: false };
    let clear =
        PicturePixels { rgba: &solid_rgba(2, 2, [255, 0, 0, 0]), width: 2, height: 2, shows_transparency: true };

    painter.set_picture(&device, &queue, PictureId(1), white).unwrap();
    painter.set_picture(&device, &queue, PictureId(2), clear).unwrap();

    let mut list = DrawList { background: Some(Rgba::grey(0.5)), items: Vec::new() };

    list.push(DrawItem::ClipPush(PointRect::new(10.0, 10.0, 60.0, 60.0)));
    list.push(picture_mark(PointRect::new(10.0, 10.0, 100.0, 40.0), 1, Rgba::new(0.0, 1.0, 0.0, 1.0)));
    list.push(DrawItem::ClipPop);
    list.push(DrawItem::RoundBox(RoundBox {
        rect: PointRect::new(40.0, 20.0, 10.0, 10.0),
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: Rgba::new(1.0, 0.0, 0.0, 1.0),
        fill_bottom: Rgba::new(1.0, 0.0, 0.0, 1.0),
        outline: Rgba::new(0.0, 0.0, 0.0, 0.0),
        emboss: None,
    }));
    list.push(picture_mark(PointRect::new(150.0, 10.0, 32.0, 32.0), 2, Rgba::grey(1.0)));
    list.push(picture_mark(PointRect::new(150.0, 60.0, 32.0, 32.0), 9, Rgba::grey(1.0)));

    let pixels = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas).unwrap();

    assert_near(&pixels, (20, 30), [0, 255, 0]);
    assert_near(&pixels, (65, 45), [0, 255, 0]);
    assert_near(&pixels, (80, 30), BACKGROUND);
    assert_near(&pixels, (45, 25), [255, 0, 0]);
    assert_near(&pixels, (152, 12), [51, 51, 51]);
    assert_near(&pixels, (160, 12), [38, 38, 38]);
    assert_near(&pixels, (160, 20), [51, 51, 51]);
    assert_near(&pixels, (160, 70), BACKGROUND);
    assert_eq!(painter.take_missing_pictures(), vec![PictureId(9)]);

    painter.forget_picture(PictureId(1));

    let forgotten = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas).unwrap();

    assert_near(&forgotten, (20, 30), BACKGROUND);
    assert_eq!(painter.take_missing_pictures(), vec![PictureId(1), PictureId(9)]);
}

#[test]
fn a_concave_polygon_fills_its_inside_and_leaves_its_notch() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the polygon test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).unwrap();
    let corners = [(10.0, 10.0), (90.0, 10.0), (90.0, 30.0), (30.0, 30.0), (30.0, 90.0), (10.0, 90.0)];
    let mut list = DrawList { background: Some(Rgba::grey(0.5)), items: Vec::new() };

    list.push(DrawItem::ClipPush(PointRect::new(0.0, 0.0, 256.0, 80.0)));
    list.push(DrawItem::Polygon(FilledPolygon {
        points: corners.iter().map(|(x, y)| RegionPoint { x: *x, y: *y }).collect(),
        colour: Rgba::new(0.0, 0.0, 1.0, 1.0),
    }));
    list.push(DrawItem::ClipPop);

    let pixels = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas).unwrap();

    assert_near(&pixels, (80, 20), [0, 0, 255]);
    assert_near(&pixels, (20, 70), [0, 0, 255]);
    assert_near(&pixels, (60, 60), BACKGROUND);
    assert_near(&pixels, (20, 85), BACKGROUND);
}

#[test]
fn a_cut_out_dims_the_picture_outside_its_polygon_and_a_loupe_shows_only_its_circle() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the masked picture test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).unwrap();
    let white =
        PicturePixels { rgba: &solid_rgba(4, 4, [255, 255, 255, 255]), width: 4, height: 4, shows_transparency: false };

    painter.set_picture(&device, &queue, PictureId(1), white).unwrap();

    let cut_out = [(20.0, 20.0), (80.0, 20.0), (80.0, 40.0), (40.0, 40.0), (40.0, 80.0), (20.0, 80.0)];
    let mut list = DrawList { background: Some(Rgba::grey(0.5)), items: Vec::new() };

    list.push(DrawItem::MaskedPicture(MaskedPictureMark {
        mark: PictureMark {
            rect: PointRect::new(10.0, 10.0, 100.0, 100.0),
            picture: PictureId(1),
            tint: Rgba::grey(1.0),
        },
        mask: PictureMask::Polygon(cut_out.iter().map(|(x, y)| RegionPoint { x: *x, y: *y }).collect()),
        outside_tint: Some(Rgba::new(1.0, 0.0, 0.0, 1.0)),
    }));
    list.push(DrawItem::MaskedPicture(MaskedPictureMark {
        mark: PictureMark {
            rect: PointRect::new(160.0, 24.0, 80.0, 80.0),
            picture: PictureId(1),
            tint: Rgba::grey(1.0),
        },
        mask: PictureMask::Circle { centre: RegionPoint { x: 200.0, y: 64.0 }, radius_points: 30.0 },
        outside_tint: None,
    }));

    let pixels = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas).unwrap();

    assert_near(&pixels, (30, 30), [255, 255, 255]);
    assert_near(&pixels, (70, 30), [255, 255, 255]);
    assert_near(&pixels, (30, 70), [255, 255, 255]);
    assert_near(&pixels, (60, 60), [255, 0, 0]);
    assert_near(&pixels, (100, 100), [255, 0, 0]);
    assert_near(&pixels, (5, 5), BACKGROUND);
    assert_near(&pixels, (200, 64), [255, 255, 255]);
    assert_near(&pixels, (220, 64), [255, 255, 255]);
    assert_near(&pixels, (164, 28), BACKGROUND);
    assert_near(&pixels, (236, 100), BACKGROUND);
    assert!(painter.take_missing_pictures().is_empty());

    let moved = list.items[1].moved_by(RegionPoint { x: 4.0, y: 6.0 });
    let DrawItem::MaskedPicture(moved) = moved else { panic!("a moved masked picture stays masked") };

    assert_eq!(moved.mark.rect, PointRect::new(164.0, 30.0, 80.0, 80.0));
    assert_eq!(moved.mask, PictureMask::Circle { centre: RegionPoint { x: 204.0, y: 70.0 }, radius_points: 30.0 });
    assert_eq!(list.items[0].shown_picture(), Some(PictureId(1)));
}

#[test]
fn monospace_text_measures_an_equal_advance_for_every_glyph() {
    let Ok(monospace_bytes) = std::fs::read(MONOSPACE_FONT_PATH) else {
        eprintln!("no system monospace font; skipping the monospace test");
        return;
    };

    let mut atlas = GlyphAtlas::new(INTER_FONT, 2.0).unwrap();

    atlas.set_monospace_font(&monospace_bytes).unwrap();

    let one_advance = atlas.measure_width_points_in(TextFace::Monospace, "i", 12.0);
    let narrow = atlas.measure_width_points_in(TextFace::Monospace, "iiiiiiii", 12.0);
    let wide = atlas.measure_width_points_in(TextFace::Monospace, "MMMMMMMM", 12.0);
    let mixed = atlas.measure_width_points_in(TextFace::Monospace, "fn x() {}", 12.0);

    assert!(one_advance > 0.0);
    assert!((narrow - 8.0 * one_advance).abs() < 0.01, "{narrow} vs {}", 8.0 * one_advance);
    assert!((wide - narrow).abs() < 0.01, "{wide} vs {narrow}");
    assert!((mixed - 9.0 * one_advance).abs() < 0.01, "{mixed} vs {}", 9.0 * one_advance);
    assert!(atlas.measure_width_points("iiiiiiii", 12.0) < atlas.measure_width_points("MMMMMMMM", 12.0));
}

#[test]
fn a_run_turned_three_quarters_reads_upward_from_its_baseline_origin() {
    let Some((device, _queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the rotated run test");
        return;
    };

    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).unwrap();
    let pictures = PictureTextures::created(&device, TargetColourSpace::EncodedByTarget);
    let icons = HashMap::new();
    let frame = PaintFrame {
        size_pixels: (TARGET_WIDTH, TARGET_HEIGHT * 2),
        pixels_per_point: 1.0,
        colour_space: TargetColourSpace::EncodedByTarget,
    };
    let run_width = atlas.measure_width_points("Sidebar", 13.0);
    let metrics = atlas.line_metrics(13.0);
    let mut bounds_for = |quarter_turns: u8| {
        let mut list = DrawList::default();

        list.push(DrawItem::StyledText(StyledTextRun {
            run: label_run(RegionPoint { x: 100.0, y: 120.0 }, "Sidebar"),
            face: TextFace::Interface,
            quarter_turns,
        }));

        let mut batch = PaintBatch::default();

        batch.collect_list(&list, &mut atlas, PaintSources { icons: &icons, pictures: &pictures }, frame);

        batch.instances.iter().fold(
            PixelClip { min_x: f32::MAX, min_y: f32::MAX, max_x: f32::MIN, max_y: f32::MIN },
            |bounds, instance| {
                let [min_x, min_y, max_x, max_y] = instance.shape_pixels;
                PixelClip {
                    min_x: bounds.min_x.min(min_x),
                    min_y: bounds.min_y.min(min_y),
                    max_x: bounds.max_x.max(max_x),
                    max_y: bounds.max_y.max(max_y),
                }
            },
        )
    };

    let upright = bounds_for(0);
    let upward = bounds_for(3);
    let downward = bounds_for(1);

    assert!((upright.max_x - upright.min_x - run_width).abs() < 2.0);
    assert!((upward.max_y - upward.min_y - (upright.max_x - upright.min_x)).abs() < 0.01);
    assert!((upward.max_x - upward.min_x - (upright.max_y - upright.min_y)).abs() < 0.01);
    assert!(upward.max_y <= 120.0 + 2.0 && upward.max_y >= 120.0 - 2.0, "upward ends at {}", upward.max_y);
    assert!(upward.min_y < 120.0 - run_width + 2.0, "upward starts at {}", upward.min_y);
    assert!(
        upward.min_x >= 100.0 - metrics.ascent_points - 1.0 && upward.max_x <= 100.0 + metrics.descent_points + 1.0
    );
    assert!(downward.min_y >= 120.0 - 2.0 && downward.max_y > 120.0 + run_width - 2.0);
    assert!(
        downward.max_x <= 100.0 + metrics.ascent_points + 1.0 && downward.min_x >= 100.0 - metrics.descent_points - 1.0
    );
}

#[test]
fn two_hundred_pictures_and_two_thousand_glyphs_paint_in_under_a_millisecond() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the picture timing test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 2.0).unwrap();
    let pixels = solid_rgba(8, 8, [200, 120, 40, 255]);

    for picture in 0..200 {
        let shown = PicturePixels { rgba: &pixels, width: 8, height: 8, shows_transparency: picture % 2 == 0 };
        painter.set_picture(&device, &queue, PictureId(picture), shown).unwrap();
    }

    let mut list = DrawList { background: Some(Rgba::grey(0.5)), items: Vec::new() };

    for picture in 0..200_u64 {
        let rect = PointRect::new((picture % 20) as f32 * 12.0, (picture / 20) as f32 * 12.0, 10.0, 10.0);
        list.push(picture_mark(rect, picture, Rgba::grey(1.0)));
    }

    for row in 0..100 {
        let origin = RegionPoint { x: 4.0, y: (row % 10) as f32 * 12.0 + 10.0 };
        list.push(DrawItem::Text(label_run(origin, "Location.Rotation.XY")));
    }

    let glyph_count: usize = list
        .items
        .iter()
        .map(|drawn| match drawn {
            DrawItem::Text(run) => run.text.chars().filter(|character| !character.is_whitespace()).count(),
            _ => 0,
        })
        .sum();
    let texture = target_texture(&device);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut frame_durations = Vec::new();

    for frame_index in 0..8 {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let target =
            InterfaceSurfaceTarget { view: &view, size_pixels: (TARGET_WIDTH, TARGET_HEIGHT), pixels_per_point: 2.0 };
        let started = Instant::now();

        painter.paint_whole_list(&device, &queue, &mut encoder, target, &list, &mut atlas);

        let elapsed = started.elapsed();

        queue.submit([encoder.finish()]);

        if frame_index > 0 {
            frame_durations.push(elapsed);
        }
    }

    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
    frame_durations.sort();

    let median = frame_durations[frame_durations.len() / 2];
    let slowest = frame_durations.last().copied().unwrap_or_default();

    eprintln!(
        "200 pictures and {glyph_count} glyphs paint in {:.3} ms median, {:.3} ms slowest after the first frame",
        median.as_secs_f64() * 1000.0,
        slowest.as_secs_f64() * 1000.0
    );
    assert!(painter.take_missing_pictures().is_empty());
    assert!(glyph_count >= 2000);
    assert!(slowest < Duration::from_millis(1), "painting took {slowest:?} in the slowest frame");
}

#[test]
fn a_dark_tint_darkens_the_white_of_an_icon_and_keeps_its_green_green() {
    let Some((device, queue)) = requested_gpu() else { return };
    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).expect("the font reads");
    let mut texels = Vec::new();

    for _row in 0..8 {
        texels.extend([255, 255, 255, 255].repeat(8));
        texels.extend([90, 220, 120, 255].repeat(8));
    }

    let cells = HashMap::from([("WHITE".to_owned(), [0.0, 0.0, 0.5, 1.0]), ("GREEN".to_owned(), [0.5, 0.0, 1.0, 1.0])]);

    painter.set_icon_atlas(&device, &queue, &texels, 16, 8, cells).expect("the atlas uploads");

    let ink = Rgba::new(0.05, 0.05, 0.05, 1.0);
    let icon = |name: &str, x: f32| {
        DrawItem::Icon(IconMark {
            rect: PointRect::new(x, 0.0, 32.0, 32.0),
            icon: name.to_owned(),
            tint: ink,
            is_idle_tool: false,
        })
    };
    let list = DrawList {
        background: Some(Rgba::new(1.0, 1.0, 1.0, 1.0)),
        items: vec![icon("WHITE", 0.0), icon("GREEN", 64.0)],
    };
    let Some(pixels) = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas) else { return };
    let pixel_at = |x: usize| {
        let offset = (16 * TARGET_WIDTH as usize + x) * 4;

        [pixels[offset], pixels[offset + 1], pixels[offset + 2]]
    };
    let white = pixel_at(16);
    let green = pixel_at(80);

    assert!(white.iter().all(|channel| *channel < 80), "the white part takes the ink: {white:?}");
    assert!(green[1] > 120 && green[1] > green[0] + 50 && green[1] > green[2] + 40, "the green stays: {green:?}");
}
