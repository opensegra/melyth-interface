use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::OperationChoice;
use std::collections::{BTreeSet, HashMap};

use crate::app_windows::form_table::{LabelMeasure, wrap_long_labels};
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::HeaderSide;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::tree::kept_region::{KeptRegion, RegionInputs};
use melyth_action_values::document::reference::ReferenceId;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::reference_editor::reference_area_request::ReferenceAreaRequest;
use crate::reference_editor::reference_canvas_layout::{CanvasLook, CanvasOverlay};
use crate::reference_editor::reference_colours::{CANVAS, HEADER_EDGE, TRANSPARENT};
use crate::reference_editor::reference_command::ReferenceCommand;
use crate::reference_editor::reference_header_press::{MODE_MENU_CONTROL, ReferenceHeaderPress};
use crate::reference_editor::reference_header_rows::header_layout;
use crate::reference_editor::reference_painter::ReferencePainter;
use crate::reference_editor::reference_sidebar_field::ReferenceSidebarField;
use crate::reference_editor::reference_sidebar_panels::reference_sidebar_content;
use crate::reference_editor::reference_snapshot::{CageHandleShown, PixelPoint, ReferenceEditorSnapshot};
use crate::reference_editor::reference_view_state::{ALIGN_MODE, CUT_OUT_MODE, RIG_MODE, ReferenceViewState};
use crate::reference_editor::reference_view_transform::{ReferenceViewTransform, cutout_bounds, guides_bounds};
use melyth_action_values::rigging::view_choices::CutoutMode;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_screen_values::screen_geometry::header_metrics::HEADER_POINTS;

pub const HEADER_HEIGHT_POINTS: f32 = HEADER_POINTS;
const SIDEBAR_WIDTH_POINTS: f32 = 260.0;
const FIRST_GESTURE: u64 = 1 << 48;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Guide {
    Top,
    Bottom,
    Centre,
}

#[derive(Clone, Debug, PartialEq)]
pub enum CanvasGesture {
    Pan { last: RegionPoint },
    Anchor { index: usize, grab: PixelPoint, gesture: u64 },
    Handle { index: usize, out: bool, gesture: u64 },
    NewPoint { index: usize, gesture: u64 },
    Guide { which: Guide, gesture: u64 },
    Joint { name: String, grab: PixelPoint, gesture: u64, dragged: bool },
    Cage { handle: CageHandleShown, gesture: u64 },
}

#[derive(Clone)]
pub struct ReferenceEditorRegion {
    body_tree: crate::tree::placed_tree::PlacedTree,
    pub snapshot: ReferenceEditorSnapshot,
    pub state: ReferenceViewState,
    pub view: RegionView,
    pub transform: ReferenceViewTransform,
    pub navigated: bool,
    fitted: Option<(u64, String, bool)>,
    pub hover: Option<RegionPoint>,
    pub modifiers: KeyModifiers,
    pub gesture: Option<CanvasGesture>,
    pub overlay: CanvasOverlay,
    pub close_on_release: bool,
    pub pointer_down: bool,
    pub shows_next_joint_on_adopt: bool,
    pub measures_next_on_adopt: bool,
    last_gesture: u64,
    sidebar_scroll_points: f32,
    sidebar_content_points: f32,
    pub(crate) sidebar_fields: Vec<ReferenceSidebarField>,
    pub(crate) sidebar_menu_open: bool,
    pub(crate) sidebar_behaviour: WidgetBehaviour,
    pub(crate) sidebar_hits: HitList,
    pub(crate) closed_sidebar_panels: BTreeSet<String>,
    pub(crate) sidebar_gesture: Option<(u64, u64)>,
    pub parts_list: crate::outliner::l16_parts_list::PartsListPanelState,
    kept_sidebar: KeptRegion,
    header_strip: HeaderStrip,
    header_side: HeaderSide,
    kept_header: KeptHeader,
    theme: DrawnTheme,
    pub(crate) hovered_tooltip: Option<String>,
    laid_out: Option<LaidOutRegion>,
    last_hits: HitList,
    painted: bool,
}

impl Default for ReferenceEditorRegion {
    fn default() -> Self {
        Self::new()
    }
}

pub fn run_command(reply: &mut RegionReply, command: &ReferenceCommand) {
    reply.commands.push(RegionCommand::RunOperator { operation: command.clone().into() });
    reply.redraw = true;
}

