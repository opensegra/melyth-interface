use glam::Vec2;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_actions::render_gpu_core::axis_view::AxisView;
use melyth_actions::render_gpu_core::camera::orbit_camera_startup::{OrbitTurn, ScreenTurn};
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_engine_session::view_gizmo_settings::ViewGizmos;

const TRANSLATE_GIZMO: &str = "translate";
const ROTATE_GIZMO: &str = "rotate";
const SCALE_GIZMO: &str = "scale";

pub fn axis_named(choice: &OperatorChoice) -> Option<AxisView> {
    if choice.is_empty() {
        return Some(AxisView::Left);
    }

    match choice.first_word()? {
        ChoiceWord::Left => Some(AxisView::Left),
        ChoiceWord::Right => Some(AxisView::Right),
        ChoiceWord::Front => Some(AxisView::Front),
        ChoiceWord::Back => Some(AxisView::Back),
        ChoiceWord::Top => Some(AxisView::Top),
        ChoiceWord::Bottom => Some(AxisView::Bottom),
        _ => None,
    }
}

pub fn orbit_turn_named(choice: &OperatorChoice) -> OrbitTurn {
    match choice.last_word() {
        Some(ChoiceWord::Orbitleft) => OrbitTurn::Left,
        Some(ChoiceWord::Orbitup) => OrbitTurn::Up,
        Some(ChoiceWord::Orbitdown) => OrbitTurn::Down,
        _ => OrbitTurn::Right,
    }
}

pub fn screen_turn_named(choice: &OperatorChoice) -> ScreenTurn {
    match choice.first_word() {
        Some(ChoiceWord::Top | ChoiceWord::Up | ChoiceWord::Panup) => ScreenTurn::Up,
        Some(ChoiceWord::Bottom | ChoiceWord::Down | ChoiceWord::Pandown) => ScreenTurn::Down,
        Some(ChoiceWord::Right | ChoiceWord::Panright) => ScreenTurn::Right,
        _ => ScreenTurn::Left,
    }
}

pub const PAN_STEP_PIXELS: Vec2 = Vec2::new(32.0, 25.0);

pub fn pan_delta_points_named(choice: &OperatorChoice, pixels_per_point: f32) -> Vec2 {
    let step_points = PAN_STEP_PIXELS / pixels_per_point.max(1.0);

    match screen_turn_named(choice) {
        ScreenTurn::Up => Vec2::new(0.0, step_points.y),
        ScreenTurn::Down => Vec2::new(0.0, -step_points.y),
        ScreenTurn::Right => Vec2::new(-step_points.x, 0.0),
        ScreenTurn::Left => Vec2::new(step_points.x, 0.0),
    }
}

pub fn shading_kind_named(choice: &OperatorChoice) -> Option<ShadingKind> {
    if choice.is_empty() {
        return Some(ShadingKind::Wireframe);
    }

    match choice.first_word()? {
        ChoiceWord::Wireframe => Some(ShadingKind::Wireframe),
        ChoiceWord::Solid => Some(ShadingKind::Solid),
        ChoiceWord::Material => Some(ShadingKind::Material),
        ChoiceWord::Rendered => Some(ShadingKind::Rendered),
        _ => None,
    }
}

pub fn chosen_object_gizmos(choice: &OperatorChoice, shown: ViewGizmos, extends: bool) -> ViewGizmos {
    let chosen = choice.text();
    let names = |wanted: &str| chosen.split(['.', '_']).any(|word| word == wanted);
    let keeps = extends || choice.names(ChoiceWord::Extend);

    ViewGizmos {
        shown: true,
        object_translate: names(TRANSLATE_GIZMO) || (keeps && shown.object_translate),
        object_rotate: names(ROTATE_GIZMO) || (keeps && shown.object_rotate),
        object_scale: names(SCALE_GIZMO) || (keeps && shown.object_scale),
        ..shown
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_gizmo_choice_shows_only_the_named_gizmos_unless_it_extends() {
        let shown = ViewGizmos { shown: false, object_rotate: true, ..ViewGizmos::default() };
        let modes = |choice: &str, extends| {
            let chosen = chosen_object_gizmos(&OperatorChoice::parse_choice(choice), shown, extends);

            (chosen.shown, chosen.object_translate, chosen.object_rotate, chosen.object_scale)
        };

        assert_eq!(modes("translate", false), (true, true, false, false));
        assert_eq!(modes("scale", true), (true, false, true, true));
        assert_eq!(modes("extend.translate", false), (true, true, true, false));
        assert_eq!(modes("scale_translate_rotate", false), (true, true, true, true));
    }

    #[test]
    fn a_shading_toggle_variant_names_the_reference_draw_type() {
        assert_eq!(
            shading_kind_named(&OperatorChoice::default()),
            Some(ShadingKind::Wireframe),
            "Shift Z passes type WIREFRAME (melyth_default.py)"
        );
        assert_eq!(shading_kind_named(&OperatorChoice::parse_choice("rendered")), Some(ShadingKind::Rendered));
        assert_eq!(shading_kind_named(&OperatorChoice::parse_choice("sideways")), None);
    }

    #[test]
    fn an_axis_variant_names_the_reference_axis_and_a_missing_one_is_left() {
        assert_eq!(axis_named(&OperatorChoice::default()), Some(AxisView::Left));
        assert_eq!(axis_named(&OperatorChoice::parse_choice("front")), Some(AxisView::Front));
        assert_eq!(axis_named(&OperatorChoice::parse_choice("bottom")), Some(AxisView::Bottom));
        assert_eq!(axis_named(&OperatorChoice::parse_choice("sideways")), None);
    }

    #[test]
    fn an_orbit_variant_names_its_turn() {
        assert_eq!(orbit_turn_named(&OperatorChoice::parse_choice("orbitup")), OrbitTurn::Up);
        assert_eq!(orbit_turn_named(&OperatorChoice::parse_choice("orbitright")), OrbitTurn::Right);
    }

    #[test]
    fn a_pan_step_is_the_reference_thirty_two_pixels_across_and_twenty_five_up() {
        let left = OperatorChoice::parse_choice("panleft");
        let up = OperatorChoice::parse_choice("panup");
        let right = OperatorChoice::parse_choice("panright");
        let down = OperatorChoice::parse_choice("pandown");

        assert_eq!(pan_delta_points_named(&left, 2.0), Vec2::new(16.0, 0.0));
        assert_eq!(pan_delta_points_named(&right, 2.0), Vec2::new(-16.0, 0.0));
        assert_eq!(pan_delta_points_named(&up, 2.0), Vec2::new(0.0, 12.5));
        assert_eq!(pan_delta_points_named(&down, 1.0), Vec2::new(0.0, -25.0));
    }
}
