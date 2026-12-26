use melyth_interface_draw::point_rect::PointRect;

use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_control;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::popup::popup_identity::PopupIdentity;
use crate::timeline::timeline_operators::TimelineOperation;

#[derive(Clone)]
pub struct FooterControls {
    behaviour: WidgetBehaviour,
    pub hits: HitList,
    pub kept: KeptHeader,
    pub strip: HeaderStrip,
}

impl FooterControls {
    pub fn new() -> Self {
        Self {
            behaviour: WidgetBehaviour::new(),
            hits: HitList::default(),
            kept: KeptHeader::default(),
            strip: HeaderStrip::default(),
        }
    }

    pub fn states(&self) -> &WidgetStates {
        self.behaviour.states()
    }

    pub fn holds_pointer(&self) -> bool {
        let states = self.behaviour.states();

        states.pressed.is_some() || states.dragging.is_some()
    }

    pub fn is_editing(&self) -> bool {
        self.behaviour.states().editing.widget.is_some()
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.behaviour.states().hovered?;

        self.hits.targets.iter().find(|target| target.widget == hovered)?.tooltip.as_deref()
    }

    pub fn takes_press(&self, footer: Option<PointRect>, event: &RegionEvent) -> bool {
        match event {
            RegionEvent::PointerPressed { point, .. } => {
                self.is_editing() || footer.is_some_and(|footer| footer.contains(*point))
            }
            RegionEvent::PointerReleased { .. } => self.holds_pointer(),
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } => self.is_editing(),
            _ => false,
        }
    }

    pub fn respond(&mut self, event: &RegionEvent) -> (RegionReply, bool) {
        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.hits);
        let hits = &self.hits;

        for command in &mut reply.commands {
            let RegionCommand::RunOperator { operation: PressedOperation::Timeline(TimelineOperation::Popup(popup)) } =
                command
            else {
                continue;
            };

            let popup = *popup;
            let Some(anchor) = find_target_with_control(hits, popup.control_id()).map(|target| target.rect) else {
                continue;
            };

            *command =
                RegionCommand::OpenPopup { popup: PopupIdentity::Recorded { id: popup.panel_id().to_owned() }, anchor };
        }

        let changed = &states_before != self.behaviour.states();

        (reply, changed)
    }
}
