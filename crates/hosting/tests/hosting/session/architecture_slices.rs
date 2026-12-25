#![cfg(test)]
use melyth_application::engine_connection::connect_application_engine;
use melyth_document_tools::model::project_assembly::ProjectAssembly;
use melyth_document_tools::modifier_stack::ModifierRules;

use melyth_engine_library as _;
use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::document::modifier_stack::Modifier;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::object::ObjectAddAction;
use melyth_actions_core::action_performed::performed::Performed;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::heap_tally::{heap_in_use_bytes, heap_peak_bytes, restart_heap_peak};
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::TreePartId as TreePart;
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface::tree::paint_instance::PaintInstance;
use melyth_interface::tree::widget_content::WidgetContent;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::select_core::engine::engine_core::Engine;

const OBJECTS: usize = 1_000;
const SUBDIVISION_LEVELS: i64 = 3;
const READ_FIELDS: [DataField; 6] = [
    DataField::Name,
    DataField::Selection,
    DataField::Hidden,
    DataField::Transform,
    DataField::Modifiers,
    DataField::Mesh,
];
const WIDGETS_PER_PANEL: usize = 12;
const SPHERE_SEGMENTS: u32 = 256;
const SPHERE_RINGS: u32 = 128;
const STEPS: usize = 40;
const INTERACTION_BUDGET_MILLISECONDS: f64 = 1.0;
const PEAK_BUDGET_MEGABYTES: f64 = 130.0;

fn megabytes(bytes: usize) -> f64 {
    bytes as f64 / (1024.0 * 1024.0)
}

#[derive(Clone, Copy)]
struct RowContent {
    glyph_count: u16,
}

impl WidgetContent for RowContent {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        20.0
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        for position in 0..usize::from(self.glyph_count) {
            items.push(PaintInstance {
                rect: [rect.x + position as f32 * 7.0, rect.y + 4.0, 7.0, 12.0],
                colour: [230, 230, 230, 255],
                atlas_region: [position as u16, 0, 7, 12],
                ..PaintInstance::default()
            });
        }
    }
}

fn context() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

fn milliseconds(at: Instant) -> f64 {
    at.elapsed().as_secs_f64() * 1000.0
}

fn median(mut taken: Vec<f64>) -> f64 {
    taken.sort_by(f64::total_cmp);

    taken[taken.len() / 2]
}

fn heavy_scene() -> (Engine, Vec<PartId>) {
    let mut project = ProjectAssembly::startup();
    let cube = project.parts().iter().find(|part| part.kind.is_mesh()).cloned().expect("the startup cube");
    let mut subdivision = Modifier::new("SUBSURF", |_| false).expect("a subdivision modifier");

    subdivision.settings.write("levels", &PropertyValue::Int(SUBDIVISION_LEVELS));
    project.parts_mut().retain(|part| !part.kind.is_mesh());

    let mut objects = Vec::with_capacity(OBJECTS);

    for index in 0..OBJECTS {
        let id = PartId(project.alloc_id());
        let mut placed = cube.clone();

        placed.id = id;
        placed.name = format!("Cube {index}");
        placed.transform.translation_metres = [(index % 40) as f32 * 3.0, 0.0, (index / 40) as f32 * 3.0];
        placed.modifiers = vec![subdivision.clone()];
        project.parts_mut().push(placed);
        objects.push(id);
    }

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::built_from(project.finish());

    engine.wait_for_evaluation();
    engine.history.published.take();

    (engine, objects)
}

fn interface_reading(objects: &[PartId]) -> InterfaceTree<RowContent> {
    let part = TreePart::TEST;
    let mut tree = InterfaceTree::with_capacity(objects.len() * READ_FIELDS.len() * 11 / 10);
    let window = tree.add_window(part);
    let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, part).expect("workspace");
    let area = tree.add_container(workspace, InterfaceNodeKind::Area, part).expect("area");
    let region = tree.add_container(area, InterfaceNodeKind::Region, part).expect("region");
    let mut panel = tree.add_container(region, InterfaceNodeKind::Panel, part).expect("panel");
    let mut in_panel = 0;

    for object in objects {
        for field in READ_FIELDS {
            if in_panel == WIDGETS_PER_PANEL {
                panel = tree.add_container(region, InterfaceNodeKind::Panel, part).expect("panel");
                in_panel = 0;
            }

            tree.add_widget(panel, part, RowContent { glyph_count: 10 }, &[DataKey::of(object.0, field)])
                .expect("widget");
            in_panel += 1;
        }
    }

    tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 400.0, height: 1_000_000.0 }, &mut ())
        .expect("rect");
    tree.clear_frame_changes();

    tree
}

