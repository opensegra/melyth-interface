use crate::layout::header_side::{HeaderSide, in_strip_rows};
use crate::outliner::outliner_geometry::header_bar_rect;
use crate::outliner::outliner_open_menu::OutlinerOpenMenu;
use melyth_interface_draw::layout_tree::ChoiceOption;
use std::collections::BTreeMap;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitList, TextEditing};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::outliner::outliner_area_request::OutlinerAreaRequest;
use crate::outliner::outliner_context_menu::EDIT_DATA_BLOCKS_MENU;
use crate::outliner::outliner_geometry::{
    HeaderControl, PointerQuery, PointerSpot, ROW_HEIGHT_POINTS, content_height_points, locate_pointer, popover_rect,
    rows_height_points, top_offset_points,
};

const DEFAULT_PIXELS_PER_POINT: f32 = 2.0;
use crate::hit_path::hit_list::WidgetStates;
use crate::layout::default_theme::default_theme;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::outliner::outliner_header_layout::OutlinerHeaderLook;
use crate::outliner::outliner_layout::{
    DropMark, HierarchySpan, OutlinerOverlays, hierarchy_spans_of, lay_out_outliner,
};
use crate::outliner::outliner_operator::{BoxSelectMode, OutlinerColumn, OutlinerOperator};
use crate::outliner::outliner_part_tree::{adopt_outliner_changes, adopt_outliner_sections};
use crate::outliner::outliner_row_value::TypedValueKind;
use crate::outliner::outliner_snapshot::OutlinerSnapshot;
use crate::outliner::outliner_view_state::{OutlinerViewOpening, OutlinerViewState};
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::DrawnSection;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_action_values::data_keys::key_field::FieldKey;
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum TextEntry {
    Search(TextEditing),
    Rename { row: String, editing: TextEditing },
    Value { path: String, kind: TypedValueKind, editing: TextEditing },
}

#[derive(Clone, Debug, PartialEq)]
pub enum PointerGesture {
    RowPress { index: usize, start: RegionPoint },
    RowDrag { dragged: String, point: RegionPoint, mark: Option<DropMark>, fraction_permille: u16 },
    BelowPress { start: RegionPoint },
    Box { start: RegionPoint, end: RegionPoint, mode: BoxSelectMode },
    Sweep { opens: bool, depth: u32 },
    ColumnSweep { column: OutlinerColumn, restricted: bool },
}

#[derive(Clone)]
pub struct OutlinerRegion {
    pub snapshot: OutlinerSnapshot,
    pub state: OutlinerViewState,
    pub view: RegionView,
    pub scroll_y_points: f32,
    pub top_offset_points: f32,
    pub hovered_row: Option<usize>,
    pub hovered_header: Option<HeaderControl>,
    pub hovered_entry: Option<usize>,
    pub hovered_tooltip: Option<String>,
    pub gesture: Option<PointerGesture>,
    pub text_entry: Option<TextEntry>,
    pub popover_open: bool,
    pub popover_scroll_points: f32,
    pub box_armed: bool,
    pub pressed_row: Option<String>,
    pub open_menu: Option<OutlinerOpenMenu>,
    pending_scroll: Option<String>,
    hierarchy_spans: Vec<HierarchySpan>,
    name_ends: Vec<(String, f32)>,
    kept_header: KeptHeader,
    header_strip: HeaderStrip,
    shows_menus: bool,
    header_side: HeaderSide,
    part_tree: SectionedPartTree,
    pending_changes: Vec<FieldKey>,
    last_sections: Vec<DrawnSection>,
    rows_tree: crate::tree::placed_tree::PlacedTree,
    laid_out: Option<LaidOutRegion>,
    spare_hits: Option<HitList>,
    painted: bool,
}

impl Default for OutlinerRegion {
    fn default() -> Self {
        Self::new()
    }
}

