use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use melyth_interface::region::live_property_reading::live_property_of;

const BRUSH_OWNER: &str = "Brush";
const UNIFIED_FLAGS: [(&str, &str); 8] = [
    ("size", "use_unified_size"),
    ("unprojected_size", "use_unified_size"),
    ("use_locked_size", "use_unified_size"),
    ("strength", "use_unified_strength"),
    ("weight", "use_unified_weight"),
    ("input_samples", "use_unified_input_samples"),
    ("color", "use_unified_color"),
    ("secondary_color", "use_unified_color"),
];

static UNIFIED_FLAGS_MAP: LazyLock<HashMap<&'static str, &'static str>> =
    LazyLock::new(|| UNIFIED_FLAGS.iter().copied().collect());

fn unified_root_of(paint: &str) -> String {
    format!("{paint}.unified_paint_settings")
}

pub fn is_unified_owned(engine: &EngineSnapshot, paint: &str, identifier: &str) -> bool {
    let Some(flag) = UNIFIED_FLAGS_MAP.get(identifier).copied() else { return false };

    matches!(live_property_of(engine, &format!("{}.{flag}", unified_root_of(paint))).value, ShownValue::Flag(true))
}

pub fn paint_owner_root_of(engine: &EngineSnapshot, paint: &str, identifier: &str) -> String {
    if is_unified_owned(engine, paint, identifier) { unified_root_of(paint) } else { format!("{paint}.brush") }
}

pub fn unified_row_roots(engine: &EngineSnapshot, paint: &str) -> Vec<(String, String)> {
    UNIFIED_FLAGS
        .iter()
        .filter(|(identifier, _)| is_unified_owned(engine, paint, identifier))
        .map(|(identifier, _)| (format!("{BRUSH_OWNER}.{identifier}"), unified_root_of(paint)))
        .collect()
}
