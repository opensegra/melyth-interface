use crate::node_editor::melyth_node_editor_outcome::NodeEditorAreaRequest;
use crate::node_editor::melyth_node_editor_outcome::NodeEditorOutcome;
use melyth_action_values::imaging::sampled_pixel::SampledPixel;

pub const RENAME_POPUP: &str = "TOPBAR_PT_name";

pub const ONE_PIXEL: u32 = 1;

pub fn channel_readout<T>(sample: &SampledPixel, channels: &[T], shown: impl Fn(&str, &T) -> String) -> String {
    ["R", "G", "B", "A"]
        .iter()
        .take(sample.channels as usize)
        .zip(channels)
        .map(|(name, channel)| shown(name, channel))
        .collect::<Vec<_>>()
        .join("  ")
}

pub fn readout_of(sample: &SampledPixel) -> String {
    let mut parts = vec![format!("X:{}  Y:{}", sample.x, sample.y)];

    if let Some(bytes) = &sample.bytes {
        parts.push(channel_readout(sample, bytes, |name, byte| format!("{name}:{byte}")));
    } else if let Some(floats) = &sample.floats {
        parts.push(channel_readout(sample, floats, |name, float| format!("{name}:{float:.5}")));
    }

    let (display, hsv) = (sample.display, sample.hsv);

    parts.push(format!("Display  R:{:.4}  G:{:.4}  B:{:.4}", display[0], display[1], display[2]));
    parts.push(format!("H:{:.4}  S:{:.4}  V:{:.4}  L:{:.4}", hsv[0], hsv[1], hsv[2], sample.luminance));

    parts.join("   ")
}

pub fn quoted_name(name: &str) -> String {
    name.replace('\\', "\\\\").replace('"', "\\\"")
}

pub const LINE_STYLE_USE_NODES: &str = "scene.view_layer.freestyle_settings.linesets.active.linestyle.use_nodes";

pub fn area(request: NodeEditorAreaRequest) -> NodeEditorOutcome {
    NodeEditorOutcome::Area(request)
}
