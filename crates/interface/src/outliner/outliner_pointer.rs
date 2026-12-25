use crate::hit_path::region_event::{KeyModifiers, RegionCommand, RegionReply};
use crate::outliner::outliner_geometry::row_region_top;
use crate::popup::popup_identity::PopupIdentity;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::outliner::outliner_context_menu::OutlinerPopup;
use crate::outliner::outliner_geometry::{PointerSpot, ROW_HEIGHT_POINTS, RowZone, shows_disclosure};
use crate::outliner::outliner_layout::{DropMark, DropZone};
use crate::outliner::outliner_open_menu::OutlinerOpenMenu;
use crate::outliner::outliner_operator::{
    ActivateFlags, BoxSelectMode, DropFlags, OutlinerOperator, RestrictionSpread,
};
use crate::outliner::outliner_region::{OutlinerRegion, PointerGesture, box_between, open_menu, run_operator};
use crate::outliner::outliner_row_value::RowValueShown;
use crate::outliner::outliner_snapshot::{OutlinerRowKind, ShownOutlinerRow};
use crate::outliner::outliner_view_state::OutlinerViewOpening;

const DRAG_THRESHOLD_POINTS: f32 = 4.0;
const EDGE_FRACTION: f32 = 0.25;

struct PressedRow {
    index: usize,
    zone: RowZone,
    point: RegionPoint,
    modifiers: KeyModifiers,
    clicks: u8,
    icon_member: Option<String>,
}

fn restriction_spread_of(modifiers: KeyModifiers, kind: OutlinerRowKind) -> RestrictionSpread {
    if OutlinerRegion::extends_selection(modifiers) && kind == OutlinerRowKind::Collection {
        return RestrictionSpread::Isolate;
    }

    if modifiers.shift { RestrictionSpread::Children } else { RestrictionSpread::Row }
}

fn moved_far(start: RegionPoint, point: RegionPoint) -> bool {
    (point.x - start.x).hypot(point.y - start.y) >= DRAG_THRESHOLD_POINTS
}

fn is_draggable(row: &ShownOutlinerRow) -> bool {
    matches!(row.kind, OutlinerRowKind::Object | OutlinerRowKind::Collection)
}

fn drop_zone_of(row: &ShownOutlinerRow, fraction: f32) -> DropZone {
    match row.kind {
        OutlinerRowKind::Collection if fraction < EDGE_FRACTION => DropZone::Before,
        OutlinerRowKind::Collection if fraction > 1.0 - EDGE_FRACTION => DropZone::After,
        _ => DropZone::Into,
    }
}

fn drop_flags_of(modifiers: KeyModifiers) -> DropFlags {
    DropFlags {
        parents: modifiers.shift,
        links: modifiers.command || modifiers.control,
        drops_transform: modifiers.option,
    }
}

fn box_mode_of(modifiers: KeyModifiers, armed: bool) -> BoxSelectMode {
    if modifiers.command || modifiers.control {
        BoxSelectMode::Subtract
    } else if modifiers.shift || armed {
        BoxSelectMode::Add
    } else {
        BoxSelectMode::Set
    }
}

impl OutlinerRegion {
    fn row_fraction(&self, index: usize, point: RegionPoint) -> f32 {
        let top = row_region_top(index, self.scroll_y_points, self.top_offset_points, self.header_side());

        ((point.y - top) / ROW_HEIGHT_POINTS).clamp(0.0, 1.0)
    }

    pub fn move_pointer(&mut self, point: RegionPoint, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let spot = self.spot_at(point);
        let (row, header, entry) = match spot {
            PointerSpot::Row { index, .. } => (Some(index), None, None),
            PointerSpot::Header(control) => (None, Some(control), None),
            PointerSpot::Popover(entry) => (None, None, entry),
            _ => (None, None, None),
        };

        if (row, header, entry) != (self.hovered_row, self.hovered_header, self.hovered_entry) {
            self.hovered_row = row;
            self.hovered_header = header;
            self.hovered_entry = entry;
            self.forget_drawing();
            reply.redraw = true;
        }

        self.hovered_tooltip = self.tooltip_at(point);
        reply.tooltip = self.hovered_tooltip.clone();

        self.continue_gesture(point, spot, modifiers, reply);
    }

