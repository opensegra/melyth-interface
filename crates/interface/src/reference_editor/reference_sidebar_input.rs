use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, RegionCommand, RegionEvent, RegionReply};
use melyth_action_values::document::reference::ReferenceId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::fields::panel_field::{PanelField, REFERENCE_SIDEBAR_FIELD_OWNER, local_field_index};
use crate::reference_editor::reference_command::{OutlineTarget, ReferenceCommand};
use crate::reference_editor::reference_editor_region::{ReferenceEditorRegion, run_command};
use crate::reference_editor::reference_sidebar_control::ReferenceSidebarControl;
use crate::reference_editor::reference_sidebar_field::ReferenceSidebarField;
use crate::reference_editor::reference_sidebar_panels::widest_gap_middle;
use crate::reference_editor::reference_view_state::OutlineSelect;

const SMALLEST_HEIGHT_METRES: f64 = 0.001;
const LARGEST_HEIGHT_METRES: f64 = 10_000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Placement {
    Height(f64),
    OffsetU(f64),
    OffsetV(f64),
}

impl ReferenceEditorRegion {
    fn active_outline_target(&self) -> Option<OutlineTarget> {
        let part = self.snapshot.part.as_ref().filter(|part| part.is_mesh)?;

        Some(OutlineTarget { part: part.id, reference: self.state.active_reference? })
    }

    fn auto_outline_target(&self) -> Option<OutlineTarget> {
        let reference = self.state.active_reference?;

        match self.parts_list.next_part_to_outline() {
            Some(part) => Some(OutlineTarget { part: part.0, reference }),
            None => self.active_outline_target(),
        }
    }

    fn is_in_sidebar(&self, point: RegionPoint) -> bool {
        self.sidebar_rect().is_some_and(|sidebar| sidebar.contains(point))
    }

