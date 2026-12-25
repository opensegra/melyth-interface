use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitTarget;
use crate::hit_path::region_event::RegionEvent;
use crate::popup::hosted_key::HostedKey;
use melyth_interface_draw::draw_list::{DrawItem, DrawList, FilledPolygon};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::popup::form_rows::FormRow;
use crate::popup::icon_grid_spec::{IconGridCell, IconGridSpec, PREVIEW_ICON_SCALE};
use crate::popup::menu_list_spec::{MINIMUM_WIDTH_POINTS, MenuListSpec};
use crate::popup::menu_motion_towards::MotionTowards;
use crate::popup::menu_onset::MenuChoiceMemory;
use crate::popup::popover_arrow::popover_arrow_polygons;
use crate::popup::popup_colours::{menu_back_inner, menu_back_outline};
use crate::popup::popup_error::PopupError;
use crate::popup::popup_event::PopupEvent;
use crate::popup::popup_geometry::{PopupPlacement, centre_of, popup_region_frame, union_of};
use crate::popup::popup_painter::LaidOutPopup;
use crate::popup::popup_region::{DismissRules, PopupPlace, PopupRegion};
use crate::popup::popup_reply::{ChildPopupRequest, PickedValue, PopupChoice, PopupId, RegionPopupReply, StackReply};
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::popup::tooltip_spec::TooltipSpec;
use crate::popup::tooltip_timing::{TooltipPass, TooltipResting, TooltipTiming};
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

pub struct OpenPopup {
    pub id: PopupId,
    pub kind: &'static str,
    pub rect: PointRect,
    pub region: PopupRegion,
    pub rules: DismissRules,
    pub owner: Option<(PopupId, String)>,
    anchor_centre: RegionPoint,
    anchor: PointRect,
    placement: PopupPlacement,
    closes_on_leave: bool,
    confine: PointRect,
    towards: Option<MotionTowards>,
}

#[derive(Default)]
pub struct PopupStack {
    popups: Store<OpenPopup>,
    next_id: u32,
    composed: Option<DrawList>,
    painted: bool,
    tooltip_timing: TooltipTiming,
    fades_menus: bool,
    menu_choices: MenuChoiceMemory,
}

impl OpenPopup {
    pub fn anchor(&self) -> PointRect {
        self.anchor
    }

    pub fn opens_beside_its_anchor(&self) -> bool {
        self.placement == PopupPlacement::BesideAnchor
    }
}

impl PopupStack {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn is_empty(&self) -> bool {
        self.popups.is_empty()
    }

    pub fn popups(&self) -> &[OpenPopup] {
        &self.popups
    }