    fn continue_gesture(
        &mut self,
        point: RegionPoint,
        spot: PointerSpot,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        let Some(gesture) = self.gesture.clone() else { return };

        match gesture {
            PointerGesture::RowPress { index, start } if moved_far(start, point) => {
                let dragged = self.snapshot.rows.get(index).filter(|row| is_draggable(row)).map(|row| row.id.clone());

                self.gesture = match (self.box_armed, dragged) {
                    (false, Some(dragged)) => {
                        Some(PointerGesture::RowDrag { dragged, point, mark: None, fraction_permille: 500 })
                    }
                    _ => Some(PointerGesture::Box { start, end: point, mode: box_mode_of(modifiers, self.box_armed) }),
                };
                self.continue_gesture(point, spot, modifiers, reply);
            }
            PointerGesture::RowDrag { dragged, .. } => {
                let (mark, fraction_permille) = match spot {
                    PointerSpot::Row { index, .. } => {
                        let fraction = self.row_fraction(index, point);
                        let zone =
                            self.snapshot.rows.get(index).map_or(DropZone::Into, |row| drop_zone_of(row, fraction));

                        (Some(DropMark { index, zone }), (fraction * 1000.0).round() as u16)
                    }
                    _ => (None, 500),
                };

                self.gesture = Some(PointerGesture::RowDrag { dragged, point, mark, fraction_permille });
                self.forget_drawing();
                reply.redraw = true;
            }
            PointerGesture::BelowPress { start } if moved_far(start, point) => {
                self.gesture =
                    Some(PointerGesture::Box { start, end: point, mode: box_mode_of(modifiers, self.box_armed) });
                self.forget_drawing();
                reply.redraw = true;
            }
            PointerGesture::Box { start, mode, .. } => {
                self.gesture = Some(PointerGesture::Box { start, end: point, mode });
                self.forget_drawing();
                reply.redraw = true;
            }
            PointerGesture::Sweep { opens, depth } => {
                if let PointerSpot::Row { index, .. } = spot
                    && let Some(row) = self.snapshot.rows.get(index)
                    && shows_disclosure(row)
                    && row.depth == depth
                    && row.expanded != opens
                {
                    let id = row.id.clone();

                    self.state.set_open(&id, opens);
                    run_operator(reply, &OutlinerOperator::OpenClose { row: id });
                }
            }
            PointerGesture::ColumnSweep { column, restricted } => {
                if let PointerSpot::Row { index, .. } = spot
                    && let Some(row) = self.snapshot.rows.get(index)
                    && row.restriction(column).is_some_and(|current| current != restricted)
                {
                    let operator =
                        OutlinerOperator::Restrict { row: row.id.clone(), column, spread: RestrictionSpread::Row };

                    run_operator(reply, &operator);
                }
            }
            _ => {}
        }
    }

    pub fn press_at(&mut self, point: RegionPoint, modifiers: KeyModifiers, clicks: u8, reply: &mut RegionReply) {
        self.gesture = None;

        let spot = self.spot_at(point);
        let pressed_header = match spot {
            PointerSpot::Header(control) => self.header_rect(control).map(|rect| (control, rect)),
            _ => None,
        };
        let pressed_member = match spot {
            PointerSpot::Row { zone: RowZone::Icon | RowZone::Name, .. } => self.icon_member_at(point),
            _ => None,
        };

        self.end_text_entry_outside(spot, reply);

        if self.popover_open {
            if let PointerSpot::Popover(entry) = spot {
                if let Some(entry) = entry {
                    self.press_filter_entry(entry, reply);
                }

                return;
            }

            self.popover_open = false;
            self.forget_layout();
            reply.redraw = true;

            if matches!(spot, PointerSpot::Header(crate::outliner::outliner_geometry::HeaderControl::FilterPopover)) {
                return;
            }
        }

        match spot {
            PointerSpot::Header(_) => {
                if let Some((control, rect)) = pressed_header {
                    self.press_header(control, rect, reply);
                }
            }
            PointerSpot::Row { index, zone } => {
                let pressed_row = PressedRow { index, zone, point, modifiers, clicks, icon_member: pressed_member };

                self.press_row(pressed_row, reply);
            }
            PointerSpot::BelowRows => self.gesture = Some(PointerGesture::BelowPress { start: point }),
            PointerSpot::Popover(_) | PointerSpot::HeaderSpace | PointerSpot::Outside => {}
        }
    }

