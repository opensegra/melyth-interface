use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::actions_paint::paint_action::PaintAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::region::live_property_reading::live_property_of;
use crate::region::stroke_brush_owner::{STROKE_SCULPT_ROOT, stroke_brush_type, stroke_paint_root};
use crate::region::unified_paint_owner::paint_owner_root_of;
use crate::viewport_chrome::header_setting::{HeaderLook, HeaderSetting, expanded, plain, pressure};
use crate::viewport_chrome::melyth_viewport_tool_header_glue::{PRESSURE_ICON, expanded_direction};
use crate::viewport_chrome::viewport_tool_header_snapshot::LiveHeaderRow;

pub const STROKE_COLOR_MODE_PATH: &str = "scene.tool_settings.gpencil_paint.color_mode";

const BRUSH_PREFIX: &str = "brush.";
const THICKNESS_CURVE_FIELD: &str = "use_thickness_curve";
const THICKNESS_CURVE_ICON: &str = "SPHERECURVE";
const COLOR_MODE: &str = "color_mode";
const COLOR: &str = "brush.color";
const DIRECTION: &str = "brush.direction";
const LOCKED_SIZE: &str = "brush.use_locked_size";
const FILL_SOLVER: &str = "brush.gpencil_settings.fill_solver";
const ERASER_MODE: &str = "brush.gpencil_settings.eraser_mode";
const STROKE_TYPE: &str = "brush.gpencil_settings.stroke_type";
const VERTEX_MODE: &str = "brush.gpencil_settings.vertex_mode";
const ACTIVE_LAYER_ONLY: HeaderSetting = plain("brush.gpencil_settings.use_active_layer_only", "Active Layer");
const SIZE: HeaderSetting = plain("brush.size", "Size");
const SIZE_PRESSURE: HeaderSetting = pressure("brush.use_pressure_size");
const STRENGTH: HeaderSetting = plain("brush.strength", "Strength");
const STRENGTH_PRESSURE: HeaderSetting = pressure("brush.use_pressure_strength");

const CHOICE_ICONS: [(&str, &str, &str); 8] = [
    (COLOR_MODE, "MATERIAL", "MATERIAL"),
    (COLOR_MODE, "VERTEXCOLOR", "VPAINT_HLT"),
    (STROKE_TYPE, "STROKE", "GP_DRAW_STROKE"),
    (STROKE_TYPE, "FILL", "GP_DRAW_FILL"),
    (STROKE_TYPE, "BOTH", "GP_DRAW_BOTH"),
    (VERTEX_MODE, "STROKE", "GP_DRAW_STROKE"),
    (VERTEX_MODE, "FILL", "GP_DRAW_FILL"),
    (VERTEX_MODE, "BOTH", "GP_DRAW_BOTH"),
];

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct DrawBrushFacts {
    brush_type: String,
    paints_color: bool,
    scene_sized: bool,
    fills_pixels: bool,
    erases_strokes: bool,
}

fn color_settings(facts: &DrawBrushFacts) -> Vec<HeaderSetting> {
    if !matches!(facts.brush_type.as_str(), "DRAW" | "FILL") {
        return Vec::new();
    }

    let mut settings = vec![expanded(COLOR_MODE)];

    if facts.paints_color {
        settings.push(plain(COLOR, ""));
    }

    settings
}

fn draw_settings(facts: &DrawBrushFacts) -> Vec<HeaderSetting> {
    let mut settings = color_settings(facts);

    if facts.brush_type == "FILL" {
        settings.push(expanded("brush.gpencil_settings.fill_direction"));

        if facts.fills_pixels {
            settings.extend([
                plain("brush.gpencil_settings.fill_factor", "Precision"),
                plain("brush.gpencil_settings.dilate", "Dilate/Contract"),
                plain("brush.size", "Thickness"),
            ]);
        } else {
            settings.push(SIZE);
        }

        return settings;
    }

    let scene_sized = facts.scene_sized && facts.brush_type == "DRAW";

    settings.push(if scene_sized { plain("brush.unprojected_size", "Size") } else { SIZE });
    settings.extend([SIZE_PRESSURE, STRENGTH, STRENGTH_PRESSURE]);

    match facts.brush_type.as_str() {
        "DRAW" => settings.extend([expanded(STROKE_TYPE), expanded("brush.gpencil_settings.caps_type")]),
        "ERASE" => {
            settings.extend([expanded(ERASER_MODE), ACTIVE_LAYER_ONLY]);

            if !facts.erases_strokes {
                settings.push(plain("brush.gpencil_settings.use_keep_caps_eraser", "Keep Caps"));
            }
        }
        "TINT" => settings.extend([expanded(VERTEX_MODE), ACTIVE_LAYER_ONLY]),
        _ => {}
    }

    settings
}

fn sculpt_settings(brush_type: &str) -> Vec<HeaderSetting> {
    let mut settings = vec![SIZE, SIZE_PRESSURE, STRENGTH, STRENGTH_PRESSURE];

    if matches!(brush_type, "THICKNESS" | "STRENGTH" | "PINCH" | "TWIST") {
        settings.push(expanded(DIRECTION));
    }

    settings
}