    pub fn popup(&self, id: PopupId) -> Option<&OpenPopup> {
        self.popups.by_id(id)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn forget_painting(&mut self) {
        self.composed = None;
        self.painted = false;
    }

    pub fn root_menu(&self) -> Option<&OpenPopup> {
        self.popups.last().filter(|popup| {
            popup.owner.is_none()
                && popup.rules.modal
                && matches!(popup.region, PopupRegion::MenuList(_) | PopupRegion::Hosted(_))
        })
    }

    pub fn frame(&self) -> Option<PointRect> {
        let first = self.popups.first()?;
        let covered = self.popups.iter().skip(1).fold(first.rect, |covered, popup| union_of(covered, popup.rect));

        Some(rounded_out(popup_region_frame(covered)))
    }

    pub fn open(&mut self, spec: PopupSpec, atlas: &mut TextMeasure) -> Result<(PopupId, StackReply), PopupError> {
        let spec = spec.validated()?;

        if let PopupContent::Tooltip(tooltip) = &spec.content
            && !self.tooltip_timing.arms(&resting_of(tooltip))
        {
            return Err(PopupError::TooltipSuppressed);
        }

        let mut reply = StackReply::default();
        let opens_modal = !matches!(spec.content, PopupContent::Report(_) | PopupContent::Tooltip(_));
        let replaced: Vec<PopupId> =
            self.popups.iter().filter(|popup| opens_modal || !popup.rules.modal).map(|popup| popup.id).collect();

        for id in replaced {
            self.close_into(id, &mut reply);
        }

        let place = PopupPlace {
            placement: spec.placement,
            anchor: spec.anchor.point_rect(),
            anchor_shows_text: spec.anchor_shows_text,
            confine: spec.confine.point_rect(),
            opened_seconds: spec.opened_seconds,
        };
        let content = spec.content;

        if let PopupContent::Tooltip(tooltip) = &content {
            let pass = if tooltip.label_only { TooltipPass::QuickLabel } else { TooltipPass::Full };

            self.tooltip_timing.enter(resting_of(tooltip), centre_of(place.anchor), place.opened_seconds);
            self.tooltip_timing.note_shown(pass, place.opened_seconds);
        }

        let id = self.push(content, &place, None, atlas);

        if let Some(opened) = self.popups.last_mut() {
            opened.closes_on_leave = spec.closes_on_leave;
        }

        reply.opened.push(id);
        self.finish(&mut reply, true);

        Ok((id, reply))
    }

    fn push(
        &mut self,
        content: PopupContent,
        place: &PopupPlace,
        owner: Option<(PopupId, String)>,
        atlas: &mut TextMeasure,
    ) -> PopupId {
        let mut content = content;

        if let PopupContent::MenuList(menu) = &mut content {
            menu.minimum_width_points = if place.anchor_shows_text && place.anchor.width > 0.0 {
                place.anchor.width
            } else {
                MINIMUM_WIDTH_POINTS
            };
            menu.early_rows =
                if self.fades_menus { self.menu_choices.early_rows_of(&menu.rows) } else { Vec::new() };
            menu.opened_as_pulldown = place.placement.adjoins_its_anchor() && !menu.opened_as_submenu;
        }

        let kind = content.kind_name();
        let opened = PopupRegion::open(content, place, atlas);
        let id = PopupId(self.next_id);
        let mut region = opened.region;

        region.laid_out(atlas);
        self.next_id += 1;
        self.popups.push(OpenPopup {
            id,
            kind,
            rect: opened.rect,
            region,
            rules: opened.rules,
            owner,
            anchor_centre: centre_of(place.anchor),
            anchor: place.anchor,
            placement: place.placement,
            closes_on_leave: false,
            confine: place.confine,
            towards: None,
        });

        id
    }

    pub fn refresh_readings(&mut self, id: PopupId, fresh: &[FormRow]) -> StackReply {
        let mut reply = StackReply::default();
        let changed = match self.popups.by_id_mut(id).map(|popup| &mut popup.region) {
            Some(PopupRegion::Form(region)) => region.refresh_readings(fresh),
            _ => false,
        };

        self.finish(&mut reply, changed);

        reply
    }

    pub fn close(&mut self, id: PopupId) -> StackReply {
        let mut reply = StackReply::default();

        self.close_into(id, &mut reply);

        let changed = !reply.closed.is_empty();

        self.finish(&mut reply, changed);

        reply
    }

    pub fn close_all(&mut self) -> StackReply {
        let closed: Vec<PopupId> = self.popups.drain(..).into_iter().map(|popup| popup.id).collect();
        let mut reply = StackReply { closed, ..StackReply::default() };
        let changed = !reply.closed.is_empty();

        self.finish(&mut reply, changed);

        reply
    }

    fn close_into(&mut self, id: PopupId, reply: &mut StackReply) {
        if !self.popups.contains_id(id) {
            return;
        }

        let children: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| popup.owner.as_ref().is_some_and(|(owner, _)| *owner == id))
            .map(|popup| popup.id)
            .collect();

        for child in children {
            self.close_into(child, reply);
        }

        if let Some(position) = self.popups.position_of(id) {
            self.popups.remove(position);
            reply.closed.push(id);
        }
    }

    fn finish(&mut self, reply: &mut StackReply, changed: bool) {
        if changed || reply.redraw {
            self.forget_painting();
            reply.redraw = true;
        }

        reply.frame = self.frame();
        reply.animating = self.popups.iter().any(|popup| popup.region.is_animating());
    }

