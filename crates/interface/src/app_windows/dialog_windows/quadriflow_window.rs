use melyth_action_values::sculpt_paint::sculpt_choices::{
    QUADRIFLOW_SEED, QUADRIFLOW_TARGET_EDGE_LENGTH, QUADRIFLOW_TARGET_FACES, QUADRIFLOW_TARGET_RATIO,
    QUADRIFLOW_USES_MESH_SYMMETRY, QuadriflowMode, QuadriflowNumberRange,
};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_typed_table;
use crate::app_windows::options_windows::option_rows::{serde_name, typed_options};
use crate::panels::panel_row::RegionLayout;

pub const QUADRIFLOW_WINDOW: &str = "quadriflow_remesh";
pub const USE_MESH_SYMMETRY_PATH: &str = "use_mesh_symmetry";
pub const USE_PRESERVE_SHARP_PATH: &str = "use_preserve_sharp";
pub const USE_PRESERVE_BOUNDARY_PATH: &str = "use_preserve_boundary";
pub const PRESERVE_ATTRIBUTES_PATH: &str = "preserve_attributes";
pub const SMOOTH_NORMALS_PATH: &str = "smooth_normals";
pub const MODE_PATH: &str = "mode";
pub const TARGET_RATIO_PATH: &str = "target_ratio";
pub const TARGET_EDGE_LENGTH_PATH: &str = "target_edge_length";
pub const TARGET_FACES_PATH: &str = "target_faces";
pub const SEED_PATH: &str = "seed";
pub const CANCEL_OPERATOR: &str = "quadriflow.cancel";
pub const CONFIRM_OPERATOR: &str = "quadriflow.confirm";

const QUADRIFLOW_FORM: &str = include_str!("../../../data/interface/forms/dialog_quadriflow.tsv");
const RANGE_TEXT_PREFIX: &str = "quadriflow.";

fn mode_choices(_field: &str) -> Vec<ChoiceOption> {
    typed_options(&QuadriflowMode::ALL, QuadriflowMode::title)
}

fn with_range(snapshot: AppWindowSnapshot, path: &str, range: &QuadriflowNumberRange) -> AppWindowSnapshot {
    let bounds = [
        ("minimum", range.minimum),
        ("maximum", range.maximum),
        ("soft_minimum", range.soft_minimum),
        ("soft_maximum", range.soft_maximum),
    ];

    bounds.into_iter().fold(snapshot, |shown, (bound, limit)| {
        shown.with_text(&format!("{RANGE_TEXT_PREFIX}{path}.{bound}"), &limit.to_string())
    })
}

pub fn quadriflow_defaults() -> AppWindowSnapshot {
    let flags = [
        (USE_MESH_SYMMETRY_PATH, QUADRIFLOW_USES_MESH_SYMMETRY),
        (USE_PRESERVE_SHARP_PATH, false),
        (USE_PRESERVE_BOUNDARY_PATH, false),
        (PRESERVE_ATTRIBUTES_PATH, false),
        (SMOOTH_NORMALS_PATH, false),
    ];
    let numbers = [
        (TARGET_RATIO_PATH, ShownValue::Real(QUADRIFLOW_TARGET_RATIO.default)),
        (TARGET_EDGE_LENGTH_PATH, ShownValue::Real(QUADRIFLOW_TARGET_EDGE_LENGTH.default)),
        (TARGET_FACES_PATH, ShownValue::Whole(QUADRIFLOW_TARGET_FACES.default as i64)),
        (SEED_PATH, ShownValue::Whole(QUADRIFLOW_SEED.default as i64)),
    ];
    let mut snapshot =
        AppWindowSnapshot::default().with_value(MODE_PATH, ShownValue::Choice(serde_name(QuadriflowMode::default())));

    for (path, flag) in flags {
        snapshot = snapshot.with_value(path, ShownValue::Flag(flag));
    }

    for (path, shown) in numbers {
        snapshot = snapshot.with_value(path, shown);
    }

    snapshot
}

pub fn quadriflow_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    let ranges = [
        (TARGET_RATIO_PATH, &QUADRIFLOW_TARGET_RATIO),
        (TARGET_EDGE_LENGTH_PATH, &QUADRIFLOW_TARGET_EDGE_LENGTH),
        (TARGET_FACES_PATH, &QUADRIFLOW_TARGET_FACES),
        (SEED_PATH, &QUADRIFLOW_SEED),
    ];
    let shown = ranges.into_iter().fold(snapshot.clone(), |shown, (path, range)| with_range(shown, path, range));

    form_of_typed_table(QUADRIFLOW_FORM, &shown, mode_choices)
}
