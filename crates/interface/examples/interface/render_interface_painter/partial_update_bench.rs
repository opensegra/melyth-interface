use std::time::Instant;

const INSTANCE_BYTES_TODAY: u64 = 144;
const INSTANCE_BYTES_PROPOSED: u64 = 40;
const INSTANCES_PER_WIDGET: u64 = 18;
const WINDOW_WIDTH: u32 = 2560;
const WINDOW_HEIGHT: u32 = 1600;

fn device() -> Result<(wgpu::Device, wgpu::Queue), Box<dyn std::error::Error>> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions::default()))?;

    Ok(pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor::default()))?)
}

fn footprint_line(label: &str) {
    let output = std::process::Command::new("footprint")
        .arg("-p")
        .arg(std::process::id().to_string())
        .output()
        .ok()
        .map(|out| String::from_utf8_lossy(&out.stdout).to_string())
        .unwrap_or_default();
    let total = output.lines().find(|line| line.contains("Footprint:")).unwrap_or("").trim().to_string();

    println!("{label}: {total}");
}

fn frames_ms(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    buffer: &wgpu::Buffer,
    bytes: &[u8],
    range_bytes: u64,
    frames: u32,
) -> (f64, f64) {
    let mut cpu_total = 0.0;
    let start_all = Instant::now();

    for frame in 0..frames {
        let start = Instant::now();
        let offset = if range_bytes == bytes.len() as u64 {
            0
        } else {
            (frame as u64 * range_bytes * 7) % (bytes.len() as u64 - range_bytes) / 4 * 4
        };

        queue.write_buffer(buffer, offset, &bytes[offset as usize..(offset + range_bytes) as usize]);

        let encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        queue.submit([encoder.finish()]);
        cpu_total += start.elapsed().as_secs_f64();

        let _ = device.poll(wgpu::PollType::wait_indefinitely());
    }

    (cpu_total * 1e3 / frames as f64, start_all.elapsed().as_secs_f64() * 1e3 / frames as f64)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    footprint_line("process before any GPU work");

    let (device, queue) = device()?;

    footprint_line("after creating the wgpu device");

    let mut surfaces = Vec::new();

    for (label, format) in
        [("8-bit sRGB", wgpu::TextureFormat::Bgra8UnormSrgb), ("16-bit float", wgpu::TextureFormat::Rgba16Float)]
    {
        for _ in 0..2 {
            surfaces.push(device.create_texture(&wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: WINDOW_WIDTH, height: WINDOW_HEIGHT, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            }));
        }

        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor::default());

        for surface in surfaces.iter().rev().take(2) {
            let view = surface.create_view(&wgpu::TextureViewDescriptor::default());
            let _ = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: None,
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &view,
                    depth_slice: None,
                    resolve_target: None,
                    ops: wgpu::Operations {
                        load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                        store: wgpu::StoreOp::Store,
                    },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
                multiview_mask: None,
            });
        }

        queue.submit([encoder.finish()]);

        let _ = device.poll(wgpu::PollType::wait_indefinitely());

        footprint_line(&format!("after two {WINDOW_WIDTH}x{WINDOW_HEIGHT} window surfaces, {label} (cumulative)"));
    }

    drop(surfaces);

    println!("widgets | model | bytes uploaded per change | CPU ms per change | change to GPU done ms");
    for widgets in [2_000u64, 20_000] {
        for (model, instance_bytes, whole) in [
            ("today: whole window rebuilt", INSTANCE_BYTES_TODAY, true),
            ("proposed: one widget range", INSTANCE_BYTES_PROPOSED, false),
        ] {
            let total = widgets * INSTANCES_PER_WIDGET * instance_bytes;
            let bytes = vec![7u8; total as usize];
            let buffer = device.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: total,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
            let range = if whole { total } else { INSTANCES_PER_WIDGET * instance_bytes };
            let (cpu_ms, done_ms) = frames_ms(&device, &queue, &buffer, &bytes, range, 200);

            println!("{widgets} | {model} | {range} | {cpu_ms:.3} | {done_ms:.3}");
        }
    }

    footprint_line("end");

    Ok(())
}