    fn top_modal(&self) -> Option<usize> {
        self.popups.iter().rposition(|popup| popup.rules.modal)
    }

    pub fn respond(&mut self, event: &PopupEvent, now_seconds: f64, atlas: &mut TextMeasure) -> StackReply {
        let mut reply = StackReply::default();

        if *event == PopupEvent::FrameTick {
            let ticked: Vec<PopupId> = self.popups.iter().map(|popup| popup.id).collect();

            for id in ticked {
                if let Some(index) = self.popups.position_of(id) {
                    self.route_to(index, event, now_seconds, atlas, &mut reply);
                }
            }

            let changed = !reply.closed.is_empty() || !reply.opened.is_empty();

            self.finish(&mut reply, changed);

            return reply;
        }

        let showed_a_tooltip = self.shows_a_tooltip();

        self.dismiss_passive(event, &mut reply);
        self.dismiss_left_tooltips(event, now_seconds, &mut reply);
        self.dismiss_moved_from_tooltips(event, now_seconds, &mut reply);
        self.dismiss_left_menus(event, now_seconds, &mut reply);

        if showed_a_tooltip && !self.shows_a_tooltip() {
            self.tooltip_timing.note_closed(now_seconds);
        }

        let Some(mut top) = self.top_modal() else {
            let changed = !reply.closed.is_empty();

            self.finish(&mut reply, changed);

            return reply;
        };

        reply.consumed = true;

        let editing_text = self.popups.get(top).is_some_and(|popup| popup.region.is_editing_text());

        if event.is_escape() && !editing_text && self.popups.get(top).is_some_and(|popup| popup.rules.escape_closes) {
            if let Some(id) = self.popups.get(top).map(|popup| popup.id) {
                let closing = self.menu_chain_root(id).unwrap_or(id);

                self.close_into(closing, &mut reply);
            }

            self.finish(&mut reply, true);

            return reply;
        }

        if let (true, Some(point)) = (event.is_press(), event.pointer_point()) {
            match self.press_target(top, point) {
                PressTarget::Outside => {
                    for popup in self.popups.iter_mut().filter(|popup| popup.rules.modal) {
                        let id = popup.id;
                        let pending = popup.region.take_pending_text();

                        reply.choices.extend(pending.picks.into_iter().map(|pick| PopupChoice {
                            popup: id,
                            control_id: pick.control_id,
                            picked: pick.picked,
                        }));
                    }

                    let modal: Vec<PopupId> =
                        self.popups.iter().filter(|popup| popup.rules.modal).map(|popup| popup.id).collect();

                    for id in modal {
                        self.close_into(id, &mut reply);
                    }

                    self.finish(&mut reply, true);

                    return reply;
                }
                PressTarget::Popup(index) if index < top => {
                    let above: Vec<PopupId> = self.popups.iter().skip(index + 1).map(|popup| popup.id).collect();

                    for id in above {
                        self.close_into(id, &mut reply);
                    }

                    top = index;
                }
                PressTarget::Popup(_) | PressTarget::Region => {}
            }
        }

        if let PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) = event {
            top = self.menu_under_pointer(top, *point).unwrap_or(top);
        }

        self.route_to(top, event, now_seconds, atlas, &mut reply);

        let changed = !reply.closed.is_empty() || !reply.opened.is_empty();

        self.finish(&mut reply, changed);

