use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sculpt_paint::brush::common_choices::BrushCurvesSculptBrushType;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_actions::actions_physics::curves_sculpt_action::CurvesSculptAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::header_bars::BarOperation;
use crate::region::live_property_reading::live_property_of;
use crate::region::unified_paint_owner::paint_owner_root_of;
use crate::viewport_chrome::chrome_header_rows::icon_toggle_pressed;
use crate::viewport_chrome::chrome_mode::ChromeMode;
use crate::viewport_chrome::chrome_readings::chrome_mode_of;
use crate::viewport_chrome::melyth_viewport_tool_header_glue::{
    DIRECTION_IDENTIFIER, PRESSURE_ICON, expanded_direction,
};
use crate::viewport_chrome::table_popup::TablePopup;
use crate::viewport_chrome::viewport_popup_kind::{
    BRUSH_FALLOFF, CURVES_ADD_SHAPE, CURVES_GROW_SHRINK_SCALING, CURVES_PARAMETER_FALLOFF,
};
use crate::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

pub const CURVES_BRUSH_TAB: &str = "context.curves_sculpt";

pub const CURVES_BRUSH_POPUPS: [TablePopup; 4] =
    [BRUSH_FALLOFF, CURVES_ADD_SHAPE, CURVES_GROW_SHRINK_SCALING, CURVES_PARAMETER_FALLOFF];

const CURVES_PAINT_ROOT: &str = "scene.tool_settings.curves_sculpt";
const DENSITY_MODE: &str = "curves_sculpt_settings.density_mode";
const DENSITY_ADD_ATTEMPTS: &str = "curves_sculpt_settings.density_add_attempts";
const MINIMUM_DISTANCE: &str = "curves_sculpt_settings.minimum_distance";
const REMOVE_MODE: &str = "REMOVE";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum HeaderLook {
    Plain,
    Expanded,
    Pressure,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct HeaderSetting {
    identifier: &'static str,
    label: &'static str,
    look: HeaderLook,
}

const fn plain(identifier: &'static str, label: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label, look: HeaderLook::Plain }
}

const fn expanded(identifier: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label: "", look: HeaderLook::Expanded }
}

const fn pressure(identifier: &'static str) -> HeaderSetting {
    HeaderSetting { identifier, label: "", look: HeaderLook::Pressure }
}

const DIRECTION: HeaderSetting = expanded(DIRECTION_IDENTIFIER);
const FALLOFF_SHAPE: HeaderSetting = expanded("falloff_shape");

fn brush_settings_of(brush_type: BrushCurvesSculptBrushType) -> Vec<HeaderSetting> {
    let mut settings = vec![plain("size", "Size"), pressure("use_pressure_size")];

    if !matches!(brush_type, BrushCurvesSculptBrushType::Add | BrushCurvesSculptBrushType::Delete) {
        settings.push(plain("strength", "Strength"));

        if brush_type != BrushCurvesSculptBrushType::Slide {
            settings.push(pressure("use_pressure_strength"));
        }
    }

    match brush_type {
        BrushCurvesSculptBrushType::Comb
        | BrushCurvesSculptBrushType::SnakeHook
        | BrushCurvesSculptBrushType::Delete
        | BrushCurvesSculptBrushType::Smooth
        | BrushCurvesSculptBrushType::Puff => settings.push(FALLOFF_SHAPE),
        BrushCurvesSculptBrushType::Add => settings.extend([
            FALLOFF_SHAPE,
            plain("curves_sculpt_settings.add_amount", "Count"),
            plain("use_frontface", "Front Faces Only"),
        ]),
        BrushCurvesSculptBrushType::GrowShrink
        | BrushCurvesSculptBrushType::SelectionPaint
        | BrushCurvesSculptBrushType::Pinch => settings.extend([DIRECTION, FALLOFF_SHAPE]),
        BrushCurvesSculptBrushType::Density => settings.extend([
            FALLOFF_SHAPE,
            expanded(DENSITY_MODE),
            plain(MINIMUM_DISTANCE, "Distance Min"),
            plain(DENSITY_ADD_ATTEMPTS, "Count Max"),
        ]),
        BrushCurvesSculptBrushType::Slide => {}
    }

    settings
}

