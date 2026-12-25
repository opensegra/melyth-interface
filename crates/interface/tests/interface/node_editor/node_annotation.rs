use melyth_action_values::grease_pencil::annotation::AnnotationOwnerKind;
use melyth_actions::annotation_action::{AnnotateMode, AnnotationAction};
use melyth_actions::operator_ids::Action;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::node_editor::node_area_options::NodeAreaOptions;
use melyth_interface::node_editor::node_editor_region::NodeEditorRegion;
use melyth_interface::node_editor::node_editor_snapshot::{NodeEditorKind, NodeEditorSnapshot};
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::region::annotation_rows::AnnotationSubject;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::node_editor_tools::NodeTool;

const FIRST: RegionPoint = RegionPoint { x: 300.0, y: 300.0 };
const SECOND: RegionPoint = RegionPoint { x: 360.0, y: 320.0 };
const THIRD: RegionPoint = RegionPoint { x: 400.0, y: 260.0 };

fn annotating_region(tool: NodeTool) -> NodeEditorRegion {
    let mut region = NodeEditorRegion::new();
    let mut snapshot =
        NodeEditorSnapshot { kind: NodeEditorKind::Shader, tree: Some(3), ..NodeEditorSnapshot::default() };

    snapshot.annotation.canvas.subject = Some(AnnotationSubject::NodeTree(3));
    region.adopt(snapshot);
    region.set_options(NodeAreaOptions { tool, ..NodeAreaOptions::default() });
    region.respond(&RegionEvent::Resized { width_points: 800.0, height_points: 600.0, pixels_per_point: 2.0 });

    region
}

fn sent_by(region: &mut NodeEditorRegion, events: &[RegionEvent]) -> Vec<Action> {
    events
        .iter()
        .flat_map(|event| region.respond(event).commands)
        .filter_map(|command| match command {
            RegionCommand::RunOperator {
                operation: PressedOperation::NodeEditor(NodeEditorOperator::Annotate { action }),
            } => Some(*action),
            _ => None,
        })
        .collect()
}

fn click_events(point: RegionPoint, modifiers: KeyModifiers) -> [RegionEvent; 2] {
    let button = LogicalPointerButton::Primary;

    [
        RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 },
        RegionEvent::PointerReleased { point, button, modifiers },
    ]
}

#[test]
fn a_polygon_takes_corners_until_it_is_confirmed_and_belongs_to_the_tree() {
    let mut region = annotating_region(NodeTool::AnnotatePolygon);

    for corner in [FIRST, SECOND, THIRD] {
        assert!(sent_by(&mut region, &click_events(corner, KeyModifiers::default())).is_empty());
    }

    let confirm = RegionEvent::KeyPressed { key: "return".to_owned(), modifiers: KeyModifiers::default() };
    let sent = sent_by(&mut region, &[confirm]);

    assert!(matches!(
        sent.as_slice(),
        [Action::Annotation(AnnotationAction::Annotate {
            owner: Some(AnnotationOwnerKind::NodeTree),
            owner_id: Some(3),
            mode: Some(AnnotateMode::DrawPoly),
            points: Some(points),
            ..
        })] if points.len() == 3
    ));
    assert!(region.gesture.is_none());
}

#[test]
fn a_held_control_key_erases_with_the_annotate_tool() {
    let mut region = annotating_region(NodeTool::Annotate);
    let held = KeyModifiers { control: true, ..KeyModifiers::default() };
    let sent = sent_by(&mut region, &click_events(FIRST, held));

    assert!(matches!(
        sent.as_slice(),
        [Action::Annotation(AnnotationAction::Annotate { mode: Some(AnnotateMode::Eraser), .. })]
    ));
}
