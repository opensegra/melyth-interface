use melyth_action_values::curve_mapping::tables::CurveMapping;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::preferences::mapping_edits::CurveMappingOwner;
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_action_values::sculpt_paint::modes::PaintMode;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::widget_curves::BevelProfileCurve;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

use crate::panels::action_template::{PARTICLE_CLUMP_CURVE, PARTICLE_TWIST_CURVE};
use crate::panels::curve_lines::profile_points;
use crate::panels::properties_content::{CurveContent, CurveWidgetOwner, PropertiesContent};
use crate::panels::template_widgets::BEVEL_PROFILE_CURVE;
use crate::region::image_form_content::output_overrides_colours;
use crate::region::melyth_region_modifier_content::{
    CURVE_MAPPING_PREFIX, CURVE_PROFILE_PREFIX, mapping_curve_content,
};

const SCENE_SHUTTER: &str = "scene_shutter";
const SCENE_VIEW: &str = "scene_view";
const OUTPUT_VIEW: &str = "output_view";
const AUTOMASKING_CAVITY: &str = "automasking_cavity";
const PAINT_CAVITY: &str = "paint_cavity";
const MULTI_FRAME: &str = "multi_frame";

fn push_curve(key: &str, owner: CurveMappingOwner, mapping: &CurveMapping, content: &mut PropertiesContent) {
    let control_id = format!("{CURVE_MAPPING_PREFIX}{key}");

    content.curves.push((key.to_owned(), mapping_curve_content(control_id, owner, mapping)));
}

fn profile_content(found: &BevelProfileCurve) -> CurveContent {
    let [x_min, x_max, y_min, y_max] = found.profile.view;

    CurveContent {
        control_id: format!("{CURVE_PROFILE_PREFIX}curve.{}", found.curve),
        owner: CurveWidgetOwner::Profile(ProfileOwner::Curve(found.curve)),
        curves: vec![profile_points(&found.profile)],
        active_curve: 0,
        view: [x_min, y_min, x_max, y_max],
    }
}

pub fn add_scene_curves(
    engine: &dyn SnapshotReads,
    mode: ViewportMode,
    part: Option<PartId>,
    content: &mut PropertiesContent,
) {
    let found = engine.widget_curves(part);

    if let Some(shutter) = &found.shutter {
        push_curve(SCENE_SHUTTER, CurveMappingOwner::SceneShutter, shutter, content);
    }
    if let Some(view) = &found.view {
        push_curve(SCENE_VIEW, CurveMappingOwner::SceneView, view, content);
    }

    let output = if output_overrides_colours(engine) {
        found.output_view.as_ref().map(|curve| (CurveMappingOwner::OutputView, curve))
    } else {
        found.view.as_ref().map(|curve| (CurveMappingOwner::SceneView, curve))
    };

    if let Some((owner, curve)) = output {
        push_curve(OUTPUT_VIEW, owner, curve, content);
    }
    if let Some(particles) = &found.particles {
        let settings = particles.settings;

        if let Some(clump) = &particles.clump {
            push_curve(PARTICLE_CLUMP_CURVE, CurveMappingOwner::ParticleClump { settings }, clump, content);
        }
        if let Some(twist) = &particles.twist {
            push_curve(PARTICLE_TWIST_CURVE, CurveMappingOwner::ParticleTwist { settings }, twist, content);
        }
    }
    if let Some(bevel) = &found.bevel_profile {
        content.curves.push((BEVEL_PROFILE_CURVE.to_owned(), profile_content(bevel)));
    }

    match mode {
        ViewportMode::Sculpt => {
            let mapping = &engine.paint_modes().mode(PaintMode::Sculpt).automasking_cavity_curve;

            push_curve(AUTOMASKING_CAVITY, CurveMappingOwner::SculptAutomaskingCavity, mapping, content);
        }
        ViewportMode::TexturePaint => {
            let mapping = &engine.paint_modes().mode(PaintMode::TexturePaint).cavity_curve;

            push_curve(PAINT_CAVITY, CurveMappingOwner::PaintCavity, mapping, content);
        }
        _ => {}
    }
    if engine.mode_facts().grease_pencil_mode.is_some() {
        let mapping = &engine.tool_settings().grease_pencil_paint.multi_frame_falloff;

        push_curve(MULTI_FRAME, CurveMappingOwner::StrokeMultiFrame, mapping, content);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::region::melyth_region_widgets::area_drag_request;
    use melyth_action_values::curves::profile::calculate_point_handles::CurveProfile;
    use melyth_actions::data::DataAction;
    use melyth_actions::operator_ids::Action;
    use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};

    fn pressed(control_id: &str) -> AreaDrag {
        AreaDrag {
            control_id: control_id.to_owned(),
            step: AreaDragStep::Press,
            x: 0.5,
            y: 0.5,
            from_x: 0.5,
            from_y: 0.5,
            width_points: 200.0,
            height_points: 100.0,
            gesture: 7,
        }
    }

    #[test]
    fn a_press_on_a_particle_curve_edits_the_curve_of_its_settings() {
        let mut content = PropertiesContent::default();
        let owner = CurveMappingOwner::ParticleTwist { settings: 4 };

        push_curve(PARTICLE_TWIST_CURVE, owner, &CurveMapping::default(), &mut content);

        assert!(matches!(
            area_drag_request(&content, &pressed("curve_mapping.particle_twist")),
            Some(Action::Data(DataAction::EditCurveMapping {
                owner: CurveMappingOwner::ParticleTwist { settings: 4 },
                gesture: Some(7),
                ..
            }))
        ));
    }

    #[test]
    fn a_press_on_the_bevel_profile_edits_the_profile_of_its_curve() {
        let bevel = BevelProfileCurve { curve: 9, profile: CurveProfile::default() };
        let mut content = PropertiesContent::default();

        content.curves.push((BEVEL_PROFILE_CURVE.to_owned(), profile_content(&bevel)));

        assert!(matches!(
            area_drag_request(&content, &pressed("curve_profile.curve.9")),
            Some(Action::Data(DataAction::EditCurveProfile { owner: ProfileOwner::Curve(9), .. }))
        ));
    }
}