    fn sidebar_takes(&self, event: &RegionEvent) -> bool {
        let states = self.sidebar_behaviour.states();
        let editing = states.editing.widget.is_some();
        let held = states.pressed.is_some() || states.dragging.is_some();

        match event {
            RegionEvent::PointerMoved { point, .. } => held || self.is_in_sidebar(*point),
            RegionEvent::PointerPressed { point, .. } => editing || self.is_in_sidebar(*point),
            RegionEvent::PointerReleased { .. } => held,
            RegionEvent::ModifiedScroll { point, .. } => self.is_in_sidebar(*point),
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } => editing,
            RegionEvent::MenuChosen { .. } | RegionEvent::MenuDismissed { .. } => self.sidebar_menu_open,
            _ => false,
        }
    }

    pub fn respond_in_sidebar(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        if !self.sidebar_takes(event) {
            let leaves = matches!(event, RegionEvent::PointerMoved { .. } | RegionEvent::PointerLeft);

            if leaves && self.sidebar_behaviour.states().hovered.is_some() {
                self.sidebar_behaviour.respond(&RegionEvent::PointerLeft, &self.sidebar_hits);
                self.forget_layout();
            }

            return None;
        }

        if matches!(event, RegionEvent::PointerMoved { .. }) {
            self.hover = None;
        }
        if matches!(event, RegionEvent::MenuChosen { .. } | RegionEvent::MenuDismissed { .. }) {
            self.sidebar_menu_open = false;
        }

        let reply = self.sidebar_behaviour.respond(event, &self.sidebar_hits);

        self.hovered_tooltip = reply.tooltip.clone();

        Some(self.applied_sidebar_reply(reply))
    }

    fn applied_sidebar_reply(&mut self, mut reply: RegionReply) -> RegionReply {
        let commands = std::mem::take(&mut reply.commands);

        for command in commands {
            match command {
                RegionCommand::SetProperty { field, value: shown_value, gesture } => {
                    match self.sidebar_field_of(&field) {
                        Some(sidebar_field) => {
                            self.apply_sidebar_value(&sidebar_field, &shown_value, gesture, &mut reply)
                        }
                        None => reply.commands.push(RegionCommand::SetProperty { field, value: shown_value, gesture }),
                    }
                }
                RegionCommand::RunOperator { operation: PressedOperation::ReferenceSidebar(control) } => {
                    self.press_sidebar_control(&control, &mut reply)
                }
                RegionCommand::OpenMenu { control_id, options, below } => {
                    self.sidebar_menu_open = true;
                    reply.commands.push(RegionCommand::OpenMenu { control_id, options, below });
                }
                RegionCommand::TogglePanel { id } => {
                    if !self.closed_sidebar_panels.remove(&id) {
                        self.closed_sidebar_panels.insert(id);
                    }

                    reply.redraw = true;
                }
                other => reply.commands.push(other),
            }
        }

        if reply.redraw {
            self.forget_layout();
        }

        reply
    }

    fn sidebar_field_of(&self, field: &PanelField) -> Option<ReferenceSidebarField> {
        let index = local_field_index(field.key(), REFERENCE_SIDEBAR_FIELD_OWNER)?;

        self.sidebar_fields.get(index).cloned()
    }

    fn apply_sidebar_value(
        &mut self,
        field: &ReferenceSidebarField,
        shown_value: &ShownValue,
        gesture: Option<u64>,
        reply: &mut RegionReply,
    ) {
        let number = match shown_value {
            ShownValue::Real(number) => Some(*number),
            ShownValue::Whole(number) => Some(*number as f64),
            _ => None,
        };

        match (field, shown_value, number) {
            (ReferenceSidebarField::Control(control), ShownValue::Flag(_), _) => {
                self.press_sidebar_control(control, reply);
            }
            (ReferenceSidebarField::GridRows, ShownValue::Choice(rows), _) => {
                if let Ok(rows) = rows.parse() {
                    self.state.grid_rows = rows;
                }

                reply.redraw = true;
            }
            (ReferenceSidebarField::View { reference }, ShownValue::Choice(view), _) => {
                run_command(reply, &ReferenceCommand::SetView { reference: *reference, view: view.clone() });
                reply.redraw = true;
            }
            (ReferenceSidebarField::RealHeight, _, Some(number)) => self.commit_real_height(number, reply),
            (ReferenceSidebarField::Height { reference }, _, Some(number)) => {
                self.commit_placement(*reference, Placement::Height(number), gesture, reply);
            }
            (ReferenceSidebarField::OffsetU { reference }, _, Some(number)) => {
                self.commit_placement(*reference, Placement::OffsetU(number), gesture, reply);
            }
            (ReferenceSidebarField::OffsetV { reference }, _, Some(number)) => {
                self.commit_placement(*reference, Placement::OffsetV(number), gesture, reply);
            }
            _ => {}
        }
    }

    fn press_sidebar_control(&mut self, control: &ReferenceSidebarControl, reply: &mut RegionReply) {
        let reference = self.state.active_reference;

        match control {
            ReferenceSidebarControl::ShowGrid => self.state.shows_grid = !self.state.shows_grid,
            ReferenceSidebarControl::SnapToGrid => self.state.snaps_to_grid = !self.state.snaps_to_grid,
            ReferenceSidebarControl::MagneticLasso => self.state.traces_magnetically = !self.state.traces_magnetically,
            ReferenceSidebarControl::AutoOutline => {
                if let Some(target) = self.auto_outline_target() {
                    run_command(reply, &ReferenceCommand::AutoOutline { target });
                }
            }
            ReferenceSidebarControl::Lasso => self.toggle_outline_select(OutlineSelect::Lasso),
            ReferenceSidebarControl::Box => self.toggle_outline_select(OutlineSelect::Box),
            ReferenceSidebarControl::HideBackground => {
                if let Some(shown) = reference.and_then(|id| self.snapshot.reference(ReferenceId(id))) {
                    run_command(
                        reply,
                        &ReferenceCommand::SetBackgroundHidden {
                            reference: shown.id,
                            hidden: !shown.background_hidden,
                        },
                    );
                }
            }
            ReferenceSidebarControl::SnapToEdges => {
                if let Some(target) = self.active_outline_target() {
                    run_command(reply, &ReferenceCommand::SnapToEdges { target });
                }
            }
            ReferenceSidebarControl::RefineOutline => {
                if let Some(target) = self.active_outline_target() {
                    run_command(reply, &ReferenceCommand::RefineOutline { target });
                }
            }
            ReferenceSidebarControl::ClearOutline => {
                if let Some(target) = self.active_outline_target() {
                    self.overlay.selected_point = None;
                    run_command(reply, &ReferenceCommand::ClearOutline { target });
                }
            }
            ReferenceSidebarControl::AutoAlign => {
                let height_metres =
                    self.snapshot.aligned_height_metres.is_none().then_some(self.state.real_height_metres as f32);

                run_command(reply, &ReferenceCommand::AutoAlign { height_metres });
            }
            ReferenceSidebarControl::ShowMe => self.show_next_joint(),
            ReferenceSidebarControl::MeasureWidths => {
                self.state.measuring_widths = !self.state.measuring_widths;
                self.overlay.first_edge = None;

                if self.state.measuring_widths {
                    self.state.active_joint = self.next_joint_to_measure(None);
                }
            }
            ReferenceSidebarControl::MeasureFromCutOut => {
                if let Some(reference) = reference {
                    run_command(reply, &ReferenceCommand::MeasureWidths { reference });
                    self.measures_next_on_adopt = true;
                }
            }
            ReferenceSidebarControl::RemoveSkeleton => {
                self.state.active_joint = None;
                run_command(reply, &ReferenceCommand::RemoveSkeleton);
            }
            ReferenceSidebarControl::Joint { name } => {
                let chosen = (self.state.active_joint.as_deref() != Some(name.as_str())).then(|| name.clone());

                self.state.active_joint = chosen;
            }
            ReferenceSidebarControl::WrapBones => run_command(reply, &ReferenceCommand::WrapBones),
            ReferenceSidebarControl::Bone { name } => {
                let chosen = (self.state.active_bone.as_deref() != Some(name.as_str())).then(|| name.clone());

                self.state.active_bone = chosen;
            }
            ReferenceSidebarControl::AddRing { bone } => {
                let along = self
                    .snapshot
                    .cages
                    .iter()
                    .find(|cage| cage.bone == *bone)
                    .map_or(0.5, |cage| widest_gap_middle(&cage.rings_along));

                run_command(reply, &ReferenceCommand::AddCageRing { bone: bone.clone(), along });
            }
            ReferenceSidebarControl::RemoveRing { bone, ring } => {
                run_command(reply, &ReferenceCommand::RemoveCageRing { bone: bone.clone(), ring: *ring });
            }
            ReferenceSidebarControl::RemoveNet { bone } => {
                self.state.active_bone = None;
                run_command(reply, &ReferenceCommand::RemoveBoneCage { bone: bone.clone() });
            }
            ReferenceSidebarControl::Flip { reference } => {
                if let Some(shown) = self.snapshot.reference(ReferenceId(*reference)) {
                    run_command(
                        reply,
                        &ReferenceCommand::SetPlacement {
                            reference: shown.id,
                            height_metres: shown.height_metres,
                            u: shown.offset_u,
                            v: shown.offset_v,
                            flip: !shown.flip,
                            gesture: None,
                        },
                    );
                }
            }
            ReferenceSidebarControl::RemoveReference { reference } => {
                run_command(reply, &ReferenceCommand::RemoveReference { reference: *reference });
            }
        }

        reply.redraw = true;
    }

    fn toggle_outline_select(&mut self, select: OutlineSelect) {
        self.state.outline_select = (self.state.outline_select != Some(select)).then_some(select);
        self.overlay.lasso.clear();
        self.overlay.box_corners = None;
    }

    fn sidebar_gesture_of(&mut self, widget_gesture: Option<u64>) -> u64 {
        match (widget_gesture, self.sidebar_gesture) {
            (Some(widget), Some((held, ours))) if held == widget => ours,
            (Some(widget), _) => {
                let ours = self.new_gesture();

                self.sidebar_gesture = Some((widget, ours));

                ours
            }
            (None, _) => self.new_gesture(),
        }
    }

    fn commit_real_height(&mut self, number: f64, reply: &mut RegionReply) {
        self.state.real_height_metres = number.clamp(SMALLEST_HEIGHT_METRES, LARGEST_HEIGHT_METRES);
        if self.snapshot.aligned_height_metres.is_some() {
            run_command(
                reply,
                &ReferenceCommand::SetAlignedHeight { height_metres: self.state.real_height_metres as f32 },
            );
        }

        reply.redraw = true;
    }

    fn commit_placement(
        &mut self,
        reference: u64,
        placement: Placement,
        widget_gesture: Option<u64>,
        reply: &mut RegionReply,
    ) {
        let Some(shown) = self.snapshot.reference(ReferenceId(reference)).cloned() else {
            return;
        };

        let (mut height_metres, mut u, mut v) = (shown.height_metres, shown.offset_u, shown.offset_v);

        match placement {
            Placement::Height(number) => height_metres = number.clamp(SMALLEST_HEIGHT_METRES, LARGEST_HEIGHT_METRES),
            Placement::OffsetU(number) => u = number,
            Placement::OffsetV(number) => v = number,
        }

        let gesture = Some(self.sidebar_gesture_of(widget_gesture));

        run_command(
            reply,
            &ReferenceCommand::SetPlacement { reference: shown.id, height_metres, u, v, flip: shown.flip, gesture },
        );
    }

    pub fn press_key(&mut self, key: &str, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let command = modifiers.command || modifiers.control;

        match key {
            "n" if !command => {
                self.state.shows_sidebar = !self.state.shows_sidebar;
                self.refit_unless_navigated();
            }
            "'" if command => self.state.shows_grid = !self.state.shows_grid,
            "f" if !command && !modifiers.option => self.frame_subject(),
            _ => {
                if !self.press_canvas_key(key, modifiers.shift, reply) {
                    return;
                }
            }
        }

        self.refit();
        self.forget_layout();
        reply.redraw = true;
    }
}
