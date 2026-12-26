#![cfg(test)]

use std::time::Instant;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::render_interface_painter::interface_painter::{InterfacePainter, InterfaceSurfaceTarget};
use melyth_interface::render_interface_painter::paint_instance::PaintInstance;
use melyth_interface::render_interface_painter::retained_region::RetainedRegion;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const WIDTH_PIXELS: u32 = 1280;
const HEIGHT_PIXELS: u32 = 800;
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;
const INTER_FONT: &[u8] = include_bytes!("../../../../../../melyth-engine/crates/io-formats/assets/fonts/Inter.ttf");
const BACKGROUND: Rgba = Rgba::new(0.16, 0.16, 0.16, 1.0);
const FRAMES: usize = 40;

fn requested_gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;

    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}

struct Grid {
    widgets: usize,
    columns: usize,
    with_text: bool,
}

impl Grid {
    fn cell(&self, widget: usize) -> PointRect {
        let rows = self.widgets.div_ceil(self.columns);
        let width = WIDTH_PIXELS as f32 / self.columns as f32;
        let height = HEIGHT_PIXELS as f32 / rows as f32;

        PointRect::new((widget % self.columns) as f32 * width, (widget / self.columns) as f32 * height, width, height)
    }

    fn items(&self, widget: usize, shade: f32) -> Vec<DrawItem> {
        let cell = self.cell(widget);
        let inner = PointRect::new(cell.x + 2.0, cell.y + 2.0, cell.width - 4.0, cell.height - 4.0);
        let mut items = vec![DrawItem::RoundBox(RoundBox {
            rect: inner,
            radius_points: 3.0,
            corners: RoundedCorners::ALL,
            fill_top: Rgba::new(shade, 0.3, 0.35, 1.0),
            fill_bottom: Rgba::new(shade * 0.8, 0.25, 0.3, 1.0),
            outline: Rgba::new(0.1, 0.1, 0.1, 1.0),
            emboss: None,
        })];

        if self.with_text {
            items.push(DrawItem::Text(TextRun {
                baseline_origin: RegionPoint { x: inner.x + 3.0, y: inner.y + inner.height - 4.0 },
                text: format!("{}", widget % 100),
                size_points: 9.0,
                colour: Rgba::new(0.9, 0.9, 0.9, 1.0),
                clip: None,
                style: TextStyle::Plain,
            }));
        }

        items
    }

    fn whole_list(&self, changed: Option<(usize, f32)>) -> DrawList {
        let mut list = DrawList { background: Some(BACKGROUND), items: Vec::new() };

        for widget in 0..self.widgets {
            let shade = match changed {
                Some((changed_widget, shade)) if changed_widget == widget => shade,
                _ => 0.4,
            };
            list.items.extend(self.items(widget, shade));
        }

        list
    }
}

fn read_back(device: &wgpu::Device, queue: &wgpu::Queue, texture: &wgpu::Texture) -> Vec<u8> {
    let bytes_per_row = WIDTH_PIXELS * 4;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("retained readback"),
        size: u64::from(bytes_per_row * HEIGHT_PIXELS),
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

    encoder.copy_texture_to_buffer(
        texture.as_image_copy(),
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(bytes_per_row), rows_per_image: None },
        },
        wgpu::Extent3d { width: WIDTH_PIXELS, height: HEIGHT_PIXELS, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |mapped| assert!(mapped.is_ok()));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("readback");

    readback.slice(..).get_mapped_range().expect("mapped").to_vec()
}

fn target_texture(device: &wgpu::Device) -> wgpu::Texture {
    device.create_texture(&wgpu::TextureDescriptor {
        label: Some("full repaint target"),
        size: wgpu::Extent3d { width: WIDTH_PIXELS, height: HEIGHT_PIXELS, depth_or_array_layers: 1 },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: FORMAT,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
        view_formats: &[],
    })
}