    fn press_row(&mut self, pressed: PressedRow, reply: &mut RegionReply) {
        let Some(row) = self.snapshot.rows.get(pressed.index).cloned() else { return };

        let PressedRow { index, zone, point, modifiers, clicks, icon_member } = pressed;
        let extend = Self::extends_selection(modifiers);

        self.pressed_row = Some(row.id.clone());

        match zone {
            RowZone::Disclosure => self.press_disclosure(&row, modifiers, reply),
            RowZone::Column(column) => {
                let spread = restriction_spread_of(modifiers, row.kind);
                let restricted = !row.restriction(column).unwrap_or(false);

                run_operator(reply, &OutlinerOperator::Restrict { row: row.id.clone(), column, spread });

                if spread == RestrictionSpread::Row {
                    self.gesture = Some(PointerGesture::ColumnSweep { column, restricted });
                }
            }
            RowZone::Value => self.press_row_value(&row, point, reply),
            RowZone::Mode => run_operator(reply, &OutlinerOperator::ToggleEditMode { row: row.id, extend }),
            RowZone::Lock => run_operator(reply, &OutlinerOperator::ToggleLock { row: row.id }),
            RowZone::FakeUser => run_operator(reply, &OutlinerOperator::ToggleFakeUser { row: row.id }),
            RowZone::Icon | RowZone::Name => {
                if let Some(member) = icon_member {
                    self.press_icon_member(&row, member, point, extend, reply);
                    return;
                }
                if clicks >= 2 {
                    self.double_click_row(row, zone, (point, modifiers), reply);
                    return;
                }

                self.gesture = Some(PointerGesture::RowPress { index, start: point });
            }
        }
    }

    fn press_row_value(&mut self, row: &ShownOutlinerRow, point: RegionPoint, reply: &mut RegionReply) {
        let Some(shown_value) = row.value.clone() else { return };

        match shown_value.shown {
            RowValueShown::OverrideEditable { .. } => {
                run_operator(reply, &OutlinerOperator::OverrideEditableToggle { row: row.id.clone() });
            }
            RowValueShown::Note { .. } => {}
            _ if !shown_value.settable => {}
            RowValueShown::Flag { path, on } => {
                reply.commands.push(RegionCommand::SetProperty {
                    field: path.into(),
                    value: ShownValue::Flag(!on),
                    gesture: None,
                });
                reply.redraw = true;
            }
            RowValueShown::Typed { path, text, kind } => self.start_value_entry(path, kind, text, reply),
            RowValueShown::Chosen { path, options, .. } => {
                let below = PointRect::new(point.x, point.y + ROW_HEIGHT_POINTS / 2.0, ROW_HEIGHT_POINTS, 0.0);

                open_menu(&mut self.open_menu, OutlinerOpenMenu::Value { path }, options, below, reply);
                reply.redraw = true;
            }
        }
    }

    fn press_disclosure(&mut self, row: &ShownOutlinerRow, modifiers: KeyModifiers, reply: &mut RegionReply) {
        if self.snapshot.locks_arrows {
            return;
        }

        let opens = !row.expanded;

        self.state.set_open(&row.id, opens);
        if modifiers.shift {
            self.state.opening = Some(OutlinerViewOpening::Recursive { path: row.id.clone() });
            self.refresh_view(reply);

            return;
        }

        run_operator(reply, &OutlinerOperator::OpenClose { row: row.id.clone() });
        self.gesture = Some(PointerGesture::Sweep { opens, depth: row.depth });
    }

    fn double_click_row(
        &mut self,
        row: ShownOutlinerRow,
        zone: RowZone,
        (point, modifiers): (RegionPoint, KeyModifiers),
        reply: &mut RegionReply,
    ) {
        if zone == RowZone::Name
            && row.renamable
            && modifiers == KeyModifiers::default()
            && self.is_over_name(&row.id, point)
        {
            self.start_rename(&row.id, reply);
            return;
        }

        let flags =
            ActivateFlags { recursive: true, extend: Self::extends_selection(modifiers), range: modifiers.shift };

        run_operator(reply, &OutlinerOperator::Activate { row: row.id, flags });
    }