fn translate(engine: &mut Engine) -> Performed {
    apply_action(
        engine,
        context(),
        Action::Interface(InterfaceAction::Translate {
            value_metres: [0.01, 0.0, 0.0],
            orient: Default::default(),
            constraint_axis: [true, false, false],
            editing: Default::default(),
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"))
}

#[test]
#[ignore = "architecture score: run by `xtask architecture-score`, which records each figure and fails when a passing slice stops passing"]
fn moving_one_of_a_thousand_subdivided_objects_reaches_only_its_readers_within_the_interaction_budget() {
    restart_heap_peak();

    let (mut engine, objects) = heavy_scene();
    let moved = objects[OBJECTS / 2];
    let mut tree = interface_reading(&objects);
    let held_after_building = heap_in_use_bytes();

    engine
        .execute(Command::SetSelection { selected: vec![moved], active: Some(moved) }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine.history.published.take();

    let mut action_taken = Vec::with_capacity(STEPS);
    let mut tree_taken = Vec::with_capacity(STEPS);
    let mut evaluation_taken = Vec::with_capacity(STEPS);
    let mut widgets_refreshed = 0;
    let mut changed_owners = Vec::new();

    for _ in 0..STEPS {
        let at = Instant::now();
        let performed = translate(&mut engine);

        action_taken.push(milliseconds(at));

        let at = Instant::now();
        let radius = tree.apply_change_set(performed.changed(), |_, _, row| row.glyph_count = 11, &mut ());

        tree_taken.push(milliseconds(at));
        tree.clear_frame_changes();

        let at = Instant::now();

        engine.refresh_solved_meshes();
        evaluation_taken.push(milliseconds(at));
        widgets_refreshed = radius.widgets_refreshed;
        changed_owners = performed.changed().iter().map(|key| key.key.owner_id).collect();
    }

    let peak = megabytes(heap_peak_bytes());
    let held = megabytes(held_after_building);
    let action = median(action_taken);
    let reaching = median(tree_taken);
    let evaluation = median(evaluation_taken);

    println!(
        "SLICE coordination, {OBJECTS} objects at subdivision {SUBDIVISION_LEVELS}, {} widgets: action {action:.3} ms, tree {reaching:.3} ms, evaluation after it {evaluation:.3} ms, {widgets_refreshed} widgets refreshed, heap held {held:.1} MB, heap peak {peak:.1} MB",
        OBJECTS * READ_FIELDS.len()
    );

    changed_owners.sort_unstable();
    changed_owners.dedup();
    assert_eq!(changed_owners, vec![moved.0], "the move changes only the moved object's keys");
    assert!(
        (1..=READ_FIELDS.len() as u32).contains(&widgets_refreshed),
        "only the moved object's readers refresh, {widgets_refreshed} did"
    );
    assert!(
        action + reaching < INTERACTION_BUDGET_MILLISECONDS,
        "action {action:.3} ms + tree {reaching:.3} ms is over the {INTERACTION_BUDGET_MILLISECONDS} ms interaction budget"
    );
    assert!(
        evaluation < INTERACTION_BUDGET_MILLISECONDS,
        "evaluating after moving one object takes {evaluation:.3} ms, over the {INTERACTION_BUDGET_MILLISECONDS} ms budget: the evaluation walks every object"
    );
    assert!(peak < PEAK_BUDGET_MEGABYTES, "the heap peaks at {peak:.1} MB, over the {PEAK_BUDGET_MEGABYTES} MB cap");
}

#[test]
#[ignore = "architecture score: run by `xtask architecture-score`, which records each figure and fails when a passing slice stops passing"]
fn moving_every_vertex_of_a_dense_sphere_in_edit_mode_meets_the_interaction_budget() {
    restart_heap_peak();

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let performed = apply_action(
        &mut engine,
        context(),
        Action::ObjectAdd(ObjectAddAction::AddUvSphere {
            generate_uvs: Some(false),
            segments: Some(SPHERE_SEGMENTS),
            rings: Some(SPHERE_RINGS),
            radius_metres: None,
            name: None,
            align: None,
            location_metres: None,
            reference_euler_radians: None,
            scale: None,
        }),
    )
    .unwrap_or_else(|error| panic!("{error}"));
    let sphere = performed.created().iter().find_map(|id| engine.document.project.parts().by_id(PartId(*id)));
    let sphere = sphere.map(|part| part.id).expect("the sphere is created");

    engine
        .execute(Command::SetEditMode { parts: vec![sphere] }, Source::User, None)
        .unwrap_or_else(|error| panic!("{error}"));
    engine.history.published.take();

    let mut taken = Vec::with_capacity(STEPS);
    let mut owners = Vec::new();

    for _ in 0..STEPS {
        let at = Instant::now();
        let performed = translate(&mut engine);

        engine.refresh_solved_meshes();
        taken.push(milliseconds(at));
        owners = performed.changed().iter().map(|key| key.key.owner_id).collect();
    }

    let step = median(taken);
    let peak = megabytes(heap_peak_bytes());

    println!(
        "SLICE dense edit, {SPHERE_SEGMENTS}x{SPHERE_RINGS} sphere, every vertex moved: {step:.3} ms a step, heap peak {peak:.1} MB"
    );

    let sphere_mesh = engine.document.project.parts().by_id(sphere).and_then(|part| part.mesh);
    let sphere_mesh = sphere_mesh.map(|mesh| mesh.0).expect("the sphere has mesh data");

    owners.sort_unstable();
    owners.dedup();
    assert_eq!(owners, vec![sphere_mesh], "the edit changes only the sphere's mesh data");
    assert!(
        step < INTERACTION_BUDGET_MILLISECONDS,
        "a step takes {step:.3} ms, over the {INTERACTION_BUDGET_MILLISECONDS} ms budget"
    );
    assert!(peak < PEAK_BUDGET_MEGABYTES, "the heap peaks at {peak:.1} MB, over the {PEAK_BUDGET_MEGABYTES} MB cap");
}
