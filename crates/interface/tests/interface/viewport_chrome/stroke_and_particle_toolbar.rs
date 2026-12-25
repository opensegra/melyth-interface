use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;
use melyth_action_values::grease_pencil::mode_parts::GreasePencilModeParts;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::actions_physics::particle_edit_action::ParticleEditAction;
use melyth_actions::grease_pencil_data_action::GreasePencilDataAction;
use melyth_actions::operator_ids::Action;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_document_tools::history::execute::Source;
use melyth_engine_session::tool_mode_facts::ToolModeFacts;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;
use melyth_interface::viewport_chrome::default_tool::default_tool_title;
use melyth_interface::viewport_chrome::melyth_header_menus::header_menus_of;
use melyth_interface::viewport_chrome::melyth_tool_tables::tool_groups_of;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::mode_toggle_action;
use melyth_interface::viewport_chrome::tool_slots::ToolEntry;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

fn group_titles(mode: ChromeMode) -> Vec<Vec<String>> {
    tool_groups_of(mode, None, ToolModeFacts::default())
        .into_iter()
        .map(|group| group.slots.into_iter().flat_map(|slot| slot.members).map(|entry| entry.title).collect())
        .collect()
}

fn entries_of(mode: ChromeMode) -> Vec<ToolEntry> {
    tool_groups_of(mode, None, ToolModeFacts::default())
        .into_iter()
        .flat_map(|group| group.slots)
        .flat_map(|slot| slot.members)
        .collect()
}

fn titled(titles: &[&str]) -> Vec<String> {
    titles.iter().map(|title| (*title).to_owned()).collect()
}

const ANNOTATE: [&str; 4] = ["Annotate", "Annotate Line", "Annotate Polygon", "Annotate Eraser"];

#[test]
fn particle_edit_lists_the_references_select_cursor_and_seven_brushes() {
    assert_eq!(
        group_titles(ChromeMode::ParticleEdit),
        vec![
            titled(&["Tweak", "Select Box", "Select Circle", "Select Lasso", "Cursor"]),
            titled(&["Comb", "Smooth", "Add", "Length", "Puff", "Cut", "Weight"]),
        ]
    );
    assert_eq!(default_tool_title(ChromeMode::ParticleEdit), "Comb");
}

#[test]
fn draw_mode_lists_fill_beside_the_brush_erase_and_primitives() {
    assert_eq!(
        group_titles(ChromeMode::PaintGreasePencil),
        vec![
            titled(&["Cursor"]),
            titled(&["Brush", "Erase", "Fill", "Box", "Circle", "Line", "Polyline", "Arc", "Curve"]),
            titled(&["Trim"]),
            titled(&["Eyedropper"]),
            titled(&["Interpolate"]),
        ]
    );
}

#[test]
fn stroke_weight_and_vertex_modes_list_blur() {
    let weight = titled(&["Brush", "Blur", "Average", "Smear"]);
    let vertex = titled(&["Brush", "Blur", "Average", "Smear", "Replace"]);

    assert_eq!(group_titles(ChromeMode::WeightGreasePencil), vec![weight, titled(&ANNOTATE)]);
    assert_eq!(group_titles(ChromeMode::VertexGreasePencil), vec![vertex, titled(&ANNOTATE)]);
    assert_eq!(group_titles(ChromeMode::SculptGreasePencil), vec![titled(&["Brush", "Clone"]), titled(&ANNOTATE)]);
}

#[test]
fn particle_brushes_name_the_part_they_arrive_in_and_stroke_brushes_work() {
    let particle = entries_of(ChromeMode::ParticleEdit);
    let comb = particle.iter().find(|entry| entry.title == "Comb");
    let cursor = particle.iter().find(|entry| entry.title == "Cursor");

    assert_eq!(comb.and_then(|entry| entry.arrives.as_deref()), Some("#155"));
    assert!(comb.is_some_and(|entry| entry.uses_brushes));
    assert_eq!(cursor.and_then(|entry| entry.arrives.as_deref()), None);

    for mode in ChromeMode::GREASE_PENCIL_MODES {
        let brush = entries_of(mode).into_iter().find(|entry| entry.title == "Brush");

        assert!(brush.is_some_and(|entry| entry.arrives.is_none() && entry.uses_brushes), "{mode:?}");
    }
}