pub fn open_menu(
    open: &mut Option<OutlinerOpenMenu>,
    menu: OutlinerOpenMenu,
    options: Vec<ChoiceOption>,
    below: PointRect,
    reply: &mut RegionReply,
) {
    reply.commands.push(RegionCommand::OpenMenu { control_id: menu.control_id(), options, below });
    *open = Some(menu);
}

pub fn run_operator(reply: &mut RegionReply, operator: &OutlinerOperator) {
    reply.commands.push(RegionCommand::RunOperator { operation: operator.clone().into() });
    reply.redraw = true;
}

impl OutlinerRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.rows_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_strip.tree()]
    }

    pub fn new() -> Self {
        Self::showing(OutlinerViewState::default())
    }

    pub fn with_display(display: &str) -> Self {
        Self::showing(OutlinerViewState::showing(display))
    }

    pub fn with_view_state(state: OutlinerViewState) -> Self {
        Self::showing(state)
    }

    fn showing(state: OutlinerViewState) -> Self {
        Self {
            snapshot: OutlinerSnapshot::default(),
            state,
            view: RegionView::default(),
            scroll_y_points: 0.0,
            top_offset_points: top_offset_points(DEFAULT_PIXELS_PER_POINT),
            hovered_row: None,
            hovered_header: None,
            hovered_entry: None,
            hovered_tooltip: None,
            gesture: None,
            text_entry: None,
            popover_open: false,
            popover_scroll_points: 0.0,
            box_armed: false,
            pressed_row: None,
            open_menu: None,
            pending_scroll: None,
            hierarchy_spans: Vec::new(),
            name_ends: Vec::new(),
            kept_header: KeptHeader::default(),
            header_strip: HeaderStrip::default(),
            shows_menus: true,
            header_side: HeaderSide::Top,
            part_tree: SectionedPartTree::new(TreePartId::OUTLINER),
            pending_changes: Vec::new(),
            last_sections: Vec::new(),
            rows_tree: crate::tree::placed_tree::PlacedTree::default(),
            laid_out: None,
            spare_hits: None,
            painted: false,
        }
    }

    pub fn snapshot(&self) -> &OutlinerSnapshot {
        &self.snapshot
    }

    pub fn view_state(&self) -> &OutlinerViewState {
        &self.state
    }

    pub fn opened_rows(&self) -> &BTreeMap<String, bool> {
        &self.state.open_state
    }

    pub fn set_shows_melyth_tools(&mut self, shows: bool) -> bool {
        let changed = self.state.shows_melyth_tools != shows;

        self.state.shows_melyth_tools = shows;

        changed
    }

    pub fn scroll_y_points(&self) -> f32 {
        self.scroll_y_points
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.hovered_tooltip.as_deref()
    }

    pub fn adopt_area_request(&mut self, request: &OutlinerAreaRequest) -> RegionReply {
        let mut reply = RegionReply::default();

        match request {
            OutlinerAreaRequest::StartRename { row } => self.start_rename(row, &mut reply),
            OutlinerAreaRequest::Open(opening) => self.open_rows(opening.clone(), &mut reply),
            OutlinerAreaRequest::Reveal { changes, scroll_to } => {
                for change in changes {
                    match change.open {
                        Some(open) => self.state.set_open(&change.path, open),
                        None => {
                            self.state.open_state.remove(&change.path);
                            self.state.unsaved_open_changes.push(change.clone());
                        }
                    }
                }

                self.pending_scroll.clone_from(scroll_to);
                self.refresh_view(&mut reply);
            }
            OutlinerAreaRequest::FocusSearch => self.start_search(&mut reply),
            OutlinerAreaRequest::ClearSearch => self.set_search_text(String::new(), &mut reply),
        }

        reply
    }

    pub fn open_rows(&mut self, opening: OutlinerViewOpening, reply: &mut RegionReply) {
        self.state.opening = Some(opening);
        self.refresh_view(reply);
    }

    pub fn note_changed_keys(&mut self, changed: &[FieldKey]) {
        self.pending_changes.extend_from_slice(changed);
    }

    pub fn adopt(&mut self, snapshot: OutlinerSnapshot) {
        self.state.opening = None;
        self.state.unsaved_open_changes.clear();
        for change in &snapshot.open_changes {
            match change.open {
                Some(open) => self.state.open_state.insert(change.path.clone(), open),
                None => self.state.open_state.remove(&change.path),
            };
        }

        if snapshot == self.snapshot {
            return;
        }

        if snapshot.rows.len() != self.snapshot.rows.len()
            || snapshot.rows.iter().zip(&self.snapshot.rows).any(|(new, old)| {
                new.depth != old.depth
                    || new.expanded != old.expanded
                    || new.has_children != old.has_children
                    || new.kind != old.kind
            })
        {
            self.hierarchy_spans = hierarchy_spans_of(&snapshot.rows);
        }

        let scroll_to = snapshot.scroll_to.clone().or_else(|| self.pending_scroll.take());
        let keeps_hits = hits_stay_valid(&self.snapshot, &snapshot);

        self.snapshot = snapshot;
        match &self.text_entry {
            Some(TextEntry::Rename { row, .. }) if !self.snapshot.rows.contains_id(row.clone()) => {
                self.text_entry = None;
            }
            Some(TextEntry::Value { path, .. })
                if !self.snapshot.rows.iter().any(|shown| {
                    shown.value.as_ref().and_then(|shown_value| shown_value.property_path()) == Some(path.as_str())
                }) =>
            {
                self.text_entry = None;
            }
            _ => {}
        }

        self.hovered_row = self.hovered_row.filter(|index| *index < self.snapshot.rows.len());
        if let Some(path) = scroll_to {
            self.scroll_row_into_view(&path);
        }
        if keeps_hits {
            self.forget_drawing();
        } else {
            self.forget_layout();
        }

        self.clamp_scroll();
    }

    pub fn header_rect(&self, control: HeaderControl) -> Option<PointRect> {
        let laid = self.laid_out.as_ref()?;

        laid.hits
            .targets
            .iter()
            .find(|target| self.in_header_bar(target.rect) && target.control_id == control.control_id())
            .map(|target| target.rect)
    }

    pub fn header_control_at(&self, point: RegionPoint) -> Option<HeaderControl> {
        let laid = self.laid_out.as_ref()?;

        laid.hits
            .targets
            .iter()
            .filter(|target| self.in_header_bar(target.rect))
            .find(|target| target.rect.contains(point))
            .and_then(|target| header_control_of(&target.action))
    }

    pub fn popover(&self) -> Option<PointRect> {
        let filter = self.header_rect(HeaderControl::FilterPopover).filter(|_| self.popover_open)?;

        let view = (self.view.width_points, self.view.height_points);

        Some(popover_rect(filter, self.snapshot.filter_entries.len(), view, self.header_side))
    }

    pub fn spot_at(&self, point: RegionPoint) -> PointerSpot {
        let query = PointerQuery {
            snapshot: &self.snapshot,
            width_points: self.view.width_points,
            height_points: self.view.height_points,
            scroll_y_points: self.scroll_y_points,
            top_offset_points: self.top_offset_points,
            header_side: self.header_side,
            header: self.header_control_at(point),
            popover: self.popover(),
            popover_scroll_points: self.popover_scroll_points,
        };

        locate_pointer(&query, point)
    }

    pub fn is_over_name(&self, row: &str, point: RegionPoint) -> bool {
        self.name_ends.iter().any(|(named, name_end)| named == row && point.x < *name_end)
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        let top_offset = top_offset_points(atlas.pixels_per_point());

        if top_offset != self.top_offset_points {
            self.top_offset_points = top_offset;
            self.forget_layout();
        }

        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.clamp_scroll();
            self.forget_layout();
        }

        if self.laid_out.is_none() {
            let shown_view = RegionView { scroll_y_points: self.scroll_y_points, ..self.view };
            let (search_editing, rename, value_edit) = match &self.text_entry {
                Some(TextEntry::Search(editing)) => (Some(editing), None, None),
                Some(TextEntry::Rename { row, editing }) => (None, Some((row.as_str(), editing)), None),
                Some(TextEntry::Value { path, editing, .. }) => (None, None, Some((path.as_str(), editing))),
                None => (None, None, None),
            };
            let (drop_mark, box_rect) = match &self.gesture {
                Some(PointerGesture::RowDrag { mark, .. }) => (*mark, None),
                Some(PointerGesture::Box { start, end, .. }) => (None, Some(box_between(*start, *end))),
                _ => (None, None),
            };
            let overlays = OutlinerOverlays {
                hovered_row: self.hovered_row,
                header: OutlinerHeaderLook {
                    hovered: self.hovered_header,
                    search_text: &self.state.search_text,
                    search_editing,
                    popover_open: self.popover_open,
                    popover_scroll_points: self.popover_scroll_points,
                    hovered_entry: self.hovered_entry,
                    header_scrolled_points: self.header_strip.offset_points(),
                    shows_menus: self.shows_menus,
                    header_side: self.header_side,
                },
                rename,
                value_edit,
                drop_mark,
                box_rect,
                hierarchy_spans: &self.hierarchy_spans,
            };

            let reused_hits = if self.pending_changes.is_empty() {
                self.spare_hits.take()
            } else {
                self.spare_hits = None;

                None
            };
            let has_reused_hits = reused_hits.is_some();
            let mut laid =
                lay_out_outliner(&self.snapshot, shown_view, &overlays, atlas, reused_hits, &mut self.kept_header);

            if has_reused_hits {
                for section in &mut laid.sections {
                    if let Some(previous) = self.last_sections.iter().find(|held| held.region == section.region) {
                        section.hits = previous.hits.clone();
                    }
                }
            } else {
                self.last_sections = laid.sections.clone();
            }

            let targets: Vec<_> = laid.region.hits.targets.iter().cloned().collect();
            let rows_tree = if has_reused_hits {
                std::mem::take(&mut self.rows_tree)
            } else {
                crate::tree::placed_tree::PlacedTree::of_placed(&laid.region.draw.items, &targets, &laid.rows)
            };
            let widgets = self.header_strip.tree().widget_reads().chain(rows_tree.widget_reads());
            let reads = crate::tree::sectioned_part_tree::SectionReads::of(widgets, &|region: RegionType| {
                self.reads_of(region)
            });

            let changed = std::mem::take(&mut self.pending_changes);
            let no_values = HashMap::new();
            let theme = default_theme();
            let states = WidgetStates::default();
            let mut context = LeafPaintContext {
                values: &no_values,
                states: &states,
                theme: &theme,
                atlas,
                property_split: false,
                zoom: 1.0,
            };
            let patched = adopt_outliner_changes(
                &mut self.part_tree,
                &changed,
                &laid.region,
                &laid.sections,
                &reads,
                &mut context,
            );

            if patched.is_none() {
                adopt_outliner_sections(&mut self.part_tree, &laid.region, &laid.sections, &reads);
            }

            self.rows_tree = rows_tree;
            self.name_ends = std::mem::take(&mut laid.name_ends);

            self.laid_out = Some(laid.region);
            self.header_strip.adopt_room(laid.header_hidden_points);
        }

        self.laid_out.get_or_insert_with(LaidOutRegion::default)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = RegionReply::default();

        match event {
            RegionEvent::PointerMoved { point, modifiers } => self.move_pointer(*point, *modifiers, &mut reply),
            RegionEvent::PointerLeft => self.leave(&mut reply),
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks } => {
                self.press_at(*point, *modifiers, *clicks, &mut reply)
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } => {
                self.press_secondary(*point, &mut reply)
            }
            RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers } => {
                self.release_at(*point, *modifiers, &mut reply)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
                if in_strip_rows(self.header_bar(), *point) =>
            {
                self.scroll_header(*delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::Scrolled { point, delta_y_points, .. } => self.scroll_by(*point, *delta_y_points, &mut reply),
            RegionEvent::KeyPressed { key, modifiers } => self.press_key(key, *modifiers, &mut reply),
            RegionEvent::TextTyped { text } => self.type_text(text, &mut reply),
            RegionEvent::MenuChosen { control_id, choice } => self.choose_menu(control_id, choice, &mut reply),
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.clamp_scroll();
                self.forget_layout();
                reply.redraw = true;
            }
            _ => {}
        }

        reply
    }

    pub fn leave(&mut self, reply: &mut RegionReply) {
        let changed = self.hovered_row.is_some() || self.hovered_header.is_some() || self.hovered_entry.is_some();

        self.hovered_row = None;
        self.hovered_header = None;
        self.hovered_entry = None;
        self.hovered_tooltip = None;

        if changed {
            self.forget_drawing();
            reply.redraw = true;
        }
    }

    pub fn tooltip_at(&self, point: RegionPoint) -> Option<String> {
        let laid = self.laid_out.as_ref()?;

        laid.hits.target_at(point).and_then(|target| target.tooltip.clone())
    }

    pub fn icon_member_at(&self, point: RegionPoint) -> Option<String> {
        let laid = self.laid_out.as_ref()?;
        let target = laid.hits.target_at(point)?;

        match OutlinerOperator::parse(&target.control_id)? {
            OutlinerOperator::ActivateIconMember { member, .. } => Some(member),
            _ => None,
        }
    }

    fn furthest_scroll_points(&self) -> f32 {
        let footnote_rows = usize::from(self.snapshot.footnote.is_some());
        let content = content_height_points(self.snapshot.rows.len() + footnote_rows, self.top_offset_points);

        (content - rows_height_points(self.view.height_points)).max(0.0)
    }

    pub fn clamp_scroll(&mut self) {
        let clamped = self.scroll_y_points.clamp(0.0, self.furthest_scroll_points());

        if clamped != self.scroll_y_points {
            self.scroll_y_points = clamped;
            self.forget_layout();
        }
    }

    fn scroll_row_into_view(&mut self, path: &str) {
        let Some(index) = self.snapshot.rows.position_of_name(path) else { return };

        let top = self.top_offset_points + index as f32 * ROW_HEIGHT_POINTS;
        let rows_height = rows_height_points(self.view.height_points);

        if top < self.scroll_y_points {
            self.scroll_y_points = top - self.top_offset_points;
        } else if top + ROW_HEIGHT_POINTS > self.scroll_y_points + rows_height {
            self.scroll_y_points = top + ROW_HEIGHT_POINTS - rows_height;
        }
    }

    pub fn scroll_page(&mut self, pages: f32, reply: &mut RegionReply) {
        let page = rows_height_points(self.view.height_points);
        let scrolled = (self.scroll_y_points + pages * page).clamp(0.0, self.furthest_scroll_points());

        if scrolled != self.scroll_y_points {
            self.scroll_y_points = scrolled;
            self.hovered_row = None;
            self.forget_layout();
            reply.redraw = true;
        }
    }

    fn scroll_header(&mut self, delta_x_points: f32, delta_y_points: f32, reply: &mut RegionReply) {
        if !self.header_strip.scrolled(delta_x_points, delta_y_points) {
            return;
        }

        self.forget_layout();
        reply.redraw = true;
    }

    fn scroll_by(&mut self, point: RegionPoint, delta_y_points: f32, reply: &mut RegionReply) {
        if let Some(popover) = self.popover().filter(|popover| popover.contains(point)) {
            let wanted = self.snapshot.filter_entries.len() as f32 * ROW_HEIGHT_POINTS + 8.0;
            let furthest = (wanted - popover.height).max(0.0);

            self.popover_scroll_points = (self.popover_scroll_points - delta_y_points).clamp(0.0, furthest);
            self.forget_layout();
            reply.redraw = true;

            return;
        }

        let scrolled = (self.scroll_y_points - delta_y_points).clamp(0.0, self.furthest_scroll_points());
        if scrolled == self.scroll_y_points {
            return;
        }

        self.scroll_y_points = scrolled;
        self.hovered_row = None;
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn forget_painting(&mut self) {
        self.forget_layout();
    }

    pub fn header_bar(&self) -> PointRect {
        header_bar_rect(self.header_side, self.view.width_points, self.view.height_points)
    }

    fn in_header_bar(&self, rect: PointRect) -> bool {
        let bar = self.header_bar();

        rect.y >= bar.y && rect.max_y() <= bar.max_y()
    }

    pub fn header_side(&self) -> HeaderSide {
        self.header_side
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if side == self.header_side {
            return;
        }

        self.header_side = side;
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    pub fn forget_layout(&mut self) {
        self.laid_out = None;
        self.spare_hits = None;
        self.last_sections.clear();
        self.painted = false;
    }

    pub fn forget_drawing(&mut self) {
        if let Some(previous) = self.laid_out.take()
            && self.spare_hits.is_none()
        {
            self.spare_hits = Some(previous.hits);
        }

        self.painted = false;
    }

    pub fn refresh_view(&mut self, reply: &mut RegionReply) {
        run_operator(reply, &OutlinerOperator::RefreshView);
        self.forget_layout();
    }

    pub fn extends_selection(modifiers: KeyModifiers) -> bool {
        modifiers.command || modifiers.control
    }
}

fn header_control_of(action: &HitAction) -> Option<HeaderControl> {
    match action {
        HitAction::RunOperator { operation: PressedOperation::OutlinerHeader(control) } => Some(*control),
        HitAction::RunOperator { operation: PressedOperation::EditorTypeMenu } => Some(HeaderControl::EditorType),
        HitAction::RunOperator { operation: PressedOperation::Menu { menu } } if menu == EDIT_DATA_BLOCKS_MENU => {
            Some(HeaderControl::EditMenu)
        }
        HitAction::RunOperator { operation: PressedOperation::UnsetProperty { path } }
            if path == HeaderControl::Search.control_id() =>
        {
            Some(HeaderControl::SearchClear)
        }
        HitAction::RunOperator { operation: PressedOperation::CollapsedMenus { .. } } => {
            Some(HeaderControl::CollapsedMenus)
        }
        HitAction::SetProperty { field, .. } if field.path() == HeaderControl::OverrideForm.control_id() => {
            Some(HeaderControl::OverrideForm)
        }
        HitAction::SetProperty { control: PropertyControl::Text, .. } => Some(HeaderControl::Search),
        _ => None,
    }
}

fn hits_stay_valid(before: &OutlinerSnapshot, after: &OutlinerSnapshot) -> bool {
    before.columns == after.columns
        && before.locks_arrows == after.locks_arrows
        && before.header == after.header
        && before.display == after.display
        && before.filter_entries == after.filter_entries
        && before.rows.len() == after.rows.len()
        && before.rows.iter().zip(&after.rows).all(|(old, new)| {
            old.id == new.id
                && old.depth == new.depth
                && old.has_children == new.has_children
                && old.kind == new.kind
                && old.restrictions == new.restrictions
                && old.users == new.users
                && old.locked == new.locked
                && old.editing_mode.is_some() == new.editing_mode.is_some()
                && old.collapsed_icons == new.collapsed_icons
                && old.tooltip == new.tooltip
                && old.value == new.value
                && old.warning.is_some() == new.warning.is_some()
        })
}

pub fn box_between(start: RegionPoint, end: RegionPoint) -> PointRect {
    PointRect::new(start.x.min(end.x), start.y.min(end.y), (start.x - end.x).abs(), (start.y - end.y).abs())
}
