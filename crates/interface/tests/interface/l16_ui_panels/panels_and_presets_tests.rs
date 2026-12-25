use melyth_application::engine_connection::connect_application_engine;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::custom_property::CustomValue;
use melyth_actions::data::file_actions::file_action::FileAction;
use melyth_actions::interface::interface_actions::InterfaceAction;
use melyth_actions::workflow::WorkflowAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_interface::outliner::l16_parts_list::PartsListPanelState;
use melyth_interface::reference_editor::l16_reference_sheet::ReferenceSheetEditorState;
use melyth_interface::view_state::l16_compare_board_state::CompareBoardPanelState;
use melyth_io_formats::import_core::png_files::encode_png;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::session_preset_core::l16_body_physics::{
    BodyMeasurementSheet, PhysicsIntentDials, PhysicsRealMaterial, evaluate_physics_intent, solve_body_measurements,
};
use melyth_operators::session_preset_core::l16_material_presets::{PrincipledPresetKind, principled_preset_values};
use melyth_operators::session_preset_core::l16_reference_parts::ReferenceSheetViewKind;

fn apply(engine: &mut Engine, action: Action) {
    apply_action(engine, ActionContext { window: None, source: Source::User }, action)
        .unwrap_or_else(|error| panic!("{error}"));
}

#[test]
fn reference_parts_materials_compare_body_physics_sun_and_pixel_chain() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    let mut sheet_ui = ReferenceSheetEditorState::open("character_sheet.webp");

    sheet_ui.begin_drag([0.0, 0.0]);

    let r0 = sheet_ui.finish_drag([0.33, 1.0], ReferenceSheetViewKind::Front).expect("front");

    assert_eq!(r0.view, ReferenceSheetViewKind::Front);

    let path = std::env::temp_dir().join(format!("melyth-sheet-{}.png", std::process::id()));
    let pixels: Vec<u8> = (0..12u8).flat_map(|x| [x, 0, 0, 255]).collect();
    let png = encode_png(12, 1, &pixels).unwrap_or_else(|error| panic!("{error}"));
    let step = engine.history.undo_history.position();

    melyth_io_core::file_system::write(&path, &png).unwrap_or_else(|error| panic!("{error}"));
    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::SplitReferenceSheet {
            source_path: path.to_string_lossy().into_owned(),
            views: vec!["front".to_owned(), "left".to_owned(), "back".to_owned()],
            rects_norm: vec![[0.0, 0.0, 0.33, 1.0], [0.33, 0.0, 0.33, 1.0], [0.66, 0.0, 0.33, 1.0]],
        }),
    );
    melyth_io_core::file_system::remove_file(&path).unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(engine.history.undo_history.position(), step + 1);
    assert_eq!(engine.document.project.references().len(), 3);
    for (index, reference) in engine.document.project.references().iter().enumerate() {
        let (image, _) = engine.working_image(reference.id).unwrap_or_else(|error| panic!("{error}"));

        assert_eq!(image.width, 4);
        assert_eq!(image.pixels[0], index as u8 * 4);
    }

    assert!(engine.document.project.images().iter().any(|image| {
        image.packed.iter().any(|file| file.bytes.as_ref().is_some_and(|bytes| bytes.0.as_ref() == png.as_slice()))
    }));

    let mut panel_parts = PartsListPanelState::default();

    panel_parts.add_from_palette("shirt").expect("shirt");

    let next_status = panel_parts.advance_status(0).expect("status");

    assert_eq!(next_status.as_str(), "traced");

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::AddPartFromPalette {
            palette_id: "jacket".to_owned(),
            name_override: Some("HeroJacket".to_owned()),
        }),
    );

    let jacket_id: PartId =
        engine.document.project.parts().iter().find(|part| part.name == "HeroJacket").expect("jacket").id;

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::ApplyMaterialPreset {
            part: Some(jacket_id),
            preset: Some("leather".to_owned()),
            roughness: Some(0.38),
        }),
    );
    assert!(
        engine
            .document
            .project
            .part(jacket_id)
            .expect("part")
            .custom_properties
            .iter()
            .any(|property| property.name == "maker_material_preset")
    );

    apply(&mut engine, Action::Interface(InterfaceAction::Undo));
    assert!(
        !engine
            .document
            .project
            .part(jacket_id)
            .expect("part")
            .custom_properties
            .iter()
            .any(|property| property.name == "maker_material_preset")
    );

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::ApplyMaterialPreset {
            part: Some(jacket_id),
            preset: Some("leather".to_owned()),
            roughness: Some(0.38),
        }),
    );

    let mut board = CompareBoardPanelState::default();
    let buf = vec![255_u8; 16 * 16];
    let export = board.refresh(
        16,
        16,
        &[buf.clone(), buf.clone(), buf.clone(), buf.clone()],
        &[buf.clone(), buf.clone(), buf.clone(), buf],
    );

    assert_eq!(export.cells.len(), 4);
    assert_eq!(export.width, 64);
    assert_eq!(export.height, 32);

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::UpdateCompareBoard {
            cell_size: Some(16),
            scale_metres_per_pixel: Some(0.002),
        }),
    );

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::SetObjectBackdrop { part: Some(jacket_id), is_backdrop: true }),
    );
    apply(&mut engine, Action::Workflow(WorkflowAction::FrameWorkArea));

    let conflict_check = solve_body_measurements(&BodyMeasurementSheet {
        bust_m: 0.80,
        underbust_m: 0.90,
        ..BodyMeasurementSheet::default()
    });

    assert_eq!(conflict_check.conflicts.len(), 1);

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::SolveBodyMeasurements {
            part: Some(jacket_id),
            height_m: 1.7272,
            bust_m: 0.90,
            underbust_m: 0.78,
            waist_m: 0.70,
            hips_m: 0.96,
            inseam_m: 0.80,
        }),
    );

    let save_path = std::env::temp_dir().join("l16_ui_panels_roundtrip.melyth");

    apply(&mut engine, Action::File(FileAction::Save { path: save_path.clone() }));
    apply(&mut engine, Action::File(FileAction::Open { path: save_path.clone(), load_ui: false }));

    let _ = std::fs::remove_file(&save_path);
    let reloaded_jacket =
        engine.document.project.parts().iter().find(|part| part.name == "HeroJacket").expect("reloaded jacket");

    assert!(reloaded_jacket.custom_properties.iter().any(|property| property.name == "maker_body_measurements"));

    let ball = engine
        .document
        .project
        .parts()
        .iter()
        .find(|part| part.name == "Cube")
        .map(|part| part.id)
        .unwrap_or_else(|| panic!("the start-up scene has a cube"));
    let dials = PhysicsIntentDials { heavier: 0.3, stiffer: -0.2, bouncier: 0.4, wetter: 0.0 };
    let expected = evaluate_physics_intent(PhysicsRealMaterial::Rubber, dials);
    let steps = engine.history.undo_history.position();

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::SetPhysicsMaterialIntent {
            part: Some(ball),
            material: Some("rubber".to_owned()),
            heavier: Some(dials.heavier),
            stiffer: Some(dials.stiffer),
            bouncier: Some(dials.bouncier),
            wetter: Some(dials.wetter),
        }),
    );

    let body = engine
        .document
        .project
        .part(ball)
        .and_then(|part| part.physics.rigid_body.clone())
        .unwrap_or_else(|| panic!("the rubber cube has a rigid body"));

    assert_eq!(
        (body.friction, body.restitution, body.linear_damping),
        (expected.friction, expected.restitution, expected.damping)
    );
    assert!(
        (body.mass - 8.0 * expected.density_kg_m3).abs() < 1e-3 * body.mass,
        "a 2 m cube of rubber weighs its volume times its density: {}",
        body.mass
    );
    assert_eq!(engine.history.undo_history.position(), steps + 1);
    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::SetUnifiedSun {
            azimuth_deg: 45.0,
            elevation_deg: 35.0,
            intensity: Some(4.0),
            color_temp_k: Some(5500.0),
        }),
    );
    apply(&mut engine, Action::Workflow(WorkflowAction::AuditSceneSuns { sun_lamp_count: 1, sky_has_sun_disc: true }));
    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::InspectDarkPixel { pixel_xy: [120, 240], part: Some(jacket_id) }),
    );
}

