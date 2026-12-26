use std::collections::HashMap;
use std::time::{Duration, Instant};

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::render_interface_painter::colour_space::TargetColourSpace;
use melyth_interface::render_interface_painter::paint_batch::{PaintBatch, PaintFrame, PaintSources};
use melyth_interface::render_interface_painter::picture_textures::PictureTextures;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, RoundBox, RoundedCorners, TextRun, TextStyle};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

const INTER_FONT: &[u8] = include_bytes!("../../../../../../melyth-engine/crates/io-formats/assets/fonts/Inter.ttf");

fn requested_gpu() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor {
        backends: wgpu::Backends::METAL,
        ..wgpu::InstanceDescriptor::new_without_display_handle()
    });
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default())).ok()?;

    pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default())).ok()
}
const ROWS: usize = 900;
const COLLECT_BUDGET: Duration = Duration::from_micros(2000);

fn screenful() -> DrawList {
    let mut list = DrawList { background: Some(Rgba::grey(0.2)), items: Vec::new() };

    for row in 0..ROWS {
        let y = (row % 70) as f32 * 20.0;
        let x = (row / 70) as f32 * 180.0;

        list.push(DrawItem::RoundBox(RoundBox {
            rect: PointRect::new(x, y, 170.0, 18.0),
            radius_points: 4.0,
            corners: RoundedCorners::ALL,
            fill_top: Rgba::grey(0.3),
            fill_bottom: Rgba::grey(0.25),
            outline: Rgba::grey(0.1),
            emboss: None,
        }));
        list.push(DrawItem::Text(TextRun {
            baseline_origin: RegionPoint { x: x + 6.0, y: y + 13.0 },
            text: format!("Property row {row}"),
            size_points: 11.0,
            colour: Rgba::grey(0.9),
            clip: None,
            style: TextStyle::Plain,
        }));
    }

    list
}

#[test]
fn a_screenful_of_rows_is_collected_within_budget() {
    let Ok(mut atlas) = GlyphAtlas::new(INTER_FONT, 2.0) else {
        return;
    };
    let Some((device, _queue)) = requested_gpu() else {
        return;
    };

    let list = screenful();
    let icons = HashMap::new();
    let pictures = PictureTextures::created(&device, TargetColourSpace::EncodedByTarget);
    let frame = PaintFrame {
        size_pixels: (2880, 1546),
        pixels_per_point: 2.0,
        colour_space: TargetColourSpace::EncodedByTarget,
    };
    let mut batch = PaintBatch::default();

    batch.collect_list(&list, &mut atlas, PaintSources { icons: &icons, pictures: &pictures }, frame);

    let mut quickest = Duration::MAX;

    for _ in 0..20 {
        let started = Instant::now();

        batch.collect_list(&list, &mut atlas, PaintSources { icons: &icons, pictures: &pictures }, frame);
        quickest = quickest.min(started.elapsed());
    }

    println!(
        "{ROWS} rows, {} items, {} instances, collected in {:.3} ms",
        list.items.len(),
        batch.instances.len(),
        quickest.as_secs_f64() * 1000.0
    );

    assert!(quickest < COLLECT_BUDGET, "{ROWS} rows took {quickest:?}, budget {COLLECT_BUDGET:?}");
}