        reply
    }

    fn menu_chain_root(&self, id: PopupId) -> Option<PopupId> {
        let popup = self.popup(id)?;
        let (owner, _) = popup.owner.as_ref()?;
        let owner_popup = self.popup(*owner)?;
        if !matches!(popup.region, PopupRegion::MenuList(_)) || !matches!(owner_popup.region, PopupRegion::MenuList(_))
        {
            return None;
        }

        Some(self.menu_chain_root(*owner).unwrap_or(*owner))
    }

    fn menu_under_pointer(&self, top: usize, point: RegionPoint) -> Option<usize> {
        let top_popup = self.popups.get(top)?;
        if top_popup.rect.contains(point) || self.menu_chain_root(top_popup.id).is_none() {
            return None;
        }

        self.popups
            .get(..top)?
            .iter()
            .rposition(|popup| matches!(popup.region, PopupRegion::MenuList(_)) && popup.rect.contains(point))
    }

    fn close_children_of(&mut self, id: PopupId, reply: &mut StackReply) {
        let children: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| popup.owner.as_ref().is_some_and(|(owner, _)| *owner == id))
            .map(|popup| popup.id)
            .collect();

        for child in children {
            self.close_into(child, reply);
        }
    }

    fn press_target(&self, top: usize, point: RegionPoint) -> PressTarget {
        let Some(top_popup) = self.popups.get(top) else { return PressTarget::Outside };
        if !top_popup.rules.outside_press_closes {
            return PressTarget::Region;
        }

        match self.popups.iter().rposition(|popup| popup.rules.modal && popup.rect.contains(point)) {
            Some(index) => PressTarget::Popup(index),
            None => PressTarget::Outside,
        }
    }

    fn dismiss_left_menus(&mut self, event: &PopupEvent, now_seconds: f64, reply: &mut StackReply) {
        if event.is_press() {
            return;
        }
        let Some(point) = event.pointer_point() else { return };

        self.track_motion_towards(point, now_seconds);

        if self.popups.iter().any(|popup| popup.rect.contains(point)) {
            return;
        }

        let left: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| popup.closes_on_leave)
            .filter(|popup| !popup.towards.is_some_and(MotionTowards::is_heading_towards))
            .filter(|popup| !popup.region.keeps_open_at(now_seconds))
            .filter(|popup| !self.safety_chain_holds(popup, point))
            .map(|popup| popup.id)
            .collect();

        for id in left {
            self.close_into(id, reply);
        }
    }

    fn track_motion_towards(&mut self, point: RegionPoint, now_seconds: f64) {
        for popup in &mut self.popups {
            let rect = popup.rect;
            let is_root = popup.owner.is_none();
            let started = popup
                .towards
                .filter(|towards| towards.is_heading_towards())
                .unwrap_or_else(|| MotionTowards::started_at(point, now_seconds));

            popup.towards = Some(if rect.contains(point) {
                started
            } else {
                started.checked_against(rect, point, now_seconds, is_root)
            });
        }
    }

    fn safety_chain_holds(&self, popup: &OpenPopup, point: RegionPoint) -> bool {
        let mut level = Some(popup);

        while let Some(held) = level {
            if held.anchor.contains(point) || leave_safety_of(held).contains(point) {
                return true;
            }

            level = held.owner.as_ref().and_then(|(owner, _)| self.popup(*owner));
        }

        false
    }

    pub fn settled_tooltip_pass(&mut self, now_seconds: f64) -> Option<TooltipPass> {
        self.tooltip_timing.settle(now_seconds)
    }

    pub fn note_showing_tooltips(&mut self, shows_tooltips: bool) {
        self.tooltip_timing.note_showing_tooltips(shows_tooltips);
    }

    pub fn note_fading_menus(&mut self, fades_menus: bool) {
        self.fades_menus = fades_menus;
    }

    pub fn note_dragging(&mut self, a_drag_is_running: bool) {
        self.tooltip_timing.note_dragging(a_drag_is_running);
    }

    pub fn hold_tooltips_until_movement(&mut self, now_seconds: f64) -> StackReply {
        let mut reply = StackReply::default();

        self.tooltip_timing.hold_until_movement(now_seconds);
        self.close_every_tooltip(&mut reply);

        let changed = !reply.closed.is_empty();

        self.finish(&mut reply, changed);

        reply
    }

    fn close_every_tooltip(&mut self, reply: &mut StackReply) {
        let shown: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| matches!(popup.region, PopupRegion::Tooltip(_)))
            .map(|popup| popup.id)
            .collect();

        for id in shown {
            self.close_into(id, reply);
        }
    }

    pub fn shows_a_popup_over_the_screen(&self) -> bool {
        self.popups.iter().any(|popup| !matches!(popup.region, PopupRegion::Tooltip(_)))
    }

    fn shows_a_tooltip(&self) -> bool {
        self.popups.iter().any(|popup| matches!(popup.region, PopupRegion::Tooltip(_)))
    }

    fn dismiss_left_tooltips(&mut self, event: &PopupEvent, now_seconds: f64, reply: &mut StackReply) {
        let Some(point) = event.pointer_point() else { return };

        let left: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| matches!(popup.region, PopupRegion::Tooltip(_)))
            .filter(|popup| !popup.anchor.contains(point))
            .map(|popup| popup.id)
            .collect();

        if left.is_empty() {
            return;
        }

        self.tooltip_timing.leave(now_seconds);

        for id in left {
            self.close_into(id, reply);
        }
    }

    fn dismiss_moved_from_tooltips(&mut self, event: &PopupEvent, now_seconds: f64, reply: &mut StackReply) {
        let Some(point) = event.pointer_point() else { return };
        if !self.tooltip_timing.note_pointer(point, now_seconds) {
            return;
        }

        self.close_every_tooltip(reply);
    }

    fn dismiss_passive(&mut self, event: &PopupEvent, reply: &mut StackReply) {
        let any_input = event.is_press()
            || event.is_key_press()
            || matches!(event, PopupEvent::Region(crate::hit_path::region_event::RegionEvent::Scrolled { .. }));
        let pointer = event.pointer_point();
        let dismissed: Vec<PopupId> = self
            .popups
            .iter()
            .filter(|popup| !popup.rules.modal)
            .filter(|popup| {
                let left_behind = match (popup.rules.leave_distance_points, pointer) {
                    (Some(distance), Some(point)) => {
                        let dx = point.x - popup.anchor_centre.x;
                        let dy = point.y - popup.anchor_centre.y;

                        (dx * dx + dy * dy).sqrt() > distance
                    }
                    _ => false,
                };

                (popup.rules.any_input_closes && any_input) || left_behind
            })
            .map(|popup| popup.id)
            .collect();

        for id in dismissed {
            self.close_into(id, reply);
        }
    }

    fn route_to(
        &mut self,
        index: usize,
        event: &PopupEvent,
        now_seconds: f64,
        atlas: &mut TextMeasure,
        reply: &mut StackReply,
    ) {
        let Some(popup) = self.popups.get_mut(index) else { return };

        let local = event.moved_by(-popup.rect.x, -popup.rect.y);

        popup.region.laid_out(atlas);

        let answered = popup.region.respond(&local, now_seconds);
        let replying =
            ReplyingPopup { id: popup.id, rect: popup.rect, confine: popup.confine, owner: popup.owner.clone() };

        self.adopt_region_reply(replying, answered, atlas, reply);
    }

    fn adopt_region_reply(
        &mut self,
        replying: ReplyingPopup,
        answered: RegionPopupReply,
        atlas: &mut TextMeasure,
        reply: &mut StackReply,
    ) {
        let ReplyingPopup { id, rect, confine, owner } = replying;

        reply.redraw |= answered.redraw;
        if answered.tooltip.is_some() {
            reply.tooltip = answered.tooltip.clone();
        }

        if self.popup(id).is_some_and(|popup| matches!(popup.region, PopupRegion::MenuList(_))) {
            for pick in &answered.picks {
                self.menu_choices.note_chosen(&pick.control_id);
            }
        }

        let menu_root = self.menu_chain_root(id);
        let picked_in_submenu = menu_root.is_some() && !answered.picks.is_empty();

        for pick in answered.picks {
            if let Some(root) = menu_root {
                reply.choices.push(PopupChoice { popup: root, control_id: pick.control_id, picked: pick.picked });

                continue;
            }

            match &owner {
                Some((owner_id, owner_control)) => {
                    let picked = match pick.picked {
                        PickedValue::Pressed => PickedValue::Choice(pick.control_id),
                        other => other,
                    };

                    if let Some(parent) = self.popups.by_id_mut(*owner_id) {
                        parent.region.adopt_pick(owner_control, &picked);
                    }

                    reply.choices.push(PopupChoice { popup: *owner_id, control_id: owner_control.clone(), picked });
                }
                None => reply.choices.push(PopupChoice { popup: id, control_id: pick.control_id, picked: pick.picked }),
            }
        }

        if answered.closes {
            self.close_into(id, reply);
        }

        if let (Some(root), true) = (menu_root, picked_in_submenu) {
            self.close_into(root, reply);
        }

        if answered.closes_children {
            self.close_children_of(id, reply);
        }

        if let Some(ChildPopupRequest { owner_control, anchor, placement, content }) = answered.opens_child {
            let already_open = self.popups.iter().any(|popup| {
                popup.owner.as_ref().is_some_and(|(owner, control)| *owner == id && *control == owner_control)
            });
            if already_open || self.popup(id).is_none() {
                return;
            }

            self.close_children_of(id, reply);

            let place = PopupPlace {
                placement,
                anchor: PointRect::new(anchor.x + rect.x, anchor.y + rect.y, anchor.width, anchor.height),
                anchor_shows_text: true,
                confine,
                opened_seconds: 0.0,
            };
            let child = self.push(content, &place, Some((id, owner_control)), atlas);

            reply.opened.push(child);
        }
    }

    pub fn hosted_popups(&self) -> Vec<(PopupId, HostedKey)> {
        self.popups
            .iter()
            .filter_map(|popup| match &popup.region {
                PopupRegion::Hosted(region) => Some((popup.id, region.host()?.clone())),
                _ => None,
            })
            .collect()
    }

    pub fn take_hosted_events(&mut self) -> Vec<(PopupId, Option<HostedKey>, Vec<RegionEvent>)> {
        self.popups
            .iter_mut()
            .filter_map(|popup| match &mut popup.region {
                PopupRegion::Hosted(region) => {
                    let events = region.take_events();

                    (!events.is_empty()).then(|| (popup.id, region.host().cloned(), events))
                }
                _ => None,
            })
            .collect()
    }

    pub fn supply_hosted(&mut self, id: PopupId, laid: LaidOutPopup, size_points: (f32, f32)) -> bool {
        let Some(popup) = self.popups.by_id_mut(id) else { return false };
        let PopupRegion::Hosted(region) = &mut popup.region else { return false };

        region.supply(laid.draw, laid.hits, size_points);
        popup.rect.width = size_points.0;
        popup.rect.height = size_points.1;
        self.forget_painting();

        true
    }

    pub fn open_choice_menu(
        &mut self,
        owner: PopupId,
        owner_control: &str,
        anchor: PointRect,
        menu: MenuListSpec,
        atlas: &mut TextMeasure,
    ) -> StackReply {
        let mut reply = StackReply::default();
        let Some(owner_popup) = self.popups.by_id(owner) else { return reply };

        let place = PopupPlace {
            placement: PopupPlacement::BelowAnchor,
            anchor: PointRect::new(
                anchor.x + owner_popup.rect.x,
                anchor.y + owner_popup.rect.y,
                anchor.width,
                anchor.height,
            ),
            anchor_shows_text: true,
            confine: owner_popup.confine,
            opened_seconds: 0.0,
        };
        let child = self.push(PopupContent::MenuList(menu), &place, Some((owner, owner_control.to_owned())), atlas);

        reply.opened.push(child);
        self.finish(&mut reply, true);

        reply
    }

    pub fn open_icon_grid(
        &mut self,
        owner: PopupId,
        owner_control: &str,
        anchor: PointRect,
        cells: Vec<IconGridCell>,
        chosen: Option<String>,
        atlas: &mut TextMeasure,
    ) -> StackReply {
        let mut reply = StackReply::default();
        let Some(owner_popup) = self.popups.by_id(owner) else { return reply };

        let place = PopupPlace {
            placement: PopupPlacement::BelowAnchor,
            anchor: PointRect::new(
                anchor.x + owner_popup.rect.x,
                anchor.y + owner_popup.rect.y,
                anchor.width,
                anchor.height,
            ),
            anchor_shows_text: true,
            confine: owner_popup.confine,
            opened_seconds: 0.0,
        };
        let spec = IconGridSpec { cells, chosen, icon_scale: PREVIEW_ICON_SCALE, shows_labels: false };
        let child = self.push(PopupContent::IconGrid(spec), &place, Some((owner, owner_control.to_owned())), atlas);

        reply.opened.push(child);
        self.finish(&mut reply, true);

        reply
    }

    pub fn composed(&mut self, atlas: &mut TextMeasure) -> Option<&DrawList> {
        let frame = self.frame()?;

        if self.composed.is_none() {
            let mut composed = DrawList::default();

            for popup in &mut self.popups {
                let by = RegionPoint { x: popup.rect.x - frame.x, y: popup.rect.y - frame.y };

                composed.items.extend(popup.region.laid_out(atlas).draw.items.iter().map(|drawn| drawn.moved_by(by)));
                composed
                    .items
                    .extend(popover_arrow_of(popup).into_iter().map(|arrow| DrawItem::Polygon(arrow).moved_by(by)));
            }

            self.composed = Some(composed);
        }

        self.composed.as_ref()
    }

    pub fn targets(&mut self, atlas: &mut TextMeasure) -> Vec<(PopupId, HitTarget)> {
        self.popups
            .iter_mut()
            .flat_map(|popup| {
                let (id, origin) = (popup.id, popup.rect);

                popup.region.laid_out(atlas).hits.targets.iter().cloned().map(move |mut target| {
                    target.rect = PointRect::new(
                        target.rect.x + origin.x,
                        target.rect.y + origin.y,
                        target.rect.width,
                        target.rect.height,
                    );

                    (id, target)
                })
            })
            .collect()
    }
}

