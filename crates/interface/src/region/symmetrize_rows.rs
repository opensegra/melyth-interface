use melyth_action_values::grease_pencil::tool_settings_rules::ToolSettingsRules;
use melyth_actions::data::DataAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::region::live_property::LiveProperty;
use crate::region::text_editor_rows::settable_row;

const MERGE_DISTANCE: &str = "scene.tool_settings.symmetrize_merge_tolerance";
const LARGEST_METRES: f64 = 1.0;
const STEP_METRES: f64 = 0.001;
const PRECISION: u8 = 5;
const UNIT: &str = "LENGTH";

pub fn symmetrize_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    if path != MERGE_DISTANCE {
        return None;
    }

    let control = PropertyControl::Number {
        minimum: 0.0,
        maximum: LARGEST_METRES,
        step: STEP_METRES,
        precision: PRECISION,
        unit: Some(UNIT.to_owned()),
        soft_range: None,
    };

    Some(settable_row(ShownValue::Real(f64::from(engine.tool_settings().symmetrize_merge_tolerance)), control))
}

pub fn symmetrize_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let ShownValue::Real(metres) = shown else { return None };

    if path != MERGE_DISTANCE {
        return None;
    }

    let mut settings = engine.tool_settings().clone();

    settings.symmetrize_merge_tolerance = metres.clamp(0.0, LARGEST_METRES) as f32;

    let validated = settings.validated()?;

    Some(Action::Data(DataAction::SetToolSettings { settings: Box::new(validated) }))
}
