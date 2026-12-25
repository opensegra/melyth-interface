use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::sculpt_paint::physics_curves::{CurvesFalloffCurve, CurvesSculptTool};
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::panels::enum_choices::enum_options_of;
use crate::panels::property_definitions::property_definition;
use crate::region::live_property::LiveProperty;

pub const BRUSH_TYPE: &str = "curves_sculpt_brush_type";
pub const DENSITY_MODE: &str = "curves_sculpt_settings.density_mode";

const CURVES_BRUSH_ROOT: &str = "scene.tool_settings.curves_sculpt.brush";
const CURVES_SETTINGS: &str = "curves_sculpt_settings";
const BRUSH_OWNER: &str = "Brush";
const CURVES_SETTINGS_OWNER: &str = "BrushCurvesSculptSettings";
const FALLOFF_PRESET: &str = "curve_distance_falloff_preset";
const FALLOFF_ARRIVES: &str = "#3092";
const BRUSH_TYPES: [(CurvesSculptTool, &str); 11] = [
    (CurvesSculptTool::SelectionPaint, "Paint Selection"),
    (CurvesSculptTool::Add, "Add"),
    (CurvesSculptTool::Delete, "Delete"),
    (CurvesSculptTool::Density, "Density"),
    (CurvesSculptTool::Comb, "Comb"),
    (CurvesSculptTool::SnakeHook, "Snake Hook"),
    (CurvesSculptTool::GrowShrink, "Grow / Shrink"),
    (CurvesSculptTool::Pinch, "Pinch"),
    (CurvesSculptTool::Puff, "Puff"),
    (CurvesSculptTool::Smooth, "Smooth"),
    (CurvesSculptTool::Slide, "Slide"),
];
const DENSITY_MODES: [(&str, &str, &str); 3] =
    [("AUTO", "Auto", "AUTO"), ("ADD", "Add", "ADD"), ("REMOVE", "Remove", "REMOVE")];

pub fn curves_brush_path(identifier: &str) -> String {
    format!("{CURVES_BRUSH_ROOT}.{identifier}")
}

pub fn curves_brush_owner_roots() -> [(&'static str, String); 2] {
    [
        (BRUSH_OWNER, CURVES_BRUSH_ROOT.to_owned()),
        (CURVES_SETTINGS_OWNER, format!("{CURVES_BRUSH_ROOT}.{CURVES_SETTINGS}")),
    ]
}

fn brush_identifier_of(path: &str) -> Option<&str> {
    path.strip_prefix(CURVES_BRUSH_ROOT)?.strip_prefix('.')
}

fn definition_path_of(identifier: &str) -> String {
    match identifier.strip_prefix(CURVES_SETTINGS).and_then(|rest| rest.strip_prefix('.')) {
        Some(setting) => format!("{CURVES_SETTINGS_OWNER}.{setting}"),
        None => format!("{BRUSH_OWNER}.{identifier}"),
    }
}

fn option_of(identifier: &str, label: &str, icon: Option<&str>) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: icon.map(str::to_owned),
        tooltip: None,
        arrives: None,
    }
}

fn falloff_options() -> Vec<ChoiceOption> {
    enum_options_of(&definition_path_of(FALLOFF_PRESET))
        .into_iter()
        .map(|option| {
            let offered = CurvesFalloffCurve::from_identifier(&option.identifier).is_some();

            ChoiceOption { arrives: (!offered).then(|| FALLOFF_ARRIVES.to_owned()), ..option }
        })
        .collect()
}

fn options_of(identifier: &str) -> Vec<ChoiceOption> {
    match identifier {
        BRUSH_TYPE => BRUSH_TYPES.iter().map(|(tool, label)| option_of(tool.identifier(), label, None)).collect(),
        DENSITY_MODE => DENSITY_MODES.iter().map(|(mode, label, icon)| option_of(mode, label, Some(icon))).collect(),
        FALLOFF_PRESET => falloff_options(),
        _ => enum_options_of(&definition_path_of(identifier)),
    }
}

fn control_of(identifier: &str) -> Option<PropertyControl> {
    let recorded = property_definition(&definition_path_of(identifier))?.control.clone();

    Some(match recorded {
        PropertyControl::Choice { expanded, .. } => {
            PropertyControl::Choice { options: options_of(identifier), expanded }
        }
        other => other,
    })
}