impl ReferenceEditorRegion {
    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn new() -> Self {
        Self::showing(ReferenceViewState::default())
    }

    pub fn with_mode(mode: &str) -> Self {
        Self::showing(ReferenceViewState::showing(mode))
    }

    fn showing(state: ReferenceViewState) -> Self {
        Self {
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: ReferenceEditorSnapshot::default(),
            state,
            view: RegionView::default(),
            transform: ReferenceViewTransform::default(),
            navigated: false,
            fitted: None,
            hover: None,
            modifiers: KeyModifiers::default(),
            gesture: None,
            overlay: CanvasOverlay::default(),
            close_on_release: false,
            pointer_down: false,
            shows_next_joint_on_adopt: false,
            measures_next_on_adopt: false,
            last_gesture: FIRST_GESTURE,
            sidebar_scroll_points: 0.0,
            sidebar_content_points: 0.0,
            sidebar_fields: Vec::new(),
            sidebar_menu_open: false,
            sidebar_behaviour: WidgetBehaviour::new(),
            sidebar_hits: HitList::default(),
            closed_sidebar_panels: BTreeSet::new(),
            sidebar_gesture: None,
            parts_list: crate::outliner::l16_parts_list::PartsListPanelState::default(),
            kept_sidebar: KeptRegion::default(),
            header_strip: HeaderStrip::default(),
            header_side: HeaderSide::Top,
            kept_header: KeptHeader::default(),
            theme: default_theme(),
            hovered_tooltip: None,
            laid_out: None,
            last_hits: HitList::default(),
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &ReferenceEditorSnapshot {
        &self.snapshot
    }

    pub fn view_state(&self) -> &ReferenceViewState {
        &self.state
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.hovered_tooltip.as_deref()
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn new_gesture(&mut self) -> u64 {
        self.last_gesture += 1;

        self.last_gesture
    }

    fn split_header(&self) -> (PointRect, PointRect) {
        let whole = PointRect::new(0.0, 0.0, self.view.width_points, self.view.height_points);

        self.header_side.split(whole, HEADER_HEIGHT_POINTS)
    }

    pub fn header_bar(&self) -> PointRect {
        self.split_header().0
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if self.header_side == side {
            return;
        }

        self.header_side = side;
        self.forget_layout();
    }

    pub fn canvas_rect(&self) -> PointRect {
        let sidebar = if self.state.shows_sidebar { SIDEBAR_WIDTH_POINTS } else { 0.0 };
        let body = self.split_header().1;

        PointRect::new(body.x, body.y, (body.width - sidebar).max(0.0), body.height)
    }

    pub(crate) fn sidebar_rect(&self) -> Option<PointRect> {
        self.state.shows_sidebar.then(|| {
            let canvas = self.canvas_rect();

            PointRect::new(canvas.max_x(), canvas.y, self.view.width_points - canvas.width, canvas.height)
        })
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn forget_layout(&mut self) {
        self.laid_out = None;
        self.painted = false;
    }

    pub fn adopt_area_request(&mut self, request: &ReferenceAreaRequest) -> RegionReply {
        let mut reply = RegionReply::default();

        match request {
            ReferenceAreaRequest::ChooseOutlineSelect(select) => {
                self.state.outline_select = *select;
                self.gesture = None;
                self.forget_layout();
                reply.redraw = true;
            }
        }

        reply
    }

    pub fn adopt(&mut self, snapshot: ReferenceEditorSnapshot) {
        let active_is_listed = self.state.active_reference.is_some_and(|id| snapshot.references.contains_id(id));

        if !active_is_listed {
            self.state.active_reference = snapshot.references.first().map(|reference| reference.id);
        }
        if let Some(height) = snapshot.aligned_height_metres {
            self.state.real_height_metres = f64::from(height);
        }

        self.snapshot = snapshot;
        if std::mem::take(&mut self.shows_next_joint_on_adopt) {
            self.show_next_joint();
        }
        if std::mem::take(&mut self.measures_next_on_adopt) {
            self.state.active_joint = self.next_joint_to_measure(None);
        }
        if let Some(index) = self.overlay.selected_point
            && self.snapshot.outline.as_ref().is_none_or(|outline| index >= outline.points.len())
        {
            self.overlay.selected_point = None;
        }

        self.refit();
        self.forget_layout();
    }

    pub fn show_next_joint(&mut self) {
        match self.snapshot.next_joint.clone() {
            Some(next) => {
                self.state.active_reference = Some(next.reference);
                self.state.active_joint = Some(next.joint);
            }
            None => self.state.active_joint = None,
        }
    }

    pub fn next_joint_to_measure(&self, after: Option<&str>) -> Option<String> {
        let order = &self.snapshot.measure_order;
        let start = after
            .and_then(|joint| order.iter().position(|seen| seen == joint))
            .map_or(0, |found| found + 1)
            .min(order.len());

        order[start..]
            .iter()
            .chain(order[..start].iter())
            .find(|joint| self.snapshot.joint(joint).is_some_and(|found| found.width.is_none()))
            .cloned()
    }

    fn subject_bounds(&self) -> Option<crate::reference_editor::reference_view_transform::ReferencePixelRect> {
        match self.state.mode.as_str() {
            CUT_OUT_MODE => cutout_bounds(&self.snapshot.cutouts),
            RIG_MODE => cutout_bounds(&self.snapshot.cutouts).or_else(|| {
                let reference = self.state.active_reference.and_then(|id| self.snapshot.reference(ReferenceId(id)))?;
                let guides = reference.guides?;

                Some(guides_bounds(guides.top, guides.bottom, guides.center))
            }),
            _ => None,
        }
    }

    pub fn refit(&mut self) {
        let canvas = self.canvas_rect();
        let Some(reference) = self.state.active_reference.and_then(|id| self.snapshot.reference(ReferenceId(id)))
        else {
            return;
        };
        if canvas.width <= 0.0 || canvas.height <= 0.0 {
            return;
        }

        if self.state.mode == ALIGN_MODE {
            self.transform =
                ReferenceViewTransform::align_fitting(canvas, reference.width_pixels, reference.height_pixels);
            return;
        }

        let subject = self.subject_bounds();
        let key = (reference.id, self.state.mode.clone(), subject.is_some());
        let changed_reference = self.fitted.as_ref().is_none_or(|(id, mode, _)| *id != key.0 || *mode != key.1);
        let found_subject = self.fitted.as_ref().is_some_and(|(_, _, had)| !had) && subject.is_some();

        if changed_reference {
            self.navigated = false;
        }
        if !self.navigated && (changed_reference || found_subject || self.fitted.is_none()) {
            self.transform =
                ReferenceViewTransform::framing(canvas, reference.width_pixels, reference.height_pixels, subject);
            self.fitted = Some(key);
        }
    }

    pub fn refit_unless_navigated(&mut self) {
        if !self.navigated {
            self.fitted = None;
        }

        self.refit();
    }

    pub fn frame_subject(&mut self) {
        self.navigated = false;
        self.fitted = None;
        self.refit();
        self.forget_layout();
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            if !self.navigated {
                self.fitted = None;
            }

            self.refit();
            self.forget_layout();
        }

        if self.laid_out.is_none() {
            let laid = self.lay_out(atlas);

            self.last_hits = laid.hits.clone();
            self.laid_out = Some(laid);
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    fn lay_out(&mut self, atlas: &mut TextMeasure) -> LaidOutRegion {
        let mut painter = ReferencePainter {
            draw: DrawList { background: Some(CANVAS), items: Vec::new() },
            hits: HitList::default(),
            atlas,
            placer: crate::tree::placed_tree::WidgetPlacer::default(),
        };
        let look = CanvasLook {
            canvas: self.canvas_rect(),
            transform: self.transform,
            snapshot: &self.snapshot,
            state: &self.state,
            hover: self.hover,
            off_grid: self.modifiers.command,
            shift_held: self.modifiers.shift,
            option_held: self.modifiers.option,
            overlay: &self.overlay,
        };

        look.push_canvas(&mut painter);
        if let Some(rect) = self.sidebar_rect() {
            self.push_sidebar(&mut painter, rect);
        }

        self.push_header(&mut painter);

        let placed = painter.placer.take();
        let targets: Vec<_> = painter.hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&painter.draw.items, &targets, &placed);

        LaidOutRegion { draw: painter.draw, hits: painter.hits, content_height_points: self.view.height_points }
    }

    fn push_sidebar(&mut self, painter: &mut ReferencePainter<'_>, rect: PointRect) {
        let mut content = reference_sidebar_content(&self.snapshot, &self.state, &self.closed_sidebar_panels);

        self.sidebar_fields = std::mem::take(&mut content.fields);

        let mut measure = LabelMeasure {
            atlas: &mut *painter.atlas,
            text_size_points: self.theme.text_size_points,
            widget_unit_points: self.theme.widget_unit_points,
        };

        wrap_long_labels(&mut content.layout, rect.width, &mut measure);

        let view = RegionView {
            width_points: rect.width,
            height_points: rect.height,
            scroll_y_points: self.sidebar_scroll_points,
        };
        let inputs = RegionInputs {
            layout: &content.layout,
            values: &content.values,
            states: self.sidebar_behaviour.states(),
            theme: &self.theme,
            view: &view,
            reordering: PanelReordering::Fixed,
        };
        let laid = self.kept_sidebar.laid_out(inputs, &mut *painter.atlas);
        let origin = RegionPoint { x: rect.x, y: rect.y };

        painter.push_box(rect, 0.0, self.theme.region_background, TRANSPARENT);
        painter.push_clip(rect);
        painter.draw.items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(origin)));
        painter.pop_clip();
        painter.push_line(
            RegionPoint { x: rect.x + 0.5, y: rect.y },
            RegionPoint { x: rect.x + 0.5, y: rect.max_y() },
            1.0,
            HEADER_EDGE,
        );
        self.sidebar_hits = HitList::default();

        for target in laid.hits.targets.iter() {
            let mut moved = target.clone();

            moved.rect = PointRect::new(
                target.rect.x + origin.x,
                target.rect.y + origin.y,
                target.rect.width,
                target.rect.height,
            );
            self.sidebar_hits.targets.push(moved.clone());
            painter.hits.targets.push(moved);
        }

        self.sidebar_content_points = laid.content_height_points;
    }

    pub fn panel_trees(&self) -> Vec<&KeptRegion> {
        vec![&self.kept_sidebar]
    }

    fn push_header(&mut self, painter: &mut ReferencePainter<'_>) {
        let bar = self.header_bar();
        let header = header_layout(&self.snapshot, &self.state);

        self.kept_header.hold_rows(
            header.panels.first().map(|panel| panel.body.clone()).unwrap_or_default(),
            HashMap::new(),
            &self.theme,
            painter.atlas,
        );

        let hovered = self.kept_header.show_states(&WidgetStates::default());
        let laid = self.header_strip.laid_out_kept(
            bar,
            &mut self.kept_header,
            hovered.as_deref(),
            SpaceKind::Image,
            &self.theme,
            painter.atlas,
        );

        painter.draw.items.extend(laid.draw.items);
        painter.hits.targets.extend(laid.targets);
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_strip.tree()]
    }

    fn typed_press_at(&self, point: RegionPoint) -> Option<(PressedOperation, PointRect)> {
        let target = self.last_hits.target_at(point).filter(|target| target.enabled)?;
        let HitAction::RunOperator { operation } = &target.action else { return None };

        match operation {
            PressedOperation::EditorTypeMenu | PressedOperation::ReferenceHeader(_) => {
                Some((operation.clone(), target.rect))
            }
            _ => None,
        }
    }

    fn has_control_at(&self, point: RegionPoint) -> bool {
        self.last_hits.target_at(point).is_some()
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.respond_in_sidebar(event) {
            return reply;
        }

        let mut reply = RegionReply::default();

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                self.modifiers = *modifiers;
                self.move_pointer(*point, &mut reply);
            }
            RegionEvent::PointerLeft => {
                self.hover = None;
                self.hovered_tooltip = None;
                self.forget_layout();
                reply.redraw = true;
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.modifiers = *modifiers;
                self.pointer_down = true;
                self.press_at(*point, *button, *clicks, &mut reply);
            }
            RegionEvent::PointerReleased { point, modifiers, .. } => {
                self.modifiers = *modifiers;
                self.pointer_down = false;
                self.release_canvas(*point, &mut reply);
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll_at(*point, *delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::ModifiedScroll { point, delta_y_points, .. } => {
                self.zoom_canvas((delta_y_points * 0.02).exp(), *point, &mut reply)
            }
            RegionEvent::Magnified { point, scale_delta } => self.zoom_canvas(1.0 + scale_delta, *point, &mut reply),
            RegionEvent::KeyPressed { key, modifiers } => {
                self.modifiers = *modifiers;
                self.press_key(key, *modifiers, &mut reply);
            }
            RegionEvent::MenuChosen {
                choice: MenuChoice::Region(PressedOperation::ReferenceHeader(ReferenceHeaderPress::SetMode { mode })),
                ..
            } => self.set_mode(mode.clone(), &mut reply),
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                if !self.navigated {
                    self.fitted = None;
                }

                self.refit();
                self.forget_layout();
                reply.redraw = true;
            }
            _ => {}
        }

        reply
    }