fn weight_settings(brush_type: &str) -> Vec<HeaderSetting> {
    let mut settings = vec![SIZE, SIZE_PRESSURE, STRENGTH, STRENGTH_PRESSURE];

    if brush_type == "WEIGHT" {
        settings.extend([plain("brush.weight", "Weight"), expanded(DIRECTION)]);
    }

    settings
}

fn vertex_settings(brush_type: &str) -> Vec<HeaderSetting> {
    let mut settings = Vec::new();

    if !matches!(brush_type, "BLUR" | "AVERAGE" | "SMEAR") {
        settings.push(plain(COLOR, ""));
    }
    if brush_type == "DRAW" {
        settings.push(plain("brush.blend", "Blend"));
    }

    settings.extend([SIZE, SIZE_PRESSURE]);

    if matches!(brush_type, "DRAW" | "BLUR" | "SMEAR") {
        settings.extend([STRENGTH, STRENGTH_PRESSURE]);
    }
    if matches!(brush_type, "DRAW" | "REPLACE") {
        settings.push(expanded(VERTEX_MODE));
    }

    settings
}

fn settings_of(engine: &dyn SnapshotReads, mode: ObjectMode, root: &str) -> Vec<HeaderSetting> {
    let Some(brush_type) = stroke_brush_type(engine, mode) else { return Vec::new() };

    let is_chosen = |identifier: &str, wanted: &str| {
        live_property_of(engine, &format!("{root}.{identifier}")).value == ShownValue::Choice(wanted.to_owned())
    };

    match mode {
        ObjectMode::PaintGreasePencil => draw_settings(&DrawBrushFacts {
            brush_type,
            paints_color: is_chosen(COLOR_MODE, "VERTEXCOLOR"),
            scene_sized: is_chosen(LOCKED_SIZE, "SCENE"),
            fills_pixels: is_chosen(FILL_SOLVER, "PIXEL"),
            erases_strokes: is_chosen(ERASER_MODE, "STROKE"),
        }),
        ObjectMode::SculptGreasePencil => sculpt_settings(&brush_type),
        ObjectMode::WeightGreasePencil => weight_settings(&brush_type),
        ObjectMode::VertexGreasePencil => vertex_settings(&brush_type),
        ObjectMode::Object
        | ObjectMode::Edit
        | ObjectMode::Sculpt
        | ObjectMode::VertexPaint
        | ObjectMode::WeightPaint
        | ObjectMode::TexturePaint
        | ObjectMode::Pose
        | ObjectMode::SculptCurves => Vec::new(),
    }
}

fn with_header_icons(identifier: &str, options: Vec<ChoiceOption>) -> Vec<ChoiceOption> {
    options
        .into_iter()
        .map(|option| {
            let icon = CHOICE_ICONS
                .iter()
                .find(|(property, choice, _)| *property == identifier && *choice == option.identifier)
                .map(|(_, _, icon)| (*icon).to_owned());

            ChoiceOption { icon: icon.or(option.icon), ..option }
        })
        .collect()
}

fn shown_control(setting: HeaderSetting, control: PropertyControl) -> PropertyControl {
    match (setting.look, setting.identifier, control) {
        (HeaderLook::Pressure, _, _) => PropertyControl::Toggle,
        (_, DIRECTION, control) => expanded_direction(control),
        (look, identifier, PropertyControl::Choice { options, .. }) => PropertyControl::Choice {
            options: with_header_icons(identifier, options),
            expanded: look == HeaderLook::Expanded,
        },
        (_, _, control) => control,
    }
}

pub fn stroke_header_rows(engine: &dyn SnapshotReads, mode: ObjectMode) -> Vec<(LiveHeaderRow, ShownValue)> {
    let Some(root) = stroke_paint_root(mode) else { return Vec::new() };

    settings_of(engine, mode, root)
        .into_iter()
        .filter_map(|setting| {
            let path = match setting.identifier.strip_prefix(BRUSH_PREFIX) {
                Some(field) => format!("{}.{field}", paint_owner_root_of(engine, root, field)),
                None => format!("{root}.{}", setting.identifier),
            };
            let property = live_property_of(engine, &path);
            let row = LiveHeaderRow {
                label: setting.label.to_owned(),
                path,
                control: shown_control(setting, property.control?),
                icon: (setting.look == HeaderLook::Pressure).then(|| PRESSURE_ICON.to_owned()),
                enabled: true,
            };

            Some((row, property.value))
        })
        .collect()
}

pub fn stroke_shape_header_row(engine: &dyn SnapshotReads) -> (LiveHeaderRow, ShownValue) {
    let path = format!("{STROKE_SCULPT_ROOT}.{THICKNESS_CURVE_FIELD}");
    let shown = live_property_of(engine, &path).value;
    let row = LiveHeaderRow {
        label: String::new(),
        path,
        control: PropertyControl::Toggle,
        icon: Some(THICKNESS_CURVE_ICON.to_owned()),
        enabled: true,
    };

    (row, shown)
}