    pub fn press_secondary(&mut self, point: RegionPoint, reply: &mut RegionReply) {
        let row = match self.spot_at(point) {
            PointerSpot::Row { index, .. } => self.snapshot.rows.get(index),
            PointerSpot::BelowRows => None,
            _ => return,
        };

        if let Some(row) = row {
            run_operator(reply, &OutlinerOperator::RightClick { row: row.id.clone() });
        }

        let popup = OutlinerPopup::for_row(row);

        reply.commands.push(RegionCommand::OpenPopup {
            popup: PopupIdentity::Outliner(popup),
            anchor: PointRect::new(point.x, point.y, 0.0, 0.0),
        });
        reply.redraw = true;
    }

    pub fn release_at(&mut self, point: RegionPoint, modifiers: KeyModifiers, reply: &mut RegionReply) {
        let Some(gesture) = self.gesture.take() else { return };

        match gesture {
            PointerGesture::RowPress { index: pressed, .. } => {
                if let PointerSpot::Row { index, zone: RowZone::Icon | RowZone::Name } = self.spot_at(point)
                    && index == pressed
                    && let Some(row) = self.snapshot.rows.get(index)
                {
                    let flags = ActivateFlags {
                        recursive: false,
                        extend: Self::extends_selection(modifiers),
                        range: modifiers.shift,
                    };

                    run_operator(reply, &OutlinerOperator::Activate { row: row.id.clone(), flags });
                }
            }
            PointerGesture::RowDrag { dragged, mark, fraction_permille, .. } => {
                let over = mark.and_then(|mark| self.snapshot.rows.get(mark.index)).map(|row| row.id.clone());
                let operator =
                    OutlinerOperator::Drop { dragged, over, fraction_permille, flags: drop_flags_of(modifiers) };

                run_operator(reply, &operator);
                self.forget_drawing();
            }
            PointerGesture::Box { start, end, mode } => {
                let band = box_between(start, end);
                let rows = (0..self.snapshot.rows.len())
                    .filter(|index| {
                        let top =
                            row_region_top(*index, self.scroll_y_points, self.top_offset_points, self.header_side());

                        top + ROW_HEIGHT_POINTS > band.y && top < band.max_y()
                    })
                    .filter_map(|index| self.snapshot.rows.get(index))
                    .filter(|row| is_draggable(row))
                    .map(|row| row.id.clone())
                    .collect::<Vec<_>>();

                self.box_armed = false;
                self.forget_drawing();
                reply.redraw = true;

                match (rows.is_empty(), mode) {
                    (false, _) => run_operator(reply, &OutlinerOperator::SelectBox { mode, rows }),
                    (true, BoxSelectMode::Set) => run_operator(reply, &OutlinerOperator::DeselectAll),
                    (true, _) => {}
                }
            }
            PointerGesture::BelowPress { .. } => {
                if matches!(self.spot_at(point), PointerSpot::BelowRows) {
                    run_operator(reply, &OutlinerOperator::DeselectAll);
                }
            }
            PointerGesture::Sweep { .. } | PointerGesture::ColumnSweep { .. } => {}
        }
    }

    fn press_icon_member(
        &mut self,
        row: &ShownOutlinerRow,
        member: String,
        point: RegionPoint,
        extend: bool,
        reply: &mut RegionReply,
    ) {
        let members = row.collapsed_icons.iter().find(|icon| icon.member == member).map(|icon| icon.members.clone());

        match members {
            Some(members) if members.len() > 1 => {
                let below = PointRect::new(point.x, point.y + 8.0, ROW_HEIGHT_POINTS, 0.0);

                open_menu(&mut self.open_menu, OutlinerOpenMenu::IconMembers, members, below, reply);
            }
            _ => run_operator(reply, &OutlinerOperator::ActivateIconMember { member, extend }),
        }
    }

    pub fn rename_row_visible(&self, row: &str) -> bool {
        self.snapshot.rows.by_id(row.to_owned()).is_some_and(|shown| shown.renamable)
    }
}