pub fn curves_brush_popovers(brush_type: BrushCurvesSculptBrushType) -> Vec<(TablePopup, &'static str)> {
    match brush_type {
        BrushCurvesSculptBrushType::Comb => {
            vec![(BRUSH_FALLOFF, "Brush Falloff"), (CURVES_PARAMETER_FALLOFF, CURVES_PARAMETER_FALLOFF.title)]
        }
        BrushCurvesSculptBrushType::Add => vec![(CURVES_ADD_SHAPE, CURVES_ADD_SHAPE.title)],
        BrushCurvesSculptBrushType::GrowShrink => {
            vec![(CURVES_GROW_SHRINK_SCALING, CURVES_GROW_SHRINK_SCALING.title), (BRUSH_FALLOFF, BRUSH_FALLOFF.title)]
        }
        BrushCurvesSculptBrushType::Density => {
            vec![(BRUSH_FALLOFF, BRUSH_FALLOFF.title), (CURVES_ADD_SHAPE, CURVES_ADD_SHAPE.title)]
        }
        BrushCurvesSculptBrushType::SnakeHook
        | BrushCurvesSculptBrushType::SelectionPaint
        | BrushCurvesSculptBrushType::Pinch
        | BrushCurvesSculptBrushType::Smooth
        | BrushCurvesSculptBrushType::Puff
        | BrushCurvesSculptBrushType::Slide => vec![(BRUSH_FALLOFF, BRUSH_FALLOFF.title)],
        BrushCurvesSculptBrushType::Delete => Vec::new(),
    }
}

pub fn curves_brush_path(engine: &dyn SnapshotReads, identifier: &str) -> String {
    format!("{}.{identifier}", paint_owner_root_of(engine, CURVES_PAINT_ROOT, identifier))
}

fn with_mode_icons(options: Vec<ChoiceOption>) -> Vec<ChoiceOption> {
    options.into_iter().map(|option| ChoiceOption { icon: Some(option.identifier.clone()), ..option }).collect()
}

fn shown_control(setting: HeaderSetting, control: PropertyControl) -> PropertyControl {
    match (setting.look, setting.identifier, control) {
        (HeaderLook::Pressure, _, _) => PropertyControl::Toggle,
        (_, DIRECTION_IDENTIFIER, control) => expanded_direction(control),
        (_, DENSITY_MODE, PropertyControl::Choice { options, .. }) => {
            PropertyControl::Choice { options: with_mode_icons(options), expanded: true }
        }
        (look, _, PropertyControl::Choice { options, .. }) => {
            PropertyControl::Choice { options, expanded: look == HeaderLook::Expanded }
        }
        (_, _, control) => control,
    }
}

pub fn curves_header_rows(engine: &dyn SnapshotReads) -> Vec<(LiveHeaderRow, ShownValue)> {
    let Some(brush) = engine.active_brush(PaintMode::SculptCurves) else { return Vec::new() };

    let density_mode = live_property_of(engine, &curves_brush_path(engine, DENSITY_MODE)).value;
    let removes = density_mode == ShownValue::Choice(REMOVE_MODE.to_owned());

    brush_settings_of(brush.common.curves_sculpt_brush_type)
        .into_iter()
        .filter_map(|setting| {
            let path = curves_brush_path(engine, setting.identifier);
            let property = live_property_of(engine, &path);
            let row = LiveHeaderRow {
                label: setting.label.to_owned(),
                path,
                control: shown_control(setting, property.control?),
                icon: (setting.look == HeaderLook::Pressure).then(|| PRESSURE_ICON.to_owned()),
                enabled: !(removes && setting.identifier == DENSITY_ADD_ATTEMPTS),
            };

            Some((row, property.value))
        })
        .collect()
}

pub fn size_edit_button_after(path: &str) -> Option<BarOperation> {
    let is_minimum_distance = path
        .strip_prefix(CURVES_PAINT_ROOT)
        .and_then(|rest| rest.strip_prefix(".brush."))
        .is_some_and(|identifier| identifier == MINIMUM_DISTANCE);

    is_minimum_distance.then(|| {
        icon_toggle_pressed(
            PressedOperation::of_operator(OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT),
            "DRIVER_DISTANCE",
            "Edit Minimum Distance",
            false,
        )
    })
}

fn toolbar_brush_type_of(title: &str, current: BrushCurvesSculptBrushType) -> Option<BrushCurvesSculptBrushType> {
    match title {
        "Selection Paint" => Some(BrushCurvesSculptBrushType::SelectionPaint),
        "Density" => Some(BrushCurvesSculptBrushType::Density),
        "Add" => Some(BrushCurvesSculptBrushType::Add),
        "Delete" => Some(BrushCurvesSculptBrushType::Delete),
        "Brush" => Some(match current {
            BrushCurvesSculptBrushType::SelectionPaint
            | BrushCurvesSculptBrushType::Density
            | BrushCurvesSculptBrushType::Add
            | BrushCurvesSculptBrushType::Delete => BrushCurvesSculptBrushType::Comb,
            general => general,
        }),
        _ => None,
    }
}

