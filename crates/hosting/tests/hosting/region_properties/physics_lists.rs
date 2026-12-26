use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::modifiers::color_ramps::ModifierRamp;
use melyth_action_values::sculpt_paint::physics_dynamic::DynamicPaintType;
use melyth_actions::actions_physics::boid_action::BoidAction;
use melyth_actions::actions_physics::dynamic_paint_action::DynamicPaintAction;
use melyth_actions::actions_physics::particle_action::ParticleAction;
use melyth_actions::actions_physics::point_cache_action::PointCacheAction;
use melyth_actions::actions_physics::point_cache_action::PointCacheKind;
use melyth_actions::actions_physics::point_cache_action::PointCacheTarget;
use melyth_actions::data::DataAction;
use melyth_actions::object::modifier_actions::modifier_action::ModifierAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::session_client_core::job_runner::start_or_apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_engine_session::physics_facts::{PartPhysicsFacts, ParticleSystemLists};
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::operations::row_operation::RampEdit;
use melyth_interface::panels::content_panels::panels_with_content;
use melyth_interface::panels::list_site::card_list_key;
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::properties_content::ListRowOperator;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::melyth_region_list_rows::ListRowRequest;
use melyth_interface::region::melyth_region_physics_lists::BOID_RULES;
use melyth_interface::region::melyth_region_physics_lists::CANVAS_SURFACES;
use melyth_interface::region::melyth_region_physics_lists::DYNAMIC_PAINT_CARD;
use melyth_interface::region::melyth_region_physics_lists::INSTANCE_WEIGHTS;
use melyth_interface::region::melyth_region_physics_lists::PARTICLES_CARD;
use melyth_interface::region::melyth_region_physics_lists::POINT_CACHES;
use melyth_interface::region::melyth_region_physics_lists::TARGETS;
use melyth_interface::region::melyth_region_physics_lists::physics_card_row_request;
use melyth_interface::region::melyth_region_widgets::ramp_stop_request;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

use melyth_hosting::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_interface::region::melyth_region_lists::list_row_request;

const PARTICLES_TAB: &str = "particles";

fn apply(engine: &mut Engine, action: Action) {
    let context = ActionContext { window: None, source: Source::User };

    start_or_apply_action(engine, context, action).unwrap_or_else(|error| panic!("{error}"));
}

fn cube_with_two_particle_systems() -> (Engine, PartId) {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let cube =
        engine.document.project.parts().iter().find(|part| part.name == "Cube").map_or(PartId(0), |part| part.id);

    let selected = engine.document.project.selected_parts().clone();

    engine
        .execute(Command::SetSelection { selected, active: Some(cube) }, Source::User, None)
        .unwrap_or_else(|error| panic!("the cube is active: {error}"));

    apply(&mut engine, Action::Particle(ParticleAction::ParticleSystemAdd { part: Some(cube) }));
    apply(&mut engine, Action::Particle(ParticleAction::ParticleSystemAdd { part: Some(cube) }));
    apply(
        &mut engine,
        Action::PointCache(PointCacheAction::Add {
            target: PointCacheTarget { part: Some(cube), kind: PointCacheKind::Particles, slot: Some(1) },
        }),
    );

    (engine, cube)
}

fn operator_ids(nodes: &[PanelRow], ids: &mut Vec<String>) {
    for node in nodes {
        match node {
            PanelRow::Operator { operation, .. } => ids.push(operation.control_id()),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::Shown { children, .. } => operator_ids(children, ids),
            _ => {}
        }
    }
}

#[test]
fn each_particle_cards_cache_list_holds_only_its_own_caches() {
    let (mut engine, cube) = cube_with_two_particle_systems();
    let snapshot = engine.published_snapshot();
    let content = properties_content_of(&*snapshot, Some(cube), None);

    assert_eq!(content.physics.len(), 2, "one card per particle system");
    assert_eq!(content.physics[0].cache_slot, 0);
    assert_eq!(content.physics[1].cache_slot, 1);

    let first = content.list(&card_list_key(Some(0), POINT_CACHES)).map(|list| list.rows.len());
    let second = content.list(&card_list_key(Some(1), POINT_CACHES)).map(|list| list.rows.len());

    assert_eq!(first, Some(1), "the first system keeps its one cache");
    assert_eq!(second, Some(2), "the second system is the one a cache was added to");
    assert_eq!(content.list(&card_list_key(Some(1), POINT_CACHES)).and_then(|list| list.active), Some(1));
}

