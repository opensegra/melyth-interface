use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{
    DrawnNode, NodeEditorKind, NodeEditorSnapshot, NodeShape, TreeRect,
};
use melyth_interface::node_editor::node_view_navigation::{BACKDROP_ZOOM_STEP, NodeViewNavigation};

fn node(identifier: i32, left: f32, width: f32, shape: NodeShape) -> DrawnNode {
    DrawnNode {
        identifier,
        shape,
        rect: TreeRect { left, top: 0.0, width, height: 100.0 },
        selected: identifier == 1,
        ..DrawnNode::default()
    }
}

fn region_of(nodes: Vec<DrawnNode>) -> NodeEditorRegion {
    let mut region = NodeEditorRegion::new();

    region.adopt(NodeEditorSnapshot {
        kind: NodeEditorKind::Shader,
        tree: Some(7),
        nodes,
        ..NodeEditorSnapshot::default()
    });

    region
}

fn read(operator: OperatorId, choice: OperatorChoice) -> Option<NodeViewNavigation> {
    NodeViewNavigation::of_operation(&PressedOperation::of_choice(operator, choice))
}

#[test]
fn view_operators_read_as_navigations() {
    let shrink = OperatorChoice::of_parts(vec![ChoicePart::Number { word: ChoiceWord::Factor, number: 0.5 }]);

    assert_eq!(read(OperatorId::NODE_VIEW_ALL, OperatorChoice::default()), Some(NodeViewNavigation::FrameAll));
    assert_eq!(
        read(OperatorId::NODE_BACKIMAGE_ZOOM, OperatorChoice::default()),
        Some(NodeViewNavigation::ZoomBackdrop { factor: BACKDROP_ZOOM_STEP })
    );
    assert_eq!(read(OperatorId::NODE_BACKIMAGE_ZOOM, shrink), Some(NodeViewNavigation::ZoomBackdrop { factor: 0.5 }));
    assert_eq!(read(OperatorId::IMAGE_VIEW_ALL, OperatorChoice::default()), None);
}

#[test]
fn a_lone_node_is_centred_at_the_zoom_shown() {
    let mut region = region_of(vec![node(1, 40.0, 140.0, NodeShape::Node), node(2, 900.0, 140.0, NodeShape::Node)]);

    region.navigate_node_view(NodeViewNavigation::ZoomOut);

    let shown = region.node_view();

    assert!(region.navigate_node_view(NodeViewNavigation::FrameSelected).is_some());

    let framed = region.node_view();
    let middle_x = framed.offset_x + 110.0 * framed.zoom;

    assert_eq!(framed.zoom, shown.zoom);
    assert!((middle_x - 0.5 * framed.canvas.width).abs() < 0.01);
}

#[test]
fn a_lone_frame_is_zoomed_to_fit() {
    let mut region = region_of(vec![node(1, 40.0, 140.0, NodeShape::Frame)]);

    region.navigate_node_view(NodeViewNavigation::ZoomOut);

    let shown = region.node_view().zoom;

    region.navigate_node_view(NodeViewNavigation::FrameAll);

    assert!(region.node_view().zoom > shown);
}

#[test]
fn framing_nothing_and_moving_an_absent_backdrop_do_not_run() {
    let mut region = region_of(Vec::new());

    assert!(region.navigate_node_view(NodeViewNavigation::FrameAll).is_none());
    assert!(region.navigate_node_view(NodeViewNavigation::MoveBackdrop).is_none());
    assert!(region.navigate_node_view(NodeViewNavigation::FitBackdrop).is_none());
}
