use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::drag_payload::DragPayload;
use crate::hit_path::hit_list::HitList;
use crate::hit_path::menu_choice::{ChoiceMenuOperation, MenuChoice};
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::named_panels::named_panel::NamedPanel;
use crate::operations::pose_asset_press::{PoseAssetEdit, PoseAssetPress};
use crate::operations::shelf_pick::ShelfPick;
use melyth_action_values::asset_catalog::weak_reference::AssetWeakReference;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::popup::asset_shelf_region::{AssetShelfRegion, DOCK_GRAB_POINTS, SHELF_HEADER_POINTS};
use crate::popup::asset_shelf_spec::AssetShelfSpec;
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_reply::{ChildPopupRequest, PickedValue};
use crate::popup::popup_spec::PopupContent;
use crate::popup::shelf_view::DISPLAY_CONTROL;
use crate::popup::viewport_shelf::POSE_SHELF;

pub const DRAG_THRESHOLD_POINTS: f32 = 3.0;
const BRUSH_SHELVES: &str = "brush_";
const CHECKED_MARK: &str = "\u{2713} ";

#[derive(Clone, Debug, PartialEq)]
enum DockGesture {
    Resizing,
    PressedTile { entry: usize, rect: PointRect, from: RegionPoint },
}

pub struct AssetShelfDockRegion {
    shelf: AssetShelfRegion,
    gesture: Option<DockGesture>,
    tooltip: Option<String>,
    painted: bool,
}

fn shelf_operator(pick: ShelfPick) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::AssetShelf(pick) }
}

fn pose_operator(asset: AssetWeakReference, edit: PoseAssetEdit) -> RegionCommand {
    RegionCommand::RunOperator { operation: PressedOperation::PoseAsset(PoseAssetPress { asset, edit }) }
}

fn menu_command(child: ChildPopupRequest) -> Option<RegionCommand> {
    let PopupContent::MenuList(menu) = child.content else { return None };

    let choices = menu
        .rows
        .into_iter()
        .filter(|row| row.enabled)
        .filter_map(|row| {
            let mark = if row.checked == Some(true) { CHECKED_MARK } else { "" };
            let operation = row.operation?.operation().clone();
            let option = ChoiceOption {
                identifier: row.key,
                label: format!("{mark}{}", row.label),
                icon: row.icon,
                tooltip: None,
                arrives: None,
            };

            Some(OperationChoice { option, operation })
        })
        .collect();

    Some(RegionCommand::OpenOperationMenu { control_id: child.owner_control, choices, below: child.anchor })
}

impl AssetShelfDockRegion {
    pub fn new(mut spec: AssetShelfSpec) -> Self {
        spec.docked = true;

        Self { shelf: AssetShelfRegion::new(spec), gesture: None, tooltip: None, painted: false }
    }

    pub fn shelf(&self) -> &AssetShelfRegion {
        &self.shelf
    }

    pub fn smallest_height_points() -> f32 {
        DOCK_GRAB_POINTS + SHELF_HEADER_POINTS
    }