#[test]
fn a_drawn_cache_row_carries_the_card_it_was_drawn_in() {
    let (mut engine, cube) = cube_with_two_particle_systems();
    let content = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let mut ids = Vec::new();

    for panel in panels_with_content(PARTICLES_TAB, &content) {
        operator_ids(&panel.body, &mut ids);
    }

    let rows: Vec<&String> = ids.iter().filter(|id| id.contains(POINT_CACHES)).collect();

    assert!(rows.iter().any(|id| id.contains("point_caches@0")), "{rows:?}");
    assert!(rows.iter().any(|id| id.contains("point_caches@1")), "{rows:?}");
}

#[test]
fn picking_a_cache_row_asks_for_that_cards_cache_slot() {
    let (mut engine, cube) = cube_with_two_particle_systems();
    let snapshot = engine.published_snapshot();
    let content = properties_content_of(&*snapshot, Some(cube), None);
    let row = ListRowOperator { list: card_list_key(Some(1), POINT_CACHES), index: 1 };
    let held = &*snapshot;

    let Some(ListRowRequest::Action(request)) = list_row_request(&content, held, &row) else {
        panic!("the second system's second cache row asks for an action");
    };

    assert_eq!(
        *request,
        Action::PointCache(PointCacheAction::SetActive {
            target: PointCacheTarget { part: Some(cube), kind: PointCacheKind::Particles, slot: Some(1) },
            index: 1,
        })
    );
}

#[test]
fn picking_a_target_row_writes_that_cards_own_active_index() {
    let (mut engine, cube) = cube_with_two_particle_systems();
    let snapshot = engine.published_snapshot();
    let content = properties_content_of(&*snapshot, Some(cube), None);
    let held = &*snapshot;
    let request = physics_card_row_request(&content, held, (1, TARGETS), 0);

    let Some(ListRowRequest::Property { path, index }) = request else { panic!("a target row writes a property") };

    assert_eq!(path, format!("{}.active_particle_target_index", content.physics[1].path));
    assert!(path.contains("particle_systems[1]"), "{path}");
    assert_eq!(index, 0);
}