#[test]
fn particle_and_stroke_modes_show_their_header_menus() {
    let menu_ids = |mode| header_menus_of(mode, None).into_iter().map(|menu| menu.menu_id).collect::<Vec<_>>();

    assert_eq!(menu_ids(ChromeMode::ParticleEdit)[1..], ["VIEW3D_MT_select_particle", "VIEW3D_MT_particle"]);
    assert_eq!(menu_ids(ChromeMode::PaintGreasePencil)[1..], ["VIEW3D_MT_paint_grease_pencil"]);
    assert_eq!(menu_ids(ChromeMode::WeightGreasePencil)[1..], ["VIEW3D_MT_weight_grease_pencil"]);
    assert_eq!(menu_ids(ChromeMode::SculptGreasePencil).len(), 1);
}

#[test]
fn every_new_mode_round_trips_and_toggles_through_its_own_action() {
    for mode in ChromeMode::GREASE_PENCIL_MODES {
        assert_eq!(ChromeMode::from_identifier(mode.identifier()), Some(mode));
        assert_eq!(mode.tool_record_mode(None), Some(mode.identifier()));
        assert!(matches!(mode_toggle_action(mode), Some(Action::Object(_))));
    }

    assert_eq!(ChromeMode::from_identifier("PARTICLE_EDIT"), Some(ChromeMode::ParticleEdit));
    assert_eq!(ChromeMode::ParticleEdit.tool_record_mode(None), Some("PARTICLE"));
    assert!(matches!(
        mode_toggle_action(ChromeMode::ParticleEdit),
        Some(Action::ParticleEdit(ParticleEditAction::ParticleEditToggle))
    ));
}

#[test]
fn the_engine_reports_particle_edit_and_stroke_paint_modes_to_the_toolbar() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let Some(active) = engine.document.project.active_part() else {
        panic!("the startup scene has an active object");
    };

    engine
        .history
        .undo_history
        .execute(&mut engine.document.project, Command::SetParticleEditing { parts: vec![active] }, Source::User)
        .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(chrome_mode_of(&*engine.published_snapshot()), ChromeMode::ParticleEdit);

    engine
        .history
        .undo_history
        .execute(&mut engine.document.project, Command::SetParticleEditing { parts: Vec::new() }, Source::User)
        .unwrap_or_else(|error| panic!("{error}"));

    let stroke = apply_action(
        &mut engine,
        ActionContext { window: None, source: Source::User },
        Action::GreasePencilData(GreasePencilDataAction::GreasePencilAdd {
            kind: Some(GreasePencilTemplateKind::Stroke),
            radius_metres: None,
            location_metres: None,
            reference_euler_radians: None,
            stroke_depth_order: None,
            use_lights: None,
            use_in_front: None,
            stroke_depth_offset: None,
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let Some(drawn) = stroke.created().first().copied().map(PartId) else {
        panic!("Add Grease Pencil names the object it made: {stroke:?}");
    };

    engine
        .history
        .undo_history
        .execute(
            &mut engine.document.project,
            Command::SetGreasePencilMode {
                mode: Some(GreasePencilModeParts { mode: ObjectMode::PaintGreasePencil, parts: vec![drawn] }),
            },
            Source::User,
        )
        .unwrap_or_else(|error| panic!("{error}"));

    let snapshot = engine.published_snapshot();

    assert_eq!(chrome_mode_of(&*snapshot), ChromeMode::PaintGreasePencil);
    assert!(snapshot.project().active_grease_pencil_mode().is_some());
}

#[test]
fn sculpt_curves_lists_the_references_brush_selection_density_add_and_delete() {
    let first = group_titles(ChromeMode::SculptCurves).into_iter().next().unwrap_or_default();
    let icons: Vec<(String, String)> =
        entries_of(ChromeMode::SculptCurves).into_iter().take(5).map(|entry| (entry.title, entry.icon)).collect();

    assert_eq!(
        first,
        titled(&["Brush", "Selection Paint", "Density", "Add", "Delete"]),
        "space_toolsystem_toolbar.py VIEW3D_PT_tools_active SCULPT_CURVES"
    );
    assert_eq!(icons[3], ("Add".to_owned(), "ops.curves.sculpt_add".to_owned()), "_defs_curves_sculpt.add");
    assert_eq!(icons[2], ("Density".to_owned(), "ops.curves.sculpt_density".to_owned()), "_defs_curves_sculpt.density");
}

#[test]
fn every_draw_mode_tool_works() {
    for entry in entries_of(ChromeMode::PaintGreasePencil) {
        assert_eq!(entry.arrives, None, "{}", entry.title);
    }
}
