use crate::hosted_engine::engine_of;
use melyth_action_values::scripting::texture::node::kinds::TextureNodeKind;
use melyth_action_values::scripting::texture::node::tree::TextureNodeId;
use melyth_action_values::scripting::texture::node::tree::TextureNodeTree;
use melyth_actions::actions_sculpt::sculpt_action::SculptAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::production::production_action::ProductionAction;
use melyth_application::action_composition::apply_action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::engine_host::started_engine_host;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_editor_snapshots::melyth_node_editor_commands::{
    apply_node_editor_operator, apply_node_editor_property,
};
use melyth_hosting::ffi_host::melyth_engine::MelythEngine;
use melyth_interface::node_editor::melyth_node_editor_outcome::NodeEditorAreaRequest;
use melyth_interface::node_editor::melyth_node_editor_outcome::NodeEditorOutcome;
use melyth_interface::node_editor::melyth_node_editor_snapshot::node_editor_snapshot;
use melyth_interface::node_editor::melyth_texture_node_editor::{
    BRUSH_HAS_NO_TEXTURE, USE_NODES_IS_OFF, WORLD_TAKES_NO_TEXTURE, brush_texture, texture_tree_of_place,
};
use melyth_interface::node_editor::node_editor_snapshot::{NodeEditorKind, TextureTreeKind};
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::view_state::node_editor_place::NodeEditorPlace;
use melyth_operators::action_context::ActionContext;
use melyth_scripting_core::project_texture_settings::texture_node_tree::TextureNodeRules;

const CHECKER: i32 = 1;
const OUTPUT: i32 = 0;

fn applied(melyth: &mut MelythEngine, request: Action) -> bool {
    let action = request;

    let context = ActionContext { window: None, source: Source::User };

    apply_action(engine_of(melyth), context, action).is_ok()
}

fn place_of(kind: TextureTreeKind) -> NodeEditorPlace {
    NodeEditorPlace { kind: NodeEditorKind::TextureNodes, texture_kind: kind, ..NodeEditorPlace::default() }
}

fn brush_texture_with_nodes() -> (MelythEngine, NodeEditorPlace) {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut melyth = MelythEngine::started(started_engine_host(0));

    assert!(
        applied(
            &mut melyth,
            Action::Sculpt(SculptAction::NewBrushTexture { mask: Default::default(), paint_mode: None })
        ),
        "the New button adds a brush texture"
    );

    let place = place_of(TextureTreeKind::Brush);
    let snapshot = melyth.engine.published_snapshot();
    let Some(texture) = brush_texture(&*snapshot) else { panic!("the brush now holds a texture") };

    assert!(applied(
        &mut melyth,
        Action::Production(ProductionAction::TextureUseNodes { texture: texture.0, use_nodes: true })
    ));

    (melyth, place)
}

fn tree_of(melyth: &mut MelythEngine, place: &NodeEditorPlace) -> TextureNodeTree {
    match texture_tree_of_place(&*melyth.engine.published_snapshot(), place) {
        Some(tree) => tree.clone(),
        None => panic!("the texture draws its own tree"),
    }
}

fn ran(melyth: &mut MelythEngine, place: &NodeEditorPlace, operator: &NodeEditorOperator) -> NodeEditorOutcome {
    apply_node_editor_operator(melyth, place, operator.clone())
}

#[test]
fn a_brush_texture_with_nodes_draws_its_default_tree() {
    let (mut melyth, place) = brush_texture_with_nodes();
    let snapshot = node_editor_snapshot(&*melyth.engine.published_snapshot(), &place);

    assert_eq!(snapshot.notice, None, "a texture with a tree draws the tree, not a notice");
    assert_eq!(snapshot.nodes.len(), 2, "the reference's default tree is a Checker into an Output");
    assert_eq!(snapshot.links.len(), 1);
    assert!(snapshot.nodes.iter().any(|node| node.idname == "TextureNodeChecker"));
    assert!(snapshot.nodes.iter().any(|node| node.idname == "TextureNodeOutput"));
}

#[test]
fn each_texture_type_the_reference_resolves_nothing_for_says_so() {
    let (mut melyth, _) = brush_texture_with_nodes();
    let world = place_of(TextureTreeKind::World);
    let world_snapshot = node_editor_snapshot(&*melyth.engine.published_snapshot(), &world);

    assert_eq!(world_snapshot.notice.as_deref(), Some(WORLD_TAKES_NO_TEXTURE));
    assert!(world_snapshot.nodes.is_empty());

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut bare = MelythEngine::started(started_engine_host(0));
    let brush = place_of(TextureTreeKind::Brush);

    assert_eq!(
        node_editor_snapshot(&*bare.engine.published_snapshot(), &brush).notice.as_deref(),
        Some(BRUSH_HAS_NO_TEXTURE)
    );
    assert!(applied(
        &mut bare,
        Action::Sculpt(SculptAction::NewBrushTexture { mask: Default::default(), paint_mode: None })
    ));
    assert_eq!(
        node_editor_snapshot(&*bare.engine.published_snapshot(), &brush).notice.as_deref(),
        Some(USE_NODES_IS_OFF)
    );
}