fn pick_row(engine: &mut Engine, content: &PropertiesContent, row: &ListRowOperator) {
    let snapshot = engine.published_snapshot();
    let Some(request) = list_row_request(content, &*snapshot, row) else { panic!("{}: no request", row.id()) };

    match request {
        ListRowRequest::Action(action) => apply(engine, *action),
        ListRowRequest::Property { path, index } => {
            let parsed = PropertyPath::parse(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
            let action = Action::Data(DataAction::SetProperty {
                path: parsed,
                value: PropertyValue::Int(index),
                scope: Default::default(),
                gesture: None,
            });
            let context = ActionContext { window: None, source: Source::User };

            start_or_apply_action(engine, context, action).unwrap_or_else(|error| panic!("{path}: {error}"));
        }
    }
}

fn cube_with_one_particle_system() -> (Engine, PartId) {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let cube =
        engine.document.project.parts().iter().find(|part| part.name == "Cube").map_or(PartId(0), |part| part.id);

    let selected = engine.document.project.selected_parts().clone();

    engine
        .execute(Command::SetSelection { selected, active: Some(cube) }, Source::User, None)
        .unwrap_or_else(|error| panic!("the cube is active: {error}"));

    apply(&mut engine, Action::Particle(ParticleAction::ParticleSystemAdd { part: Some(cube) }));

    (engine, cube)
}

fn physics_of(engine: &mut Engine, part: PartId) -> PartPhysicsFacts {
    let facts = engine.published_snapshot().physics_facts(Some(part));

    facts.part.unwrap_or_else(|| panic!("the part is in the snapshot"))
}

fn first_system_of(engine: &mut Engine, part: PartId) -> ParticleSystemLists {
    let mut systems = physics_of(engine, part).particle_system_lists;

    systems.remove(0)
}

fn card_of_kind(content: &PropertiesContent, kind: &str) -> usize {
    let drawn: Vec<&String> = content.physics.iter().map(|card| &card.kind).collect();

    let found = content.physics.iter().position(|card| card.kind == kind);

    found.unwrap_or_else(|| panic!("no {kind} card in {drawn:?}"))
}

#[test]
fn picking_a_boid_rule_row_moves_the_active_states_own_rule_index() {
    let (mut engine, cube) = cube_with_one_particle_system();

    apply(&mut engine, Action::Boid(BoidAction::RuleAdd { rule_type: None, part: Some(cube) }));

    let content = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let card = card_of_kind(&content, PARTICLES_CARD);

    assert_eq!(content.list(&card_list_key(Some(card), BOID_RULES)).map(|list| list.rows.len()), Some(3));
    assert_eq!(
        first_system_of(&mut engine, cube).boid_rules.map(|rows| rows.active),
        Some(2),
        "the rule just added is active"
    );

    pick_row(&mut engine, &content, &ListRowOperator { list: card_list_key(Some(card), BOID_RULES), index: 0 });

    assert_eq!(first_system_of(&mut engine, cube).boid_rules.map(|rows| rows.active), Some(0));
}

#[test]
fn picking_an_instance_weight_row_moves_that_cards_own_active_weight() {
    let (mut engine, cube) = cube_with_one_particle_system();
    let mut all = engine.document.project.particle_settings().iter().cloned().collect::<Vec<_>>();

    all[0].settings.instance_weights.push(Default::default());
    all[0].settings.instance_weights.push(Default::default());
    engine
        .execute(Command::SetParticleSettings { particle_settings: all }, Source::User, None)
        .expect("the weights are set");

    let content = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let card = card_of_kind(&content, PARTICLES_CARD);

    assert_eq!(content.list(&card_list_key(Some(card), INSTANCE_WEIGHTS)).map(|list| list.rows.len()), Some(2));
    assert_eq!(first_system_of(&mut engine, cube).instance_weights.map(|rows| rows.active), Some(0));

    pick_row(&mut engine, &content, &ListRowOperator { list: card_list_key(Some(card), INSTANCE_WEIGHTS), index: 1 });

    assert_eq!(first_system_of(&mut engine, cube).instance_weights.map(|rows| rows.active), Some(1));
}

#[test]
fn picking_a_canvas_surface_row_moves_the_canvass_active_surface() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let cube =
        engine.document.project.parts().iter().find(|part| part.name == "Cube").map_or(PartId(0), |part| part.id);

    let selected = engine.document.project.selected_parts().clone();

    engine
        .execute(Command::SetSelection { selected, active: Some(cube) }, Source::User, None)
        .expect("the cube is active");

    apply(
        &mut engine,
        Action::Modifier(ModifierAction::AddModifier {
            modifier_type: "DYNAMIC_PAINT".to_owned(),
            use_selected_objects: false,
        }),
    );
    apply(&mut engine, Action::DynamicPaint(DynamicPaintAction::TypeToggle { paint_type: None }));
    apply(&mut engine, Action::DynamicPaint(DynamicPaintAction::SurfaceSlotAdd));

    let content = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let card = card_of_kind(&content, DYNAMIC_PAINT_CARD);

    assert_eq!(content.list(&card_list_key(Some(card), CANVAS_SURFACES)).map(|list| list.rows.len()), Some(2));
    assert_eq!(physics_of(&mut engine, cube).canvas_surfaces.map(|rows| rows.active), Some(1));

    pick_row(&mut engine, &content, &ListRowOperator { list: card_list_key(Some(card), CANVAS_SURFACES), index: 0 });

    assert_eq!(physics_of(&mut engine, cube).canvas_surfaces.map(|rows| rows.active), Some(0));
    assert_eq!(content.physics[card].cache_slot, 1, "the card drew the surface that was active");
}

#[test]
fn both_ramps_of_a_paint_brush_are_drawn_and_a_new_stop_goes_to_its_own_ramp() {
    let (mut engine, cube) = cube_with_two_particle_systems();

    apply(
        &mut engine,
        Action::Modifier(ModifierAction::AddModifier {
            modifier_type: "DYNAMIC_PAINT".to_owned(),
            use_selected_objects: false,
        }),
    );
    apply(
        &mut engine,
        Action::DynamicPaint(DynamicPaintAction::TypeToggle { paint_type: Some(DynamicPaintType::Brush) }),
    );

    let content = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let mut ids = Vec::new();

    for panel in panels_with_content("physics", &content) {
        operator_ids(&panel.body, &mut ids);
    }

    for ramp in [ModifierRamp::PaintFalloff, ModifierRamp::PaintVelocity] {
        assert!(ids.iter().any(|id| id.contains(ramp.field_path())), "{ramp:?} has its buttons: {ids:?}");
    }

    let Some((_, shown)) =
        content.ramps.iter().find(|(family, _)| family.ends_with(ModifierRamp::PaintVelocity.field_path()))
    else {
        panic!("the velocity ramp is shown");
    };
    let request = ramp_stop_request(&content, &shown.control_id, RampEdit::AddStop)
        .unwrap_or_else(|| panic!("the ramp takes a stop"));

    apply(&mut engine, request);

    let after = properties_content_of(&*engine.published_snapshot(), Some(cube), None);
    let stops = |ramp: ModifierRamp| {
        after.ramps.iter().find(|(family, _)| family.ends_with(ramp.field_path())).map(|(_, found)| found.stops.len())
    };

    assert_eq!(stops(ModifierRamp::PaintVelocity), Some(3));
    assert_eq!(stops(ModifierRamp::PaintFalloff), Some(2));
}