enum PressTarget {
    Outside,
    Region,
    Popup(usize),
}

struct ReplyingPopup {
    id: PopupId,
    rect: PointRect,
    confine: PointRect,
    owner: Option<(PopupId, String)>,
}

fn resting_of(tooltip: &TooltipSpec) -> TooltipResting<'_> {
    TooltipResting {
        control_id: &tooltip.control_id,
        has_something_to_say: tooltip.has_something_to_say(),
        shows_quick_label_first: tooltip.label_only,
        is_tall_label: tooltip.is_tall_label,
        is_forced: false,
    }
}

pub fn popover_arrow_of(popup: &OpenPopup) -> Vec<FilledPolygon> {
    if popup.placement != PopupPlacement::CentredBelowAnchor {
        return Vec::new();
    }

    let panel = PointRect::new(0.0, 0.0, popup.rect.width, popup.rect.height);
    let points_up = popup.rect.y >= popup.anchor.y;

    popover_arrow_polygons(
        panel,
        popup.anchor_centre.x - popup.rect.x,
        points_up,
        menu_back_inner(),
        menu_back_outline(),
    )
}

fn rounded_out(rect: PointRect) -> PointRect {
    let left = rect.x.floor();
    let top = rect.y.floor();

    PointRect::new(left, top, (rect.max_x() - left).ceil(), (rect.max_y() - top).ceil())
}

pub const LEAVE_SAFETY_POINTS: f32 = 40.0;
pub const LEAVE_SAFETY_TOWARDS_ANCHOR_POINTS: f32 = 3.0;

fn leave_safety_of(popup: &OpenPopup) -> PointRect {
    let rect = popup.rect;
    let centre = popup.anchor_centre;
    let margin = |anchor_side: bool| if anchor_side { LEAVE_SAFETY_TOWARDS_ANCHOR_POINTS } else { LEAVE_SAFETY_POINTS };
    let left = rect.x - margin(centre.x < rect.x);
    let right = rect.max_x() + margin(centre.x > rect.max_x());
    let top = rect.y - margin(centre.y < rect.y);
    let bottom = rect.max_y() + margin(centre.y > rect.max_y());

    PointRect::new(left, top, right - left, bottom - top)
}

impl StoredBlock for OpenPopup {
    type Key = PopupId;

    fn store_key(&self) -> PopupId {
        self.id
    }
}
