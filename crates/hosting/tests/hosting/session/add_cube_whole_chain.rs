use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::{hosted_engine_of, started_engine_host};
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_actions::data::FileAction;
use melyth_actions::interface::InterfaceAction;
use melyth_application::action_composition::apply_action;
use melyth_action_values::operator_connection::operator_call::{OperatorCall, OperatorOutcome};
use melyth_document_tools::history::execute::Source;
use melyth_action_values::operator_connection::operator_place::OperatorPlace;
use melyth_engine_library as _;
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_hosting::operator_connector::{perform, prepare_operators};
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::operations::operator_routes::OperatorHost;
use melyth_interface::panels::recorded_tables::{operation_of_recorded_row, recorded_menu};
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::{InterfaceNodeId, TreePartId};
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface::tree::paint_instance::PaintInstance;
use melyth_interface::tree::widget_content::WidgetContent;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_operators::editing_element_core::package_files::PackageFilesEngine;
use melyth_operators::select_core::engine::engine_core::Engine;

fn engine_of(melyth: &mut MelythEngine) -> &mut Engine {
    hosted_engine_of(melyth.engine.as_mut()).unwrap_or_else(|| panic!("the application engine"))
}

const ADD_MESH_MENU: &str = "VIEW3D_MT_mesh_add";
const CUBE_LOCATION_METRES: [f32; 3] = [1.0, 2.0, 3.0];

#[derive(Clone, Copy)]
struct ReadingRow {
    refreshes: u16,
}

impl WidgetContent for ReadingRow {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        20.0
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        items.push(PaintInstance { rect: [rect.x, rect.y, 7.0, 12.0], ..PaintInstance::default() });
    }
}

fn user() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

fn pressed_add_cube_entry() -> PressedOperation {
    let Some(menu) = recorded_menu(ADD_MESH_MENU) else {
        panic!("the recorded tables hold {ADD_MESH_MENU}");
    };

    let cube_row = menu
        .rows
        .iter()
        .filter_map(operation_of_recorded_row)
        .find(|operator| *operator == OperatorId::MESH_PRIMITIVE_CUBE_ADD);
    let Some(operator) = cube_row else {
        panic!("{ADD_MESH_MENU} has a Cube entry: {:?}", menu.rows);
    };

    PressedOperation::of_operator(operator)
}

fn parts_of(engine: &Engine) -> Vec<PartId> {
    engine.document.project.parts().iter().map(|part| part.id).collect()
}

fn reading_tree(
    read_keys: &[FieldKey],
    unrelated_keys: &[DataKey],
) -> (InterfaceTree<ReadingRow>, Vec<InterfaceNodeId>, Vec<InterfaceNodeId>) {
    let part = TreePartId::TEST;
    let mut tree = InterfaceTree::with_capacity(read_keys.len() + unrelated_keys.len() + 8);
    let window = tree.add_window(part);
    let workspace = tree
        .add_container(window, InterfaceNodeKind::Workspace, part)
        .unwrap_or_else(|error| panic!("workspace: {error:?}"));
    let area =
        tree.add_container(workspace, InterfaceNodeKind::Area, part).unwrap_or_else(|error| panic!("area: {error:?}"));
    let region =
        tree.add_container(area, InterfaceNodeKind::Region, part).unwrap_or_else(|error| panic!("region: {error:?}"));
    let panel =
        tree.add_container(region, InterfaceNodeKind::Panel, part).unwrap_or_else(|error| panic!("panel: {error:?}"));
    let readers = read_keys
        .iter()
        .map(|key| {
            tree.add_widget(panel, part, ReadingRow { refreshes: 0 }, &[key.key])
                .unwrap_or_else(|error| panic!("reader: {error:?}"))
        })
        .collect();
    let others = unrelated_keys
        .iter()
        .map(|key| {
            tree.add_widget(panel, part, ReadingRow { refreshes: 0 }, &[*key])
                .unwrap_or_else(|error| panic!("non-reader: {error:?}"))
        })
        .collect();

    tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 400.0, height: 2_000.0 }, &mut ())
        .unwrap_or_else(|error| panic!("rect: {error:?}"));
    tree.clear_frame_changes();

    (tree, readers, others)
}

