use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_view::RegionView;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::tree::node_id::TreePartId;
use crate::window_bars::bar_painter::BarPainter;
use crate::window_bars::bar_pointer::{BarPointerStates, target_index_at, tooltip_of, widget_at};
use crate::window_bars::status_bar_display::StatusBarDisplay;
use crate::window_bars::status_bar_layout::{STATUS_BAR_HEIGHT_POINTS, StatusFrame, lay_out_status_bar};
use crate::window_bars::status_bar_menu::status_bar_display_toggles;
use crate::window_bars::status_bar_part_tree::adopt_status_bar_section;
use crate::window_bars::status_bar_snapshot::StatusBarSnapshot;
use crate::window_bars::window_bar_operators::STATUS_BAR_CONTEXT_MENU;

#[derive(Clone)]
pub struct StatusBarRegion {
    part_tree: SectionedPartTree,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: StatusBarSnapshot,
    info_text: String,
    view: RegionView,
    states: BarPointerStates,
    strip: HeaderStrip,
    laid_out: LaidOutRegion,
    fresh: bool,
    painted: bool,
}

impl Default for StatusBarRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl StatusBarRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.strip.tree()]
    }

    pub fn new() -> Self {
        Self {
            part_tree: SectionedPartTree::new(TreePartId::STATUS_BAR),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: StatusBarSnapshot::default(),
            info_text: String::new(),
            view: RegionView::default(),
            states: BarPointerStates::default(),
            strip: HeaderStrip::default(),
            laid_out: LaidOutRegion::default(),
            fresh: false,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &StatusBarSnapshot {
        &self.snapshot
    }

    pub fn info_text(&self) -> &str {
        &self.info_text
    }

    pub fn adopt(&mut self, snapshot: StatusBarSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.info_text = snapshot.info_text();
        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn preferred_size_points(&self) -> f32 {
        STATUS_BAR_HEIGHT_POINTS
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

        let frame = StatusFrame { width_points: self.view.width_points, height_points: self.view.height_points };

        let mut painter = BarPainter::new(&mut draw, &mut hits, atlas);

        lay_out_status_bar(&mut painter, &self.snapshot, self.states, &frame, &mut self.strip);

        let placed = painter.placer.take();
        let shown = painter.shown.take();
        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
        adopt_status_bar_section(&mut self.part_tree, &self.laid_out, &shown);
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
            RegionEvent::PointerPressed { point, button, .. } => self.press_pointer(*point, *button, &mut reply),
            RegionEvent::PointerReleased { point, button, .. } => self.release_pointer(*point, *button, &mut reply),
            RegionEvent::PointerLeft => {
                if self.states.pressed.is_none() {
                    self.states.hovered = None;
                }
            }
            RegionEvent::MenuChosen {
                choice: MenuChoice::Region(PressedOperation::StatusBarDisplay(display)), ..
            } => self.choose_display(*display, &mut reply),
            RegionEvent::Scrolled { delta_x_points, delta_y_points, .. }
            | RegionEvent::ModifiedScroll { delta_x_points, delta_y_points, .. } => {
                if self.strip.scrolled(*delta_x_points, *delta_y_points) {
                    self.forget_layout();
                    reply.redraw = true;
                }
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

    fn choose_display(&self, display: StatusBarDisplay, reply: &mut RegionReply) {
        let Some(shown) = self.shows_display(display) else { return };

        reply.commands.push(RegionCommand::SetProperty {
            field: display.path().into(),
            value: ShownValue::Flag(!shown),
            gesture: None,
        });
    }

    fn shows_display(&self, display: StatusBarDisplay) -> Option<bool> {
        match display {
            StatusBarDisplay::SceneStatistics => Some(self.snapshot.statistics.is_some()),
            StatusBarDisplay::SceneDuration => Some(self.snapshot.scene_duration.is_some()),
            StatusBarDisplay::SystemMemory => Some(self.snapshot.allocator_in_use_bytes.is_some()),
            StatusBarDisplay::MelythVersion => Some(self.snapshot.version.is_some()),
            StatusBarDisplay::VideoMemory | StatusBarDisplay::ExtensionsUpdates => None,
        }
    }

    fn press_pointer(&mut self, point: RegionPoint, button: LogicalPointerButton, reply: &mut RegionReply) {
        if button == LogicalPointerButton::Secondary {
            reply.commands.push(RegionCommand::OpenOperationMenu {
                control_id: STATUS_BAR_CONTEXT_MENU.to_owned(),
                choices: status_bar_display_toggles(),
                below: PointRect::new(point.x, point.y, 0.0, 0.0),
            });
            return;
        }
        if button != LogicalPointerButton::Primary {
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

    pub fn forget_painting(&mut self) {
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