fn filled_region(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    painter: &mut InterfacePainter,
    atlas: &mut GlyphAtlas,
    grid: &Grid,
) -> RetainedRegion {
    let mut region = RetainedRegion::new(device, FORMAT, (WIDTH_PIXELS, HEIGHT_PIXELS), 1.0, BACKGROUND);

    for widget in 0..grid.widgets {
        region.set_widget(widget as u64, &grid.items(widget, 0.4), grid.cell(widget), painter, atlas);
    }

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });

    region.render(device, queue, &mut encoder, painter, atlas);
    queue.submit([encoder.finish()]);
    device.poll(wgpu::PollType::wait_indefinitely()).expect("first frame");

    region
}

struct Timed {
    cpu_ms: f64,
    done_ms: f64,
    uploaded_bytes: u64,
}

fn time_retained(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    painter: &mut InterfacePainter,
    atlas: &mut GlyphAtlas,
    grid: &Grid,
) -> Timed {
    let mut region = filled_region(device, queue, painter, atlas, grid);
    let (mut cpu, mut done, mut uploaded) = (0.0, 0.0, 0);

    for frame in 0..FRAMES {
        let widget = (frame * 37) % grid.widgets;
        let start = Instant::now();

        region.set_widget(
            widget as u64,
            &grid.items(widget, 0.5 + 0.01 * frame as f32),
            grid.cell(widget),
            painter,
            atlas,
        );

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let rendered = region.render(device, queue, &mut encoder, painter, atlas);

        queue.submit([encoder.finish()]);
        cpu += start.elapsed().as_secs_f64();
        device.poll(wgpu::PollType::wait_indefinitely()).expect("frame");
        done += start.elapsed().as_secs_f64();
        uploaded = uploaded.max(rendered.uploaded_bytes);
    }

    Timed { cpu_ms: cpu * 1e3 / FRAMES as f64, done_ms: done * 1e3 / FRAMES as f64, uploaded_bytes: uploaded }
}

fn time_full_repaint(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    painter: &mut InterfacePainter,
    atlas: &mut GlyphAtlas,
    grid: &Grid,
) -> Timed {
    let texture = target_texture(device);
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let (mut cpu, mut done) = (0.0, 0.0);
    let mut uploaded = 0;

    for frame in 0..FRAMES {
        let list = grid.whole_list(Some(((frame * 37) % grid.widgets, 0.5 + 0.01 * frame as f32)));
        let start = Instant::now();
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        let target =
            InterfaceSurfaceTarget { view: &view, size_pixels: (WIDTH_PIXELS, HEIGHT_PIXELS), pixels_per_point: 1.0 };

        painter.paint_whole_list(device, queue, &mut encoder, target, &list, atlas);
        queue.submit([encoder.finish()]);
        cpu += start.elapsed().as_secs_f64();
        device.poll(wgpu::PollType::wait_indefinitely()).expect("frame");
        done += start.elapsed().as_secs_f64();
        uploaded = painter.last_instance_count() as u64 * PaintInstance::BYTE_SIZE;
    }

    Timed { cpu_ms: cpu * 1e3 / FRAMES as f64, done_ms: done * 1e3 / FRAMES as f64, uploaded_bytes: uploaded }
}

