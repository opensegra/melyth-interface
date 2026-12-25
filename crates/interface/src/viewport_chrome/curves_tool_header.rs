use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sculpt_paint::physics_curves::CurvesSculptTool;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::header_bars::BarOperation;
use crate::region::curves_brush_rows::{BRUSH_TYPE, DENSITY_MODE, curves_brush_path};
use crate::region::live_property_reading::live_property_of;
use crate::viewport_chrome::chrome_header_rows::icon_toggle_pressed;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::chrome_readings::chrome_mode_of;
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::viewport_popup_kind::{
    BRUSH_FALLOFF, CURVES_ADD_SHAPE, CURVES_GROW_SHRINK_SCALING, CURVES_PARAMETER_FALLOFF,
};
use crate::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

pub const CURVES_BRUSH_TAB: &str = "context.curves_sculpt";

pub const CURVES_BRUSH_POPUPS: [TablePopup; 4] =
    [BRUSH_FALLOFF, CURVES_ADD_SHAPE, CURVES_GROW_SHRINK_SCALING, CURVES_PARAMETER_FALLOFF];

const DENSITY_ADD_ATTEMPTS: &str = "curves_sculpt_settings.density_add_attempts";
const MINIMUM_DISTANCE: &str = "curves_sculpt_settings.minimum_distance";
const REMOVE_MODE: &str = "REMOVE";
const DIRECTION: HeaderSetting = HeaderSetting { identifier: "direction", label: "", expanded: true };
const FALLOFF_SHAPE: HeaderSetting = HeaderSetting { identifier: "falloff_shape", label: "", expanded: true };

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeaderSetting {
    identifier: &'static str,
    label: &'static str,
    expanded: bool,
}

const fn number(identifier: &'static str, label: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label, expanded: false }
}

fn brush_settings_of(tool: CurvesSculptTool) -> Vec<HeaderSetting> {
    let mut settings =
        vec![HeaderSetting { identifier: BRUSH_TYPE, label: "", expanded: false }, number("size", "Size")];

    if !matches!(tool, CurvesSculptTool::Add | CurvesSculptTool::Delete) {
        settings.push(number("strength", "Strength"));
    }

    match tool {
        CurvesSculptTool::Comb
        | CurvesSculptTool::SnakeHook
        | CurvesSculptTool::Delete
        | CurvesSculptTool::Smooth
        | CurvesSculptTool::Puff => settings.push(FALLOFF_SHAPE),
        CurvesSculptTool::Add => {
            settings.extend([FALLOFF_SHAPE, number("curves_sculpt_settings.add_amount", "Count")]);
        }
        CurvesSculptTool::GrowShrink | CurvesSculptTool::SelectionPaint | CurvesSculptTool::Pinch => {
            settings.extend([DIRECTION, FALLOFF_SHAPE]);
        }
        CurvesSculptTool::Density => settings.extend([
            FALLOFF_SHAPE,
            HeaderSetting { identifier: DENSITY_MODE, label: "", expanded: true },
            number(MINIMUM_DISTANCE, "Distance Min"),
            number(DENSITY_ADD_ATTEMPTS, "Count Max"),
        ]),
        CurvesSculptTool::Slide => {}
    }

    settings
}

pub fn curves_brush_popovers(tool: CurvesSculptTool) -> Vec<(TablePopup, &'static str)> {
    match tool {
        CurvesSculptTool::Comb => {
            vec![(BRUSH_FALLOFF, "Brush Falloff"), (CURVES_PARAMETER_FALLOFF, CURVES_PARAMETER_FALLOFF.title)]
        }
        CurvesSculptTool::Add => vec![(CURVES_ADD_SHAPE, CURVES_ADD_SHAPE.title)],
        CurvesSculptTool::GrowShrink => {
            vec![(CURVES_GROW_SHRINK_SCALING, CURVES_GROW_SHRINK_SCALING.title), (BRUSH_FALLOFF, BRUSH_FALLOFF.title)]
        }
        CurvesSculptTool::Density => {
            vec![(BRUSH_FALLOFF, BRUSH_FALLOFF.title), (CURVES_ADD_SHAPE, CURVES_ADD_SHAPE.title)]
        }
        CurvesSculptTool::SnakeHook
        | CurvesSculptTool::SelectionPaint
        | CurvesSculptTool::Pinch
        | CurvesSculptTool::Smooth
        | CurvesSculptTool::Puff
        | CurvesSculptTool::Slide => vec![(BRUSH_FALLOFF, BRUSH_FALLOFF.title)],
        CurvesSculptTool::Delete => Vec::new(),
    }
}