    pub fn adopt(&mut self, spec: AssetShelfSpec, width_points: f32, height_points: f32) {
        self.shelf.adopt(AssetShelfSpec { width_points, height_points, docked: true, ..spec });

        self.painted = false;
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> (&DrawList, &HitList) {
        let laid_out = self.shelf.laid_out(atlas);

        (&laid_out.draw, &laid_out.hits)
    }

    pub fn forget_painting(&mut self) {
        self.shelf.forget_painting();
        self.painted = false;
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.shelf.set_size(*width_points, *height_points);
                reply.redraw = true;
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } => {
                self.press_at(*point, event, &mut reply);
            }
            RegionEvent::PointerMoved { point, .. } => self.move_to(*point, event, &mut reply),
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } => {
                if let Some(pose) = self.shelf.tile_entry_at(*point).and_then(|(entry, _)| self.pose_of(entry)) {
                    reply.commands.push(pose_operator(pose, PoseAssetEdit::OpenMenu));
                }
            }
            RegionEvent::PointerReleased { button: LogicalPointerButton::Primary, modifiers, .. } => {
                self.release(modifiers.control, &mut reply);
            }
            RegionEvent::MenuChosen { choice: MenuChoice::Region(PressedOperation::AssetShelf(pick)), .. } => {
                reply.redraw = self.shelf.adopt_shelf_pick(pick);
                reply.commands.push(shelf_operator(pick.clone()));
            }
            _ => self.forward(event, &mut reply),
        }

        if reply.redraw {
            self.painted = false;
        }
        if self.gesture == Some(DockGesture::Resizing)
            || matches!(event, RegionEvent::PointerMoved { point, .. } if self.shelf.grab_rect().is_some_and(|grab| grab.contains(*point)))
        {
            reply.cursor = CursorShape::VerticalResize;
        }

        reply.tooltip = self.tooltip.clone();

        reply
    }

    fn shows_poses(&self) -> bool {
        self.shelf.spec().shelf.as_deref() == Some(POSE_SHELF)
    }

    fn pose_of(&self, entry: usize) -> Option<AssetWeakReference> {
        self.shelf.entry(entry).filter(|_| self.shows_poses())?.asset.clone()
    }

    fn press_at(&mut self, point: RegionPoint, event: &RegionEvent, reply: &mut RegionReply) {
        if self.shelf.grab_rect().is_some_and(|grab| grab.contains(point)) {
            self.gesture = Some(DockGesture::Resizing);

            return;
        }

        if let Some((entry, rect)) = self.shelf.tile_entry_at(point)
            && (self.pose_of(entry).is_some()
                || self.shelf.entry(entry).is_some_and(|shown| shown.drag_payload.is_some()))
        {
            self.gesture = Some(DockGesture::PressedTile { entry, rect, from: point });

            return;
        }

        self.forward(event, reply);
    }

    fn move_to(&mut self, point: RegionPoint, event: &RegionEvent, reply: &mut RegionReply) {
        match self.gesture.clone() {
            Some(DockGesture::Resizing) => {
                let height = (self.shelf.size_points().1 - point.y).max(Self::smallest_height_points());

                reply.commands.push(RegionCommand::ResizeRegion { height_points: height });
            }
            Some(DockGesture::PressedTile { entry, rect, from }) => {
                let travel = ((point.x - from.x).powi(2) + (point.y - from.y).powi(2)).sqrt();
                if travel < DRAG_THRESHOLD_POINTS {
                    return;
                }

                self.gesture = None;

                if let Some(pose) = self.pose_of(entry) {
                    reply.commands.push(pose_operator(pose, PoseAssetEdit::Blend { flipped: false, held: true }));

                    return;
                }

                if let Some(payload) = self.shelf.entry(entry).and_then(|shown| shown.drag_payload.clone()) {
                    reply.commands.push(RegionCommand::StartDrag { payload: DragPayload::Named(payload), from: rect });
                }
            }
            None => self.forward(event, reply),
        }
    }

    fn release(&mut self, flipped: bool, reply: &mut RegionReply) {
        if let Some(DockGesture::PressedTile { entry, .. }) = self.gesture.take()
            && let Some(pose) = self.pose_of(entry)
        {
            reply.commands.push(pose_operator(pose, PoseAssetEdit::Apply { flipped }));
        }

        reply.redraw = true;
    }

    fn forward(&mut self, event: &RegionEvent, reply: &mut RegionReply) {
        let answered = self.shelf.respond(&PopupEvent::Region(event.clone()));

        reply.redraw |= answered.redraw;
        if matches!(event, RegionEvent::PointerMoved { .. } | RegionEvent::PointerLeft) {
            self.tooltip = answered.tooltip;
        }

        for pick in answered.picks {
            if let PickedValue::Operation(ChoiceMenuOperation::Region(PressedOperation::AssetShelf(shelf_pick))) =
                pick.picked
            {
                reply.commands.push(shelf_operator(shelf_pick));
            }
        }

        if let Some(opened) = answered.opens_child.and_then(|child| self.child_command(child)) {
            reply.commands.push(opened);
        }
    }

    fn child_command(&self, child: ChildPopupRequest) -> Option<RegionCommand> {
        let has_settings = self.shows_poses()
            || self.shelf.spec().shelf.as_deref().is_some_and(|shelf| shelf.starts_with(BRUSH_SHELVES));

        if has_settings && child.owner_control == DISPLAY_CONTROL {
            let panel = NamedPanel::ShelfDisplay.panel_id().to_owned();

            return Some(RegionCommand::RunOperator { operation: PressedOperation::Popover { panel } });
        }

        menu_command(child)
    }
}