    fn move_pointer(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        let tooltip = self.last_hits.target_at(point).and_then(|target| target.tooltip.clone());

        self.hover = self.canvas_rect().contains(point).then_some(point);
        self.hovered_tooltip = tooltip.clone();
        reply.tooltip = tooltip;
        self.drag_canvas(point, reply);
        self.forget_layout();
        reply.redraw = true;
    }

    fn press_at(&mut self, point: RegionPoint, button: LogicalPointerButton, clicks: u8, reply: &mut RegionReply) {
        if button != LogicalPointerButton::Primary {
            if self.canvas_rect().contains(point) {
                self.gesture = Some(CanvasGesture::Pan { last: point });
            }

            return;
        }

        if let Some((operation, rect)) = self.typed_press_at(point) {
            self.press_header(operation, rect, reply);

            return;
        }
        if self.has_control_at(point) {
            return;
        }
        if self.canvas_rect().contains(point) {
            self.press_canvas(point, clicks, reply);
        }
    }

    fn press_header(&mut self, operation: PressedOperation, below: PointRect, reply: &mut RegionReply) {
        match operation {
            PressedOperation::ReferenceHeader(ReferenceHeaderPress::ModeMenu) => {
                let choices = self
                    .snapshot
                    .modes
                    .iter()
                    .map(|mode| OperationChoice {
                        option: ChoiceOption {
                            identifier: mode.id.clone(),
                            label: mode.title.clone(),
                            icon: Some(mode.icon.clone()),
                            tooltip: None,
                            arrives: None,
                        },
                        operation: PressedOperation::ReferenceHeader(ReferenceHeaderPress::SetMode {
                            mode: mode.id.clone(),
                        }),
                    })
                    .collect();

                reply.commands.push(RegionCommand::OpenOperationMenu {
                    control_id: MODE_MENU_CONTROL.to_owned(),
                    choices,
                    below,
                });
            }
            PressedOperation::ReferenceHeader(ReferenceHeaderPress::SetMode { mode }) => self.set_mode(mode, reply),
            PressedOperation::ReferenceHeader(ReferenceHeaderPress::ShowReference(reference)) => {
                self.state.active_reference = Some(reference);
                self.overlay = CanvasOverlay::default();
                self.refit();
                self.forget_layout();
                reply.redraw = true;
            }
            other => reply.commands.push(RegionCommand::RunOperator { operation: other }),
        }
    }