#[test]
fn a_retained_region_redraws_only_its_damage_and_matches_a_full_repaint() {
    let Some((device, queue)) = requested_gpu() else {
        eprintln!("no GPU adapter available; skipping the retained region test");
        return;
    };

    let mut painter = InterfacePainter::new(&device, FORMAT);
    let mut atlas = GlyphAtlas::new(INTER_FONT, 1.0).expect("atlas");
    let small = Grid { widgets: 2_000, columns: 40, with_text: true };
    let changed_widget = 777;

    let mut region = filled_region(&device, &queue, &mut painter, &mut atlas, &small);

    region.set_widget(
        changed_widget as u64,
        &small.items(changed_widget, 0.9),
        small.cell(changed_widget),
        &painter,
        &mut atlas,
    );

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let changed = region.render(&device, &queue, &mut encoder, &mut painter, &mut atlas);

    queue.submit([encoder.finish()]);

    let retained_pixels = read_back(&device, &queue, region.surface());

    let full = target_texture(&device);
    let view = full.create_view(&wgpu::TextureViewDescriptor::default());
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let target =
        InterfaceSurfaceTarget { view: &view, size_pixels: (WIDTH_PIXELS, HEIGHT_PIXELS), pixels_per_point: 1.0 };

    painter.paint_whole_list(
        &device,
        &queue,
        &mut encoder,
        target,
        &small.whole_list(Some((changed_widget, 0.9))),
        &mut atlas,
    );
    queue.submit([encoder.finish()]);

    let full_pixels = read_back(&device, &queue, &full);

    let differing = retained_pixels.chunks(4).zip(full_pixels.chunks(4)).filter(|(left, right)| left != right).count();

    assert_eq!(differing, 0, "{differing} pixels differ from a full repaint");
    assert!(changed.widgets_drawn <= 9, "{} widgets drawn for one change", changed.widgets_drawn);

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
    let idle = region.render(&device, &queue, &mut encoder, &mut painter, &mut atlas);

    assert!(!idle.painted);
    assert_eq!(idle.uploaded_bytes, 0);

    let large = Grid { widgets: 20_000, columns: 200, with_text: false };
    let small_boxes = Grid { widgets: 2_000, columns: 40, with_text: false };
    let retained_small = time_retained(&device, &queue, &mut painter, &mut atlas, &small_boxes);
    let retained_large = time_retained(&device, &queue, &mut painter, &mut atlas, &large);
    let full_small = time_full_repaint(&device, &queue, &mut painter, &mut atlas, &small_boxes);
    let full_large = time_full_repaint(&device, &queue, &mut painter, &mut atlas, &large);

    if let Ok(directory) = std::env::var("MELYTH_RECORD_MEASUREMENTS") {
        let line = |label: &str, timed: &Timed, verdict: &str| {
            format!(
                "{{\"measure\": \"{label}\", \"figure\": \"{} bytes uploaded, CPU {:.3} ms, change to GPU done {:.3} ms\", \"verdict\": \"{verdict}\"}}",
                timed.uploaded_bytes, timed.cpu_ms, timed.done_ms
            )
        };
        let figures = [
            format!("{{\"measure\": \"one widget changed, 2,000 widgets with text, retained surface against a full repaint\", \"figure\": \"0 pixels differ, {} widgets drawn\", \"verdict\": \"exact\"}}", changed.widgets_drawn),
            "{\"measure\": \"a frame with nothing changed\", \"figure\": \"0 bytes uploaded, no pass\", \"verdict\": \"no damage, no work\"}".to_owned(),
            line("one widget changed, 2,000 widgets, retained", &retained_small, "flat"),
            line("one widget changed, 20,000 widgets, retained", &retained_large, "flat"),
            line("one widget changed, 2,000 widgets, full repaint (today)", &full_small, "for comparison"),
            line("one widget changed, 20,000 widgets, full repaint (today)", &full_large, "for comparison"),
            format!("{{\"measure\": \"retained interface surface, {WIDTH_PIXELS}×{HEIGHT_PIXELS}, 8-bit\", \"figure\": \"{} bytes\", \"verdict\": \"one per region\"}}", region.surface_bytes()),
        ];
        let recorded = format!(
            "{{\"test\": \"crates/interface/tests/interface/render_interface_painter/retained_region_painting.rs\", \"figures\": [\n  {}\n]}}\n",
            figures.join(",\n  ")
        );

        std::fs::write(std::path::Path::new(&directory).join("part-0.3.json"), recorded).expect("measurements written");
    }

    assert_eq!(retained_small.uploaded_bytes, retained_large.uploaded_bytes);
    assert!(
        retained_large.done_ms < full_large.done_ms,
        "{:.3} vs {:.3} ms",
        retained_large.done_ms,
        full_large.done_ms
    );
}