pub fn curves_header_rows(engine: &dyn SnapshotReads) -> Vec<(LiveHeaderRow, ShownValue)> {
    let settings = engine.curves_sculpt_settings();
    let removes =
        live_property_of(engine, &curves_brush_path(DENSITY_MODE)).value == ShownValue::Choice(REMOVE_MODE.to_owned());

    brush_settings_of(settings.tool)
        .into_iter()
        .filter_map(|setting| {
            let path = curves_brush_path(setting.identifier);
            let property = live_property_of(engine, &path);
            let control = match property.control? {
                PropertyControl::Choice { options, .. } => {
                    PropertyControl::Choice { options, expanded: setting.expanded }
                }
                other => other,
            };
            let row = LiveHeaderRow {
                label: setting.label.to_owned(),
                path,
                control,
                icon: None,
                enabled: !(removes && setting.identifier == DENSITY_ADD_ATTEMPTS),
            };

            Some((row, property.value))
        })
        .collect()
}

pub fn size_edit_button_after(path: &str) -> Option<BarOperation> {
    (path == curves_brush_path(MINIMUM_DISTANCE)).then(|| {
        icon_toggle_pressed(
            PressedOperation::of_operator(OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT),
            "DRIVER_DISTANCE",
            "Edit Minimum Distance",
            false,
        )
    })
}

fn toolbar_tool_of(title: &str, current: CurvesSculptTool) -> Option<CurvesSculptTool> {
    match title {
        "Selection Paint" => Some(CurvesSculptTool::SelectionPaint),
        "Density" => Some(CurvesSculptTool::Density),
        "Add" => Some(CurvesSculptTool::Add),
        "Delete" => Some(CurvesSculptTool::Delete),
        "Brush" => Some(match current {
            CurvesSculptTool::SelectionPaint
            | CurvesSculptTool::Density
            | CurvesSculptTool::Add
            | CurvesSculptTool::Delete => CurvesSculptTool::Comb,
            general => general,
        }),
        _ => None,
    }
}

pub fn curves_toolbar_action(engine: &dyn SnapshotReads, title: &str) -> Option<Action> {
    if chrome_mode_of(engine) != ChromeMode::SculptCurves {
        return None;
    }

    let current = engine.curves_sculpt_settings().tool;
    let tool = toolbar_tool_of(title, current).filter(|tool| *tool != current)?;

    Some(Action::CurvesSculpt(CurvesSculptAction::SetTool { tool }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_tables::panels_of_tab;

    fn identifiers_of(tool: CurvesSculptTool) -> Vec<&'static str> {
        brush_settings_of(tool).into_iter().map(|setting| setting.identifier).collect()
    }

    #[test]
    fn add_and_delete_have_no_strength() {
        for tool in CurvesSculptTool::ALL {
            let expected = !matches!(tool, CurvesSculptTool::Add | CurvesSculptTool::Delete);

            assert_eq!(identifiers_of(tool).contains(&"strength"), expected, "{tool:?}");
            assert_eq!(identifiers_of(tool)[..2], [BRUSH_TYPE, "size"], "{tool:?}");
        }
    }

    #[test]
    fn only_brushes_with_two_directions_offer_one() {
        let directed: Vec<CurvesSculptTool> =
            CurvesSculptTool::ALL.into_iter().filter(|tool| identifiers_of(*tool).contains(&"direction")).collect();

        assert_eq!(directed, [CurvesSculptTool::GrowShrink, CurvesSculptTool::SelectionPaint, CurvesSculptTool::Pinch]);
    }

    #[test]
    fn every_popover_has_its_recorded_panel() {
        let panels = panels_of_tab(CURVES_BRUSH_TAB);

        for popup in CURVES_BRUSH_POPUPS {
            assert!(panels.iter().any(|panel| panel.id == popup.panel_id && !panel.body.is_empty()), "{popup:?}");
        }
        for (popup, _) in CurvesSculptTool::ALL.into_iter().flat_map(curves_brush_popovers) {
            assert!(CURVES_BRUSH_POPUPS.contains(&popup), "{popup:?}");
        }
    }

    #[test]
    fn only_the_minimum_distance_has_a_button_that_edits_it_in_the_viewport() {
        let button = size_edit_button_after(&curves_brush_path(MINIMUM_DISTANCE));

        assert!(matches!(
            button,
            Some(BarOperation::Pressed { operation, .. })
                if operation.operator() == Some(OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT)
        ));
        assert!(size_edit_button_after(&curves_brush_path("size")).is_none());
    }

    #[test]
    fn the_brush_tool_keeps_a_general_brush_and_leaves_the_others() {
        assert_eq!(toolbar_tool_of("Brush", CurvesSculptTool::Puff), Some(CurvesSculptTool::Puff));
        assert_eq!(toolbar_tool_of("Brush", CurvesSculptTool::Delete), Some(CurvesSculptTool::Comb));
        assert_eq!(toolbar_tool_of("Density", CurvesSculptTool::Puff), Some(CurvesSculptTool::Density));
        assert_eq!(toolbar_tool_of("Annotate", CurvesSculptTool::Puff), None);
    }
}