pub fn curves_toolbar_action(engine: &dyn SnapshotReads, title: &str) -> Option<Action> {
    if chrome_mode_of(engine) != ChromeMode::SculptCurves {
        return None;
    }

    let current = engine.active_brush(PaintMode::SculptCurves)?.common.curves_sculpt_brush_type;
    let tool = toolbar_brush_type_of(title, current).filter(|chosen| *chosen != current)?;

    Some(Action::CurvesSculpt(CurvesSculptAction::SetTool { tool }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::panel_tables::panels_of_tab;

    const BRUSH_TYPES: [BrushCurvesSculptBrushType; 11] = [
        BrushCurvesSculptBrushType::SelectionPaint,
        BrushCurvesSculptBrushType::Add,
        BrushCurvesSculptBrushType::Delete,
        BrushCurvesSculptBrushType::Density,
        BrushCurvesSculptBrushType::Comb,
        BrushCurvesSculptBrushType::SnakeHook,
        BrushCurvesSculptBrushType::GrowShrink,
        BrushCurvesSculptBrushType::Pinch,
        BrushCurvesSculptBrushType::Puff,
        BrushCurvesSculptBrushType::Smooth,
        BrushCurvesSculptBrushType::Slide,
    ];

    fn identifiers_of(brush_type: BrushCurvesSculptBrushType) -> Vec<&'static str> {
        brush_settings_of(brush_type).into_iter().map(|setting| setting.identifier).collect()
    }

    #[test]
    fn add_and_delete_have_no_strength_and_slide_no_strength_pressure() {
        for brush_type in BRUSH_TYPES {
            let has_strength =
                !matches!(brush_type, BrushCurvesSculptBrushType::Add | BrushCurvesSculptBrushType::Delete);
            let has_strength_pressure = has_strength && brush_type != BrushCurvesSculptBrushType::Slide;
            let identifiers = identifiers_of(brush_type);

            assert_eq!(identifiers.contains(&"strength"), has_strength, "{brush_type:?}");
            assert_eq!(identifiers.contains(&"use_pressure_strength"), has_strength_pressure, "{brush_type:?}");
            assert_eq!(identifiers[..2], ["size", "use_pressure_size"], "{brush_type:?}");
        }
    }

    #[test]
    fn only_the_add_brush_offers_front_faces_only() {
        let offering: Vec<BrushCurvesSculptBrushType> =
            BRUSH_TYPES.into_iter().filter(|kind| identifiers_of(*kind).contains(&"use_frontface")).collect();

        assert_eq!(offering, [BrushCurvesSculptBrushType::Add]);
    }

    #[test]
    fn only_brushes_with_two_directions_offer_one() {
        let directed: Vec<BrushCurvesSculptBrushType> =
            BRUSH_TYPES.into_iter().filter(|kind| identifiers_of(*kind).contains(&DIRECTION_IDENTIFIER)).collect();

        assert_eq!(
            directed,
            [
                BrushCurvesSculptBrushType::SelectionPaint,
                BrushCurvesSculptBrushType::GrowShrink,
                BrushCurvesSculptBrushType::Pinch
            ]
        );
    }

    #[test]
    fn every_popover_has_its_recorded_panel() {
        let panels = panels_of_tab(CURVES_BRUSH_TAB);

        for popup in CURVES_BRUSH_POPUPS {
            assert!(panels.iter().any(|panel| panel.id == popup.panel_id && !panel.body.is_empty()), "{popup:?}");
        }
        for (popup, _) in BRUSH_TYPES.into_iter().flat_map(curves_brush_popovers) {
            assert!(CURVES_BRUSH_POPUPS.contains(&popup), "{popup:?}");
        }
    }

    #[test]
    fn only_the_minimum_distance_has_a_button_that_edits_it_in_the_viewport() {
        let button = size_edit_button_after(&format!("{CURVES_PAINT_ROOT}.brush.{MINIMUM_DISTANCE}"));

        assert!(matches!(
            button,
            Some(BarOperation::Pressed { operation, .. })
                if operation.operator() == Some(OperatorId::SCULPT_CURVES_MIN_DISTANCE_EDIT)
        ));
        assert!(size_edit_button_after(&format!("{CURVES_PAINT_ROOT}.brush.size")).is_none());
    }

    #[test]
    fn the_brush_tool_keeps_a_general_brush_and_leaves_the_others() {
        use BrushCurvesSculptBrushType::{Comb, Delete, Density, Puff};

        assert_eq!(toolbar_brush_type_of("Brush", Puff), Some(Puff));
        assert_eq!(toolbar_brush_type_of("Brush", Delete), Some(Comb));
        assert_eq!(toolbar_brush_type_of("Density", Puff), Some(Density));
        assert_eq!(toolbar_brush_type_of("Annotate", Puff), None);
    }
}
