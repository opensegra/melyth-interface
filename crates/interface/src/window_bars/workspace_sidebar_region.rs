use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::region_event::{LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree};
use melyth_interface_draw::point_rect::RegionPoint;

use crate::tree::node_id::TreePartId;
use crate::window_bars::bar_painter::BarPainter;
use crate::window_bars::bar_pointer::{BarPointerStates, target_index_at, tooltip_of, widget_at};
use crate::window_bars::workspace_operation::WorkspaceOperation;
use crate::window_bars::workspace_sidebar_layout::{SidebarFrame, lay_out_workspace_sidebar};
use crate::window_bars::workspace_sidebar_part_tree::adopt_workspace_sidebar_sections;
use crate::window_bars::workspace_sidebar_snapshot::{WorkspaceSection, WorkspaceSidebarSnapshot};
use melyth_foundation::names::name_words::words_after;

#[derive(Clone)]
pub struct WorkspaceSidebarRegion {
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: WorkspaceSidebarSnapshot,
    view: RegionView,
    states: BarPointerStates,
    laid_out: LaidOutRegion,
    strip: HeaderStrip,
    part_tree: SectionedPartTree,
    content_height_points: f32,
    fresh: bool,
    painted: bool,
}

impl Default for WorkspaceSidebarRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl WorkspaceSidebarRegion {
    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.strip.tree()]
    }

    pub fn new() -> Self {
        Self {
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: WorkspaceSidebarSnapshot::default(),
            view: RegionView::default(),
            states: BarPointerStates::default(),
            laid_out: LaidOutRegion::default(),
            strip: HeaderStrip::default(),
            part_tree: SectionedPartTree::new(TreePartId::WORKSPACE_SIDEBAR),
            content_height_points: 0.0,
            fresh: false,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &WorkspaceSidebarSnapshot {
        &self.snapshot
    }

    pub fn scroll_y_points(&self) -> f32 {
        self.strip.offset_points()
    }

    pub fn adopt(&mut self, snapshot: WorkspaceSidebarSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        tooltip_of(&self.laid_out.hits, self.states.hovered)
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = None;
        hits.targets.clear();

        let frame = SidebarFrame {
            width_points: self.view.width_points,
            height_points: self.view.height_points,
            scroll_y_points: self.strip.offset_points(),
        };

        let mut cuts = SectionCuts::default();
        let mut painter = BarPainter::new(&mut draw, &mut hits, atlas);

        self.content_height_points = lay_out_workspace_sidebar(&mut painter, &self.snapshot, self.states, &frame);
        cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());

        self.strip.adopt_measured(self.content_height_points, self.view.height_points);

        let placed = painter.placer.take();
        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        let laid_out = LaidOutRegion { draw, hits, content_height_points: self.content_height_points };
        let sections = cuts.into_sections();
        let reads = SectionReads::of(self.body_tree.widget_reads(), &|region| self.reads_of(region));

        adopt_workspace_sidebar_sections(&mut self.part_tree, &laid_out, &sections, &reads);

        self.laid_out = laid_out;
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();
        let states_before = self.states;

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();
                reply.redraw = true;
            }
            RegionEvent::PointerMoved { point, .. } => {
                if self.states.pressed.is_none() {
                    self.states.hovered = widget_at(&self.laid_out.hits, *point);
                }
            }
            RegionEvent::PointerPressed { point, button, clicks, .. } => {
                self.press_pointer(*point, *button, *clicks, &mut reply);
            }
            RegionEvent::PointerReleased { point, button, .. } => self.release_pointer(*point, *button, &mut reply),
            RegionEvent::PointerLeft => {
                if self.states.pressed.is_none() {
                    self.states.hovered = None;
                }
            }
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. } => {
                self.scroll_by(*delta_y_points, &mut reply);
            }
            RegionEvent::KeyPressed { .. }
            | RegionEvent::TextTyped { .. }
            | RegionEvent::MenuChosen { .. }
            | RegionEvent::MenuDismissed { .. }
            | RegionEvent::Magnified { .. }
            | RegionEvent::ColourChosen { .. } => {}
        }

        if self.states != states_before {
            if self.states.hovered != states_before.hovered {
                reply.tooltip = self.hovered_tooltip().map(str::to_owned);
            }

            self.forget_layout();
            reply.redraw = true;
        }
        if !reply.commands.is_empty() {
            reply.redraw = true;
        }

        reply
    }

    fn workspace_at(&self, point: RegionPoint) -> Option<(&str, WorkspaceSection)> {
        let target =
            target_index_at(&self.laid_out.hits, point).and_then(|index| self.laid_out.hits.targets.get(index))?;
        let id = words_after(&target.control_id, &["workspace"], '.')
            .and_then(|rest| words_after(rest, &["activate"], ':'))?;
        let section = self.snapshot.workspaces.by_id(id.to_owned())?.section;

        Some((id, section))
    }

    fn press_pointer(&mut self, point: RegionPoint, button: LogicalPointerButton, clicks: u8, reply: &mut RegionReply) {
        if button == LogicalPointerButton::Secondary {
            if let Some((id, _)) = self.workspace_at(point) {
                reply.commands.push(RegionCommand::RunOperator {
                    operation: crate::hit_path::pressed_operation::PressedOperation::Workspace(
                        WorkspaceOperation::ContextMenu { workspace: id.to_owned() },
                    ),
                });
            }

            return;
        }
        if button != LogicalPointerButton::Primary {
            return;
        }
        if clicks >= 2
            && let Some((id, WorkspaceSection::Listed)) = self.workspace_at(point)
        {
            reply.commands.push(RegionCommand::RunOperator {
                operation: crate::hit_path::pressed_operation::PressedOperation::Workspace(
                    WorkspaceOperation::Rename { workspace: id.to_owned() },
                ),
            });
            self.states.pressed = None;

            return;
        }

        let pressed = widget_at(&self.laid_out.hits, point);

        self.states.pressed = pressed;
        self.states.hovered = pressed;
    }

    fn release_pointer(&mut self, point: RegionPoint, button: LogicalPointerButton, reply: &mut RegionReply) {
        if button != LogicalPointerButton::Primary {
            return;
        }
        let Some(pressed) = self.states.pressed.take() else {
            return;
        };

        let released_on = target_index_at(&self.laid_out.hits, point)
            .and_then(|index| self.laid_out.hits.targets.get(index))
            .filter(|target| target.widget == pressed);

        self.states.hovered = widget_at(&self.laid_out.hits, point);

        if let Some(HitAction::RunOperator { operation }) = released_on.map(|target| &target.action) {
            reply.commands.push(RegionCommand::RunOperator { operation: operation.clone() });
        }
    }

    fn scroll_by(&mut self, delta_y_points: f32, reply: &mut RegionReply) {
        if !self.strip.nudged(-delta_y_points) {
            return;
        }

        self.forget_layout();
        reply.redraw = true;
    }

    pub fn forget_painting(&mut self) {
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
