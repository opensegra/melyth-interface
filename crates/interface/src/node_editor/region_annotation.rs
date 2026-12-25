use melyth_actions::annotation_action::AnnotateMode;
use melyth_interface_draw::draw_list::LineSegment;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface_orchestrator::annotation_gesture::AnnotationGesture;
use melyth_screen_values::node_editor_tools::NodeTool;

use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionReply};
use crate::node_editor::canvas_gesture::CanvasGesture;
use crate::node_editor::node_editor_region::NodeEditorRegion;
use crate::node_editor::node_view::NodeView;
use crate::operations::node_editor_operator::NodeEditorOperator;
use crate::region::annotation_canvas::{
    AnnotationCanvasShown, CanvasPlaces, annotation_lines, finished_annotation, moved_annotation, pressed_annotation,
};

fn annotate_mode_of_tool(tool: NodeTool) -> Option<AnnotateMode> {
    match tool {
        NodeTool::Annotate => Some(AnnotateMode::Draw),
        NodeTool::AnnotateLine => Some(AnnotateMode::DrawStraight),
        NodeTool::AnnotatePolygon => Some(AnnotateMode::DrawPoly),
        NodeTool::AnnotateEraser => Some(AnnotateMode::Eraser),
        _ => None,
    }
}

fn in_tree_places<Shown>(view: &NodeView, shown: impl FnOnce(&CanvasPlaces<'_>) -> Shown) -> Shown {
    let to_canvas = |point| view.tree_point(point);
    let to_region = |[across, up]: [f32; 2]| view.region_point(across, up);

    shown(&CanvasPlaces { area: view.canvas, to_canvas: &to_canvas, to_region: &to_region })
}

impl NodeEditorRegion {
    pub(super) fn began_annotation(&mut self, point: RegionPoint, modifiers: KeyModifiers) -> bool {
        let Some(mode) = annotate_mode_of_tool(self.options.tool) else { return false };

        self.gesture = Some(CanvasGesture::Annotating(pressed_annotation(mode, modifiers, point)));
        self.forget_layout();

        true
    }

    pub(super) fn pressed_open_annotation(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
    ) -> bool {
        let Some(CanvasGesture::Annotating(annotation)) = &mut self.gesture else { return false };

        if button == LogicalPointerButton::Primary {
            moved_annotation(annotation, point, modifiers);
            annotation.add_corner();
            self.forget_layout();
        }

        true
    }

    pub(super) fn annotation_operator(&self, annotation: &AnnotationGesture) -> Option<NodeEditorOperator> {
        let canvas = &self.snapshot.annotation.canvas;
        let action = in_tree_places(&self.node_view(), |places| finished_annotation(canvas, places, annotation))?;

        Some(NodeEditorOperator::Annotate { action: Box::new(action) })
    }

    pub(super) fn pressed_annotation_key(&mut self, key: &str, modifiers: KeyModifiers) -> RegionReply {
        let Some(CanvasGesture::Annotating(annotation)) = &mut self.gesture else { return RegionReply::default() };

        match key.to_ascii_lowercase().as_str() {
            "+" | "kp_add" => annotation.change_eraser_radius(true),
            "-" | "kp_subtract" => annotation.change_eraser_radius(false),
            "return" | "enter" | "kp_enter" | "escape" | "space" | " " | "e" => return self.confirm_modal(modifiers),
            _ => return RegionReply::default(),
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub(super) fn annotation_lines(&self, view: &NodeView) -> Vec<LineSegment> {
        let canvas = &self.snapshot.annotation.canvas;
        let gesture = match &self.gesture {
            Some(CanvasGesture::Annotating(annotation)) => Some(annotation),
            _ => None,
        };

        if self.options.shows_overlays && self.options.shows_annotations {
            return in_tree_places(view, |places| annotation_lines(canvas, places, gesture));
        }

        let hidden = AnnotationCanvasShown { strokes: Vec::new(), ..canvas.clone() };

        in_tree_places(view, |places| annotation_lines(&hidden, places, gesture))
    }
}
