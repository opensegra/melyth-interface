use std::time::Instant;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::render_interface_painter::interface_painter::{InterfacePainter, InterfaceSurfaceTarget};
use melyth_interface_draw::draw_list::{DrawItem, DrawList, LineSegment, RoundBox, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const TARGET_WIDTH: u32 = 256;
const TARGET_HEIGHT: u32 = 128;
const TARGET_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const INTER_FONT: &[u8] = include_bytes!("../../../../../../melyth-engine/crates/io-formats/assets/fonts/Inter.ttf");

fn requested_gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;

    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

fn flat_box(rect: PointRect, fill: Rgba) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points: 4.0,
        corners: RoundedCorners::ALL,
        fill_top: fill,
        fill_bottom: fill,
        outline: Rgba::new(0.0, 0.0, 0.0, 1.0),
        emboss: Some(Rgba::new(1.0, 1.0, 1.0, 1.0)),
    })
}

fn sample_list() -> DrawList {
    let mut list = DrawList { background: Some(Rgba::grey(0.2)), items: Vec::new() };

    list.push(flat_box(PointRect::new(10.0, 10.0, 100.0, 40.0), Rgba::new(1.0, 0.0, 0.0, 1.0)));
    list.push(DrawItem::ClipPush(PointRect::new(130.0, 10.0, 50.0, 50.0)));
    list.push(flat_box(PointRect::new(120.0, 10.0, 120.0, 60.0), Rgba::new(0.0, 1.0, 0.0, 1.0)));
    list.push(DrawItem::ClipPop);
    list.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: 10.0, y: 100.0 },
        to: RegionPoint { x: 240.0, y: 100.0 },
        width_points: 2.0,
        colour: Rgba::new(0.0, 0.0, 1.0, 1.0),
    }));
    list.push(DrawItem::Text(TextRun {
        baseline_origin: RegionPoint { x: 20.0, y: 85.0 },
        text: "Hi".to_owned(),
        size_points: 20.0,
        colour: Rgba::new(1.0, 1.0, 1.0, 1.0),
        clip: None,
        style: TextStyle::Plain,
    }));

    list
}

fn painted_pixels(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    painter: &mut InterfacePainter,
    list: &DrawList,
    atlas: &mut GlyphAtlas,
) -> Option<Vec<u8>> {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("painter test target"),
        size: wgpu::Extent3d { width: TARGET_WIDTH, height: TARGET_HEIGHT, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TARGET_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let bytes_per_row = TARGET_WIDTH * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("painter test readback"),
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

fn pixel_at(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * TARGET_WIDTH + x) * 4) as usize;

    [pixels[offset], pixels[offset + 1], pixels[offset + 2], pixels[offset + 3]]
}

fn assert_near(pixels: &[u8], (x, y): (u32, u32), expected: [u8; 3]) {
    let found = pixel_at(pixels, x, y);
    let close = found.iter().zip(expected).all(|(channel, wanted)| channel.abs_diff(wanted) <= 2);

    assert!(close, "pixel ({x}, {y}) is {found:?}, expected {expected:?} within 2");
}

#[test]
fn a_small_list_paints_fills_clips_lines_and_text_into_the_target() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the interface painter test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).unwrap();
    let list = sample_list();
    let pixels = painted_pixels(&device, &queue, &mut painter, &list, &mut atlas).unwrap();
    let background = [51, 51, 51];

    assert_near(&pixels, (60, 30), [255, 0, 0]);
    assert_near(&pixels, (10, 30), [0, 0, 0]);
    assert_near(&pixels, (60, 50), [255, 255, 255]);
    assert_near(&pixels, (5, 5), background);
    assert_near(&pixels, (150, 30), [0, 255, 0]);
    assert_near(&pixels, (125, 30), background);
    assert_near(&pixels, (220, 30), background);
    assert_near(&pixels, (150, 65), background);
    assert_near(&pixels, (100, 100), [0, 0, 255]);
    assert_near(&pixels, (100, 104), background);

    let brightest_text_red =
        (20..50).flat_map(|x| (65..86).map(move |y| (x, y))).map(|(x, y)| pixel_at(&pixels, x, y)[0]).max();

    assert!(
        brightest_text_red.is_some_and(|red| red > 200),
        "text should paint white glyphs, brightest red {brightest_text_red:?}"
    );
}

#[test]
fn a_properties_sized_list_encodes_quickly_after_the_first_frame() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the interface painter timing test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, TARGET_FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 2.0).unwrap();
    let mut list = DrawList { background: Some(Rgba::grey(0.2)), items: Vec::new() };

    for row in 0..100 {
        let top_points = (row % 20) as f32 * 6.0;

        list.push(DrawItem::ClipPush(PointRect::new(0.0, 0.0, 256.0, 128.0)));
        list.push(flat_box(PointRect::new(4.0, top_points, 120.0, 5.0), Rgba::grey(0.35)));
        list.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: 8.0, y: top_points + 4.0 },
            text: "Location X".to_owned(),
            size_points: 11.0,
            colour: Rgba::grey(0.9),
            clip: Some(PointRect::new(4.0, top_points, 120.0, 5.0)),
            style: TextStyle::Plain,
        }));
        list.push(DrawItem::ClipPop);
    }

    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: None,
        size: wgpu::Extent3d { width: TARGET_WIDTH, height: TARGET_HEIGHT, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: TARGET_FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let mut slowest_seconds = 0.0_f64;

    for frame_index in 0..6 {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let started = Instant::now();
        let target =
            InterfaceSurfaceTarget { view: &view, size_pixels: (TARGET_WIDTH, TARGET_HEIGHT), pixels_per_point: 2.0 };

        painter.paint_whole_list(&device, &queue, &mut encoder, target, &list, &mut atlas);

        let elapsed_seconds = started.elapsed().as_secs_f64();

        queue.submit([encoder.finish()]);

        if frame_index > 0 {
            slowest_seconds = slowest_seconds.max(elapsed_seconds);
        }
    }

    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

    eprintln!("400 items encode in at most {:.3} ms after the first frame", slowest_seconds * 1000.0);
    assert!(slowest_seconds < 0.003, "encoding 400 items took {slowest_seconds} s");
}