fn stored_setting(engine: &dyn SnapshotReads, identifier: &str) -> Option<PropertyValue> {
    let settings = engine.curves_sculpt_settings();

    match identifier {
        BRUSH_TYPE => Some(PropertyValue::Choice(settings.tool.identifier().to_owned())),
        _ => settings.brush_of(settings.tool).read(identifier),
    }
}

pub fn curves_brush_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let identifier = brush_identifier_of(path)?;
    let stored = stored_setting(engine, identifier)?;

    Some(LiveProperty { value: stored.shown_value(), control: control_of(identifier), settable: true, arrives: None })
}

fn setting_like(stored: &PropertyValue, shown: &ShownValue) -> Option<PropertyValue> {
    match (stored, shown) {
        (PropertyValue::Boolean(_), ShownValue::Flag(flag)) => Some(PropertyValue::Boolean(*flag)),
        (PropertyValue::Int(_), ShownValue::Whole(whole)) => Some(PropertyValue::Int(*whole)),
        (PropertyValue::Int(_), ShownValue::Real(real)) => Some(PropertyValue::Int(real.round() as i64)),
        (PropertyValue::Float(_), ShownValue::Real(real)) => Some(PropertyValue::Float(*real)),
        (PropertyValue::Float(_), ShownValue::Whole(whole)) => Some(PropertyValue::Float(*whole as f64)),
        (PropertyValue::Choice(_), ShownValue::Choice(choice)) => Some(PropertyValue::Choice(choice.clone())),
        _ => None,
    }
}

fn brush_setting_action(identifier: &str, setting: PropertyValue) -> Option<CurvesSculptAction> {
    match (identifier, setting) {
        (BRUSH_TYPE, PropertyValue::Choice(choice)) => {
            CurvesSculptTool::from_identifier(&choice).map(|tool| CurvesSculptAction::SetTool { tool })
        }
        (BRUSH_TYPE, _) => None,
        (_, setting) => Some(CurvesSculptAction::SetSetting { identifier: identifier.to_owned(), setting }),
    }
}

pub fn curves_brush_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let identifier = brush_identifier_of(path)?;
    let setting = setting_like(&stored_setting(engine, identifier)?, shown)?;

    brush_setting_action(identifier, setting).map(Action::CurvesSculpt)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_brush_type_is_offered_once() {
        let offered = options_of(BRUSH_TYPE);

        assert_eq!(offered.len(), CurvesSculptTool::ALL.len());
        for tool in CurvesSculptTool::ALL {
            assert!(offered.iter().any(|option| option.identifier == tool.identifier()), "{tool:?} is offered");
        }
    }

    #[test]
    fn a_falloff_the_brush_does_not_have_names_the_issue_it_waits_for() {
        for option in options_of(FALLOFF_PRESET) {
            let offered = CurvesFalloffCurve::from_identifier(&option.identifier).is_some();

            assert_eq!(option.arrives.is_none(), offered, "{}", option.identifier);
        }
    }

    #[test]
    fn a_setting_keeps_the_kind_the_brush_stores() {
        assert_eq!(setting_like(&PropertyValue::Int(70), &ShownValue::Real(41.6)), Some(PropertyValue::Int(42)));
        assert_eq!(setting_like(&PropertyValue::Float(0.5), &ShownValue::Whole(1)), Some(PropertyValue::Float(1.0)));
        assert_eq!(setting_like(&PropertyValue::Int(70), &ShownValue::Flag(true)), None);
    }

    #[test]
    fn the_brush_type_sets_the_tool_and_every_other_row_its_setting() {
        assert_eq!(
            brush_setting_action(BRUSH_TYPE, PropertyValue::Choice("PUFF".to_owned())),
            Some(CurvesSculptAction::SetTool { tool: CurvesSculptTool::Puff })
        );
        assert_eq!(
            brush_setting_action("size", PropertyValue::Int(50)),
            Some(CurvesSculptAction::SetSetting { identifier: "size".to_owned(), setting: PropertyValue::Int(50) })
        );
    }

    #[test]
    fn a_curves_setting_has_the_control_the_reference_records() {
        assert!(matches!(control_of("size"), Some(PropertyControl::Number { .. })));
        assert!(matches!(control_of("strength"), Some(PropertyControl::Slider { .. })));
        assert_eq!(definition_path_of(DENSITY_MODE), "BrushCurvesSculptSettings.density_mode");
        assert_eq!(brush_identifier_of("scene.tool_settings.sculpt.brush.size"), None);
    }
}
