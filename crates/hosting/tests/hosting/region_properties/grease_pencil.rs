use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::grease_pencil::grease_pencil_choices::GreasePencilTemplateKind;
use melyth_action_values::grease_pencil::mode_parts::GreasePencilModeParts;
use melyth_action_values::rigging::object::kind::ObjectMode;
use melyth_actions::grease_pencil_data_action::GreasePencilDataAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::session_client_core::job_runner::start_or_apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_hosting::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_hosting::interface_region_content::melyth_region_properties::refresh_properties_editor;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::view_state::properties_subject::PropertiesSubject;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub const STROKE_MODES: [(ObjectMode, &str); 4] = [
    (ObjectMode::PaintGreasePencil, "tool.grease_pencil_paint"),
    (ObjectMode::SculptGreasePencil, "tool.grease_pencil_sculpt"),
    (ObjectMode::VertexGreasePencil, "tool.grease_pencil_vertex_paint"),
    (ObjectMode::WeightGreasePencil, "tool.grease_pencil_weight_paint"),
];

pub fn stroke_name(engine: &EngineSnapshot) -> String {
    let active = engine.project().active_part().unwrap_or_else(|| panic!("the added object is active"));

    engine
        .project()
        .parts()
        .by_id(active)
        .map(|part| part.name.clone())
        .unwrap_or_else(|| panic!("the active object is in the project"))
}

fn stroke_object() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let request = Action::GreasePencilData(GreasePencilDataAction::GreasePencilAdd {
        kind: Some(GreasePencilTemplateKind::Stroke),
        radius_metres: Default::default(),
        location_metres: Default::default(),
        reference_euler_radians: Default::default(),
        stroke_depth_order: Default::default(),
        use_lights: Default::default(),
        use_in_front: Default::default(),
        stroke_depth_offset: Default::default(),
    });
    let action = request;
    let context = ActionContext { window: None, source: Source::User };

    start_or_apply_action(&mut engine, context, action)
        .unwrap_or_else(|error| panic!("a stroke object is added: {error}"));

    engine
}

fn property_paths_of_tab(engine: &EngineSnapshot, tab: &str) -> Vec<String> {
    let subject = PropertiesSubject::showing(tab);
    let mut editor = PropertiesEditor::new(360.0, 4000.0);

    editor.request_tab(tab);
    refresh_properties_editor(&mut editor, engine, &subject);

    let region = editor.active_panels_mut().unwrap_or_else(|| panic!("the tab has a region"));

    region.property_paths().to_vec()
}

#[test]
fn a_stroke_object_names_the_grease_pencil_data_and_material_tables() {
    let mut engine = stroke_object();
    let content = content_of_active(&*engine.published_snapshot());

    assert_eq!(content.table_of("data"), "data.grease_pencil");
    assert_eq!(content.table_of("material"), "material.grease_pencil");
}

#[test]
fn a_mesh_keeps_the_material_table_it_had() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let content = content_of_active(&*engine.published_snapshot());

    assert_eq!(content.table_of("data"), "data.mesh");
    assert_eq!(content.table_of("material"), "material");
}

#[test]
fn a_stroke_objects_owner_roots_reach_its_data_layer_group_and_material_style() {
    let mut engine = stroke_object();
    let name = stroke_name(&*engine.published_snapshot());
    let content = content_of_active(&*engine.published_snapshot());
    let object_data = format!("objects[\"{name}\"].data");
    let active_layer = format!("{object_data}.layers.active");
    let active_group = format!("{object_data}.layer_groups.active");

    assert_eq!(content.root_of("data", "GreasePencil"), Some(object_data.as_str()));
    assert_eq!(content.root_of("data", "GreasePencilLayer"), Some(active_layer.as_str()));
    assert_eq!(content.root_of("data", "GreasePencilTreeNode"), Some(active_layer.as_str()));
    assert_eq!(content.root_of("data", "GreasePencilLayerGroup"), Some(active_group.as_str()));
    assert!(
        content.root_of("material", "MaterialGPencilStyle").is_some_and(|root| root.ends_with(".grease_pencil")),
        "{:?}",
        content.root_of("material", "MaterialGPencilStyle")
    );
}

#[test]
fn the_stroke_data_tabs_rows_resolve_to_the_layer_and_data_paths_the_interface_writes() {
    let mut engine = stroke_object();
    let name = stroke_name(&*engine.published_snapshot());
    let paths = property_paths_of_tab(&*engine.published_snapshot(), "data");
    let object_data = format!("objects[\"{name}\"].data");

    for identifier in ["blend_mode", "opacity", "use_lights"] {
        let wanted = format!("{object_data}.layers.active.{identifier}");

        assert!(paths.contains(&wanted), "{wanted} is not among {paths:?}");
    }

    for identifier in ["onion_mode", "onion_factor", "ghost_before_range", "before_color", "stroke_depth_order"] {
        let wanted = format!("{object_data}.{identifier}");

        assert!(paths.contains(&wanted), "{wanted} is not among {paths:?}");
    }
}

#[test]
fn the_stroke_material_tabs_rows_resolve_to_the_grease_pencil_style_paths() {
    let mut engine = stroke_object();
    let paths = property_paths_of_tab(&*engine.published_snapshot(), "material");

    for identifier in ["mode", "stroke_style", "color", "fill_color", "texture_angle", "pass_index"] {
        let found = paths.iter().any(|path| path.ends_with(&format!(".grease_pencil.{identifier}")));

        assert!(found, "no .grease_pencil.{identifier} row among {paths:?}");
    }
}

#[test]
fn each_stroke_mode_asks_for_its_own_tool_tab() {
    let mut engine = stroke_object();
    let part = engine.document.project.active_part().expect("the added object is active");

    for (mode, tab) in STROKE_MODES {
        let parts = GreasePencilModeParts { mode, parts: vec![part] };

        engine
            .execute(Command::SetGreasePencilMode { mode: Some(parts) }, Source::User, None)
            .expect("the mode is set");

        let content = content_of_active(&*engine.published_snapshot());

        assert_eq!(content.table_of("tool"), tab, "{mode:?}");
    }

    engine.execute(Command::SetGreasePencilMode { mode: None }, Source::User, None).expect("the mode is left");

    assert_eq!(content_of_active(&*engine.published_snapshot()).table_of("tool"), "tool.object");
}

fn content_of_active(engine: &EngineSnapshot) -> PropertiesContent {
    let part = engine.project().active_part();

    properties_content_of(engine, part, None)
}