    fn set_mode(&mut self, mode: String, reply: &mut RegionReply) {
        self.state.mode = mode;
        self.gesture = None;
        self.overlay = CanvasOverlay::default();
        self.fitted = None;
        self.navigated = false;
        self.refit();
        self.forget_layout();
        reply.redraw = true;
    }

    fn scroll_at(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32, reply: &mut RegionReply) {
        if let Some(sidebar) = self.sidebar_rect().filter(|sidebar| sidebar.contains(point)) {
            let furthest = (self.sidebar_content_points - sidebar.height).max(0.0);

            self.sidebar_scroll_points = (self.sidebar_scroll_points - delta_y).clamp(0.0, furthest);
            self.forget_layout();
            reply.redraw = true;

            return;
        }
        if self.canvas_rect().contains(point) {
            self.pan_canvas(delta_x, delta_y, reply);
        }
    }

    pub fn pan_canvas(&mut self, delta_x: f32, delta_y: f32, reply: &mut RegionReply) {
        if self.state.mode == ALIGN_MODE {
            return;
        }

        self.navigated = true;
        self.transform = self.transform.panned(delta_x, delta_y);
        self.forget_layout();
        reply.redraw = true;
    }

    fn zoom_canvas(&mut self, factor: f32, point: RegionPoint, reply: &mut RegionReply) {
        if self.state.mode == ALIGN_MODE || !self.canvas_rect().contains(point) {
            return;
        }

        self.navigated = true;
        self.transform = self.transform.zoomed(factor, point);
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn lasso_mode_of(modifiers: KeyModifiers) -> CutoutMode {
        if modifiers.shift {
            CutoutMode::Add
        } else if modifiers.option {
            CutoutMode::Subtract
        } else {
            CutoutMode::Replace
        }
    }
}