#[test]
fn a_part_takes_its_material_preset_from_the_parts_list_when_none_is_named() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::AddPartFromPalette { palette_id: "pants".to_owned(), name_override: None }),
    );

    let project = &engine.document.project;
    let pants = project.parts().iter().find(|part| part.name == "Pants").expect("pants").id;
    let cube = project.parts().iter().find(|part| part.name == "Cube").expect("startup cube").id;
    let steps = engine.history.undo_history.position();

    apply(
        &mut engine,
        Action::Workflow(WorkflowAction::ApplyMaterialPreset { part: Some(pants), preset: None, roughness: None }),
    );

    let denim = principled_preset_values(PrincipledPresetKind::ClothDenim);
    let applied = engine
        .document
        .project
        .part(pants)
        .expect("part")
        .custom_properties
        .iter()
        .find(|property| property.name == "maker_material_preset")
        .map(|property| property.value.clone());
    let Some(CustomValue::FloatArray(values)) = applied else { panic!("no preset applied: {applied:?}") };

    assert_eq!(values[..3], denim.base_color.map(f64::from));
    assert_eq!(engine.history.undo_history.position(), steps + 1);

    let refused = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::Workflow(WorkflowAction::ApplyMaterialPreset { part: Some(cube), preset: None, roughness: None }),
    );

    assert_eq!(refused.err().map(|error| error.kind()), Some("preset_none_in_parts_list"));
    assert_eq!(engine.history.undo_history.position(), steps + 1);
}