#[test]
fn a_cube_added_from_the_add_menu_reaches_the_engine_in_one_undo_step_and_only_its_readers_refresh() {
    prepare_operators(OperatorHost::Melyth, &[]);

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    engine_of(&mut melyth).wait_for_evaluation();
    engine_of(&mut melyth).history.published.take();

    let pressed = pressed_add_cube_entry();

    assert_eq!(pressed.operator(), Some(OperatorId::MESH_PRIMITIVE_CUBE_ADD));

    let parts_before = parts_of(engine_of(&mut melyth));
    let unrelated: Vec<DataKey> = parts_before.iter().map(|id| DataKey::of(id.0, DataField::Name)).collect();
    let place = OperatorPlace { location: Some(CUBE_LOCATION_METRES), ..OperatorPlace::default() };
    let call = OperatorCall { choice: &OperatorChoice::default(), place, values: &[] };
    let Some(operator) = pressed.operator() else { panic!("the press carries a typed operator") };

    assert_eq!(perform(&mut melyth, operator, &call), OperatorOutcome::Performed);

    let parts_after = parts_of(engine_of(&mut melyth));
    let added: Vec<PartId> = parts_after.iter().copied().filter(|id| !parts_before.contains(id)).collect();

    assert_eq!(added.len(), 1, "one part is added: {added:?}");

    let cube = added[0];
    let published = engine_of(&mut melyth).history.published.take();

    assert!(
        published.iter().any(|key| key.key.owner_id == cube.0),
        "the add publishes a key of the new cube {cube:?}: {published:?}"
    );

    let names_written: Vec<DataKey> = published.iter().map(|key| key.key).collect();
    let unread: Vec<DataKey> = unrelated.into_iter().filter(|key| !names_written.contains(key)).collect();
    let (mut tree, readers, others) = reading_tree(&published, &unread);
    let radius = tree.apply_change_set(published.as_slice(), |_, _, row| row.refreshes += 1, &mut ());

    assert_eq!(radius.widgets_refreshed as usize, readers.len(), "every reader of a published key refreshes");
    assert!(
        others.iter().all(|node| tree.content(*node).ok().flatten().is_some_and(|row| row.refreshes == 0)),
        "no other widget refreshes"
    );

    apply_action(engine_of(&mut melyth), user(), Action::Interface(InterfaceAction::Undo)).expect("undo");

    assert_eq!(parts_of(engine_of(&mut melyth)), parts_before, "one undo step removes the cube");

    apply_action(engine_of(&mut melyth), user(), Action::Interface(InterfaceAction::Redo)).expect("redo");

    assert_eq!(parts_of(engine_of(&mut melyth)), parts_after);

    let added_location = melyth
        .engine
        .project()
        .parts()
        .iter()
        .find(|part| part.id == cube)
        .map(|part| part.transform.in_reference_axes().translation_metres);

    assert_eq!(added_location, Some(CUBE_LOCATION_METRES), "the cube stands where the add placed it");

    let folder = std::env::temp_dir().join(format!("melyth-add-cube-chain-{}", std::process::id()));

    std::fs::create_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));

    let saved = folder.join("Cube.melyth");

    engine_of(&mut melyth).save(&saved).unwrap_or_else(|error| panic!("{error}"));

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut reopened = Engine::new();

    apply_action(&mut reopened, user(), Action::File(FileAction::Open { path: saved, load_ui: false }))
        .expect("reopen");

    let kept = reopened
        .document
        .project
        .parts()
        .iter()
        .find(|part| part.id == cube)
        .map(|part| part.transform.in_reference_axes().translation_metres);

    std::fs::remove_dir_all(&folder).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(kept, Some(CUBE_LOCATION_METRES), "save and load keep the cube where it was added");
}