#[test]
fn a_click_activates_a_texture_node_and_a_drag_moves_it() {
    let (mut melyth, place) = brush_texture_with_nodes();
    let clicked = NodeEditorOperator::SelectClick { node: Some(OUTPUT), extend: false, deselect_all: true };

    assert_eq!(ran(&mut melyth, &place, &clicked), NodeEditorOutcome::Applied(true));
    assert_eq!(tree_of(&mut melyth, &place).active, Some(TextureNodeId(0)));

    let before = tree_of(&mut melyth, &place);
    let Some(moved_from) = before.node(TextureNodeId(0)).map(|node| node.location) else {
        panic!("the Output is in the tree")
    };

    let dragged =
        NodeEditorOperator::Translate { offset: [20.0, -5.0], snap: false, detach_links: false, insert: None };

    assert_eq!(ran(&mut melyth, &place, &dragged), NodeEditorOutcome::Applied(true));

    let after = tree_of(&mut melyth, &place);
    let Some(moved_to) = after.node(TextureNodeId(0)).map(|node| node.location) else {
        panic!("the Output is still in the tree")
    };

    assert_eq!(moved_to, [moved_from[0] + 20.0, moved_from[1] - 5.0]);
}

#[test]
fn a_row_sets_a_texture_nodes_property_and_its_unlinked_input() {
    let (mut melyth, place) = brush_texture_with_nodes();
    let named = ShownValue::Text("Mask".to_owned());

    assert_eq!(
        apply_node_editor_property(
            &mut melyth,
            &place,
            &format!("node.{OUTPUT}.property.string.output_name"),
            &named,
            None
        ),
        NodeEditorOutcome::Applied(true)
    );

    let tree = tree_of(&mut melyth, &place);
    let Some(output) = tree.node(TextureNodeId(0)) else { panic!("the Output is in the tree") };

    assert!(matches!(&output.kind, TextureNodeKind::Output { output_name, .. } if output_name == "Mask"));

    let colour = ShownValue::Reals(vec![1.0, 0.0, 0.0, 1.0]);

    assert_eq!(
        apply_node_editor_property(&mut melyth, &place, &format!("node.{CHECKER}.input.rgba.in_0"), &colour, None),
        NodeEditorOutcome::Applied(true)
    );

    let changed = tree_of(&mut melyth, &place);
    let Some(checker) = changed.node(TextureNodeId(1)) else { panic!("the Checker is in the tree") };

    assert_eq!(checker.input_value(0), [1.0, 0.0, 0.0, 1.0]);
}

#[test]
fn the_header_switches_texture_type_and_turns_nodes_off() {
    let (mut melyth, place) = brush_texture_with_nodes();
    let chosen = ShownValue::Choice("LINESTYLE".to_owned());

    assert_eq!(
        apply_node_editor_property(&mut melyth, &place, "header.texture_type", &chosen, None),
        NodeEditorOutcome::Area(NodeEditorAreaRequest::SetTextureKind(TextureTreeKind::LineStyle))
    );
    assert_eq!(
        apply_node_editor_property(&mut melyth, &place, "header.texture.use_nodes", &ShownValue::Flag(false), None),
        NodeEditorOutcome::Applied(true)
    );
    assert!(
        texture_tree_of_place(&*melyth.engine.published_snapshot(), &place).is_none(),
        "Use Nodes off draws no tree"
    );
    assert_eq!(
        node_editor_snapshot(&*melyth.engine.published_snapshot(), &place).notice.as_deref(),
        Some(USE_NODES_IS_OFF),
        "the header's own toggle is how the reference turns the tree off"
    );
}

#[test]
fn a_muted_node_and_a_cut_link_reach_the_engine() {
    let (mut melyth, place) = brush_texture_with_nodes();
    let clicked = NodeEditorOperator::SelectClick { node: Some(CHECKER), extend: false, deselect_all: true };

    assert_eq!(ran(&mut melyth, &place, &clicked), NodeEditorOutcome::Applied(true));
    assert_eq!(ran(&mut melyth, &place, &NodeEditorOperator::MuteToggle), NodeEditorOutcome::Applied(true));

    let tree = tree_of(&mut melyth, &place);

    assert!(tree.node(TextureNodeId(1)).is_some_and(|node| node.muted));
    assert_eq!(ran(&mut melyth, &place, &NodeEditorOperator::Delete), NodeEditorOutcome::Applied(true));

    let left = tree_of(&mut melyth, &place);

    assert_eq!(left.nodes.len(), 1, "deleting the active node leaves the Output");
    assert!(left.links.is_empty(), "the link it fed is gone with it");
}
