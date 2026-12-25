use melyth_engine_library as _;

use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::transform::PartTransform;
use melyth_action_values::rigging::view_choices::LookDirection;
use melyth_actions::interface::InterfaceRead;
use melyth_engine_rpc::client_requests::answered_value;
use melyth_document_tools::history::execute::Source;
use melyth_actions::operator_ids::Read;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::transform_tools::mesh_residual::*;
use melyth_render::renderer_core_viewport_new::Gpu;

#[test]
fn the_traced_sample_is_green_along_its_rims_and_untinted_between_views() {
    let mut engine = Engine::new();

    engine.load_sample().unwrap();

    let residuals = vertex_residuals(&mut engine);
    let measured: Vec<VertexResidual> = residuals[0].iter().flatten().copied().collect();
    let share_measured = measured.len() as f32 / residuals[0].len() as f32;
    let worst = measured
        .iter()
        .filter(|vertex| vertex.rim_weight > 0.5)
        .map(|vertex| vertex.residual_px.abs())
        .fold(0.0, f32::max);

    assert!(share_measured > 0.2 && share_measured < 0.9, "rims only: {share_measured:.2} of the vertices");
    assert!(worst < 2.0, "the sample's rims sit on its outlines, worst {worst:.2} px");

    let tints = vertex_residual_tints(&residuals);
    let (normals, tint) = (&engine.meshes()[0].normals, &tints[0]);
    let facing_between_views =
        normals.iter().position(|normal| normal.x.abs() > 0.65 && normal.z.abs() > 0.65 && normal.y.abs() < 0.1);

    assert!(
        facing_between_views.is_some_and(|vertex| tint[vertex][3] == 0.0),
        "a vertex half way between the front and the side is on neither silhouette, so it is untinted"
    );
}

#[test]
fn a_widened_part_is_red_on_the_rims_the_front_sees_and_green_on_the_side_rims() {
    let mut engine = Engine::new();

    engine.load_sample().unwrap();

    let part = engine.document.project.parts()[0].id;
    let transform = PartTransform { scale: [1.15, 1.0, 1.0], ..PartTransform::default() };

    engine.execute(Command::SetTransform { part, transform }, Source::User, None).unwrap();

    let residuals = vertex_residuals(&mut engine);
    let mesh = engine.meshes()[0].clone();
    let (low, high) = mesh.bounds().unwrap();
    let at_height = |vertex: usize| {
        let share = (mesh.positions[vertex].y - low.y) / (high.y - low.y);

        (0.2..0.45).contains(&share)
    };
    let rim = |axis: usize| {
        (0..mesh.positions.len())
            .filter(|&vertex| at_height(vertex) && mesh.normals[vertex].to_array()[axis].abs() > 0.98)
            .filter_map(|vertex| residuals[0][vertex].map(|measured| measured.residual_px))
            .collect::<Vec<f32>>()
    };
    let (front_rims, side_rims) = (rim(0), rim(2));

    assert!(!front_rims.is_empty() && !side_rims.is_empty());
    assert!(
        front_rims.iter().all(|residual| *residual < -5.0),
        "the left and right rims reach past the front outline: {front_rims:?}"
    );
    assert!(side_rims.iter().all(|residual| residual.abs() < 2.0), "the side still matches: {side_rims:?}");
}

#[test]
fn the_screenshot_action_tints_only_when_asked_and_shows_red_where_the_model_is_too_wide() {
    if Gpu::shared().is_none() {
        return eprintln!("no GPU; skipping");
    }

    let mut engine = Engine::new();
    let screenshot = |engine: &mut Engine, residual_heatmap: bool| {
        let context = ActionContext { window: None, source: Source::User };
        let read = Read::Interface(InterfaceRead::Screenshot {
            width: Some(320),
            height: Some(240),
            look: Some(LookDirection::ThreeQuarter),
            orthographic: Some(false),
            frame: Some(true),
            residual_heatmap: Some(residual_heatmap),
        });
        let reply = answered_value(engine, context, read).unwrap();
        let png =
            base64::Engine::decode(&base64::prelude::BASE64_STANDARD, reply["png_base64"].as_str().unwrap()).unwrap();

        image::load_from_memory(&png).unwrap().to_rgba8()
    };

    engine.load_sample().unwrap();

    let part = engine.document.project.parts()[0].id;
    let transform = PartTransform { scale: [1.15, 1.0, 1.0], ..PartTransform::default() };

    engine.execute(Command::SetTransform { part, transform }, Source::User, None).unwrap();

    let reddish = |frame: &image::RgbaImage| {
        frame.pixels().filter(|pixel| pixel[0] as i32 > pixel[1] as i32 + 80 && pixel[0] > 150).count()
    };
    let (plain, tinted) = (screenshot(&mut engine, false), screenshot(&mut engine, true));

    tinted.save(std::env::temp_dir().join("melyth-heatmap-three-quarter.png")).unwrap();

    assert!(
        reddish(&tinted) > reddish(&plain) + 40,
        "{} red pixels with, {} without",
        reddish(&tinted),
        reddish(&plain)
    );
}