fn toolbar_brush_of(mode: ObjectMode, title: &str, brush_type: &str) -> Option<&'static str> {
    let (wanted, brush) = match (mode, title) {
        (ObjectMode::PaintGreasePencil, "Brush") => (&["DRAW", "TINT"][..], "Pencil"),
        (ObjectMode::PaintGreasePencil, "Erase") => (&["ERASE"][..], "Eraser Hard"),
        (ObjectMode::PaintGreasePencil, "Fill") => (&["FILL"][..], "Fill"),
        (ObjectMode::SculptGreasePencil, "Brush") => return (brush_type == "CLONE").then_some("Smooth"),
        (ObjectMode::SculptGreasePencil, "Clone") => (&["CLONE"][..], "Clone"),
        (ObjectMode::WeightGreasePencil, "Brush") => (&["WEIGHT"][..], "Paint"),
        (ObjectMode::VertexGreasePencil, "Brush") => (&["DRAW"][..], "Paint"),
        (ObjectMode::WeightGreasePencil | ObjectMode::VertexGreasePencil, "Blur") => (&["BLUR"][..], "Blur"),
        (ObjectMode::WeightGreasePencil | ObjectMode::VertexGreasePencil, "Average") => (&["AVERAGE"][..], "Average"),
        (ObjectMode::WeightGreasePencil | ObjectMode::VertexGreasePencil, "Smear") => (&["SMEAR"][..], "Smear"),
        (ObjectMode::VertexGreasePencil, "Replace") => (&["REPLACE"][..], "Replace"),
        _ => return None,
    };

    (!wanted.contains(&brush_type)).then_some(brush)
}

pub fn stroke_toolbar_action(engine: &dyn SnapshotReads, title: &str) -> Option<Action> {
    let mode = engine.mode_facts().grease_pencil_mode?;
    let brush_type = stroke_brush_type(engine, mode).unwrap_or_default();
    let name = toolbar_brush_of(mode, title, &brush_type)?.to_owned();

    Some(Action::Paint(PaintAction::SetActiveBrush { name }))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn identifiers_of(settings: Vec<HeaderSetting>) -> Vec<&'static str> {
        settings.into_iter().map(|setting| setting.identifier).collect()
    }

    fn draw_facts(brush_type: &str) -> DrawBrushFacts {
        DrawBrushFacts { brush_type: brush_type.to_owned(), ..DrawBrushFacts::default() }
    }

    #[test]
    fn a_brush_sized_in_the_scene_shows_its_scene_size() {
        let facts = DrawBrushFacts { scene_sized: true, ..draw_facts("DRAW") };

        assert!(identifiers_of(draw_settings(&facts)).contains(&"brush.unprojected_size"));
        assert!(identifiers_of(draw_settings(&draw_facts("DRAW"))).contains(&"brush.size"));
    }

    #[test]
    fn the_brush_color_shows_only_while_strokes_take_the_color_attribute() {
        let painting = DrawBrushFacts { paints_color: true, ..draw_facts("DRAW") };

        assert!(identifiers_of(draw_settings(&painting)).contains(&COLOR));
        assert!(!identifiers_of(draw_settings(&draw_facts("DRAW"))).contains(&COLOR));
        assert!(!identifiers_of(draw_settings(&draw_facts("ERASE"))).contains(&COLOR_MODE));
    }

    #[test]
    fn the_stroke_eraser_has_no_caps_to_keep() {
        let whole = DrawBrushFacts { erases_strokes: true, ..draw_facts("ERASE") };
        let caps = "brush.gpencil_settings.use_keep_caps_eraser";

        assert!(identifiers_of(draw_settings(&draw_facts("ERASE"))).contains(&caps));
        assert!(!identifiers_of(draw_settings(&whole)).contains(&caps));
    }

    #[test]
    fn a_tool_changes_the_brush_only_when_the_brush_is_of_another_kind() {
        let draw = ObjectMode::PaintGreasePencil;

        assert_eq!(toolbar_brush_of(draw, "Brush", "TINT"), None);
        assert_eq!(toolbar_brush_of(draw, "Brush", "ERASE"), Some("Pencil"));
        assert_eq!(toolbar_brush_of(draw, "Fill", "DRAW"), Some("Fill"));
        assert_eq!(toolbar_brush_of(draw, "Trim", "DRAW"), None);
        assert_eq!(toolbar_brush_of(ObjectMode::SculptGreasePencil, "Brush", "GRAB"), None);
        assert_eq!(toolbar_brush_of(ObjectMode::SculptGreasePencil, "Brush", "CLONE"), Some("Smooth"));
        assert_eq!(toolbar_brush_of(ObjectMode::VertexGreasePencil, "Replace", "DRAW"), Some("Replace"));
        assert_eq!(toolbar_brush_of(ObjectMode::WeightGreasePencil, "Replace", "WEIGHT"), None);
    }
}
