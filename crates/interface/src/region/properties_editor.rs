use crate::hit_path::menu_choice::MenuChoice;
use melyth_action_values::grease_pencil::object_rotation::RotationMode;
use melyth_action_values::operator_connection::OperatorId;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use crate::hit_path::hit_list::{HitTarget, TextEditing};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::HeaderSide;
use crate::panels::light_link_rows::is_light_link_list;
use crate::panels::matrix_rows::{MATRIX_ROTATION_MODE, rotation_mode_named};
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::texture_user_path;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::layout::header_strip::{HeaderStrip, LaidOutHeader, scrolled_by};
use crate::layout::kept_header::KeptHeader;
use crate::region::chosen_links::ChosenLinks;
use crate::region::draw_translation::{moved_event, moved_rect};
use crate::region::interface_region::InterfaceRegion;
use crate::region::live_property::LiveProperty;
use crate::region::navigation_chrome::{EditorFrames, RailPlacement};

use crate::popup::popup_identity::PopupIdentity;
use crate::region::properties_header_press::PropertiesHeaderPress;
use crate::region::properties_navigation::PropertiesNavigation;
use crate::region::properties_panel_records::{CachedTabPanels, PanelPlacementInputs};
use crate::region::properties_part_tree::PropertiesPartTree;
use crate::region::properties_path_reads::PathReads;
use crate::region::properties_rail_scroll::{rail_hidden_points, rail_scrolled_to};
use crate::tree::blast_radius::BlastRadius;
use crate::view_state::properties_subject::properties_tab_of;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

const SEARCH_KEY: &str = "f";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabReport {
    pub shown: String,
    pub chosen: Option<String>,
}

#[derive(Clone)]
pub struct PropertiesEditor {
    pub(super) navigation: Option<PropertiesNavigation>,
    pub(super) content: Arc<PropertiesContent>,
    pub(super) chosen_texture_user: Option<String>,
    pub(super) matrix_rotation_mode: RotationMode,
    pub(super) chosen_links: ChosenLinks,
    pub(super) content_stale: bool,
    pub(super) header_side: HeaderSide,
    pub(super) rail_on_right: bool,
    pub(super) rail_shown: bool,
    pub(super) hidden_tabs: HashSet<PropertiesTab>,
    pub(super) drawn_tabs: Option<Vec<PropertiesTab>>,
    pub(super) chosen_tab: Option<PropertiesTab>,
    pub(super) shown_tab: Option<PropertiesTab>,
    pub(super) panel_order: Vec<String>,
    pub(super) requested_tab: Option<PropertiesTab>,
    pub(super) regions: HashMap<PropertiesTab, InterfaceRegion>,
    pub(super) width_points: f32,
    pub(super) height_points: f32,
    pub(super) frames: EditorFrames,
    pub(super) placement: RailPlacement,
    pub(super) hovered_tab: Option<PropertiesTab>,
    pub(super) rail_scrolled_points: f32,
    pub(super) rail_hidden_points: f32,
    pub(super) header: LaidOutHeader,
    pub(super) context_row_targets: Vec<HitTarget>,
    pub(super) kept_header: KeptHeader,
    pub(super) header_item_builds: u64,
    pub(super) header_strip: HeaderStrip,
    pub(super) hovered_header: Option<String>,
    pub(super) search_query: String,
    pub(super) pinned_part: Option<u64>,
    pub(super) search_editing: Option<TextEditing>,
    pub(super) query_before_editing: String,
    pub(super) unmatched_tabs: Vec<PropertiesTab>,
    pub(super) rail_dragging: bool,
    pub(super) content_grabbed: bool,
    pub(super) pointer_over_content: bool,
    pub(super) theme: DrawnTheme,
    pub(super) part_tree: PropertiesPartTree,
    pub(super) path_reads: PathReads,
    pub(super) placed_with: Option<PanelPlacementInputs>,
    pub(super) placed_layout_revision: Option<u64>,
    pub(super) recorded_tabs: HashMap<PropertiesTab, CachedTabPanels>,
    pub(super) pending_changes: Vec<FieldKey>,
    pub(super) painted_values: HashMap<String, ShownValue>,
    pub(super) preference_rows: HashMap<String, LiveProperty>,
    pub(super) last_placement_radius: BlastRadius,
    pub(super) values_read_through: Option<u64>,
    pub(super) header_stale: bool,
    pub(super) tab_chrome_stale: bool,
    pub(super) composed: Option<DrawList>,
    pub(super) elements: Vec<HitTarget>,
    pub(super) painted: bool,
    pub(super) shown_unreported: bool,
    pub(super) choice_unreported: bool,
}

impl PropertiesEditor {
    pub fn new(width_points: f32, height_points: f32) -> Self {
        Self {
            navigation: None,
            content: Arc::default(),
            chosen_texture_user: None,
            matrix_rotation_mode: RotationMode::default(),
            chosen_links: ChosenLinks::default(),
            content_stale: false,
            header_side: HeaderSide::Top,
            rail_on_right: false,
            rail_shown: true,
            hidden_tabs: HashSet::new(),
            drawn_tabs: None,
            chosen_tab: None,
            shown_tab: None,
            panel_order: Vec::new(),
            requested_tab: None,
            regions: HashMap::new(),
            width_points,
            height_points,
            frames: EditorFrames::of(None, HeaderSide::Top, width_points, height_points),
            placement: RailPlacement::default(),
            hovered_tab: None,
            rail_scrolled_points: 0.0,
            rail_hidden_points: 0.0,
            header: LaidOutHeader::default(),
            context_row_targets: Vec::new(),
            kept_header: KeptHeader::default(),
            header_item_builds: 0,
            header_strip: HeaderStrip::default(),
            hovered_header: None,
            search_query: String::new(),
            pinned_part: None,
            search_editing: None,
            query_before_editing: String::new(),
            unmatched_tabs: Vec::new(),
            rail_dragging: false,
            content_grabbed: false,
            pointer_over_content: false,
            theme: default_theme(),
            part_tree: PropertiesPartTree::new(),
            path_reads: PathReads::default(),
            placed_with: None,
            placed_layout_revision: None,
            recorded_tabs: HashMap::new(),
            pending_changes: Vec::new(),
            painted_values: HashMap::new(),
            preference_rows: HashMap::new(),
            last_placement_radius: BlastRadius::default(),
            values_read_through: None,
            header_stale: true,
            tab_chrome_stale: true,
            composed: None,
            elements: Vec::new(),
            painted: false,
            shown_unreported: false,
            choice_unreported: false,
        }
    }

    pub fn navigation(&self) -> Option<&PropertiesNavigation> {
        self.navigation.as_ref()
    }

    pub fn chosen_tab(&self) -> &str {
        self.chosen_tab.map_or("", PropertiesTab::id)
    }

    pub fn chosen_properties_tab(&self) -> Option<PropertiesTab> {
        self.chosen_tab
    }

    pub fn shown_properties_tab(&self) -> Option<PropertiesTab> {
        self.shown_tab
    }

    pub fn panel_order(&self) -> &[String] {
        let shown = self.shown_region().map_or(&[] as &[String], InterfaceRegion::panel_order);

        if shown.is_empty() { &self.panel_order } else { shown }
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panel_order = order;

        let order_for_regions = self.panel_order.clone();

        for region in self.regions.values_mut() {
            region.restore_panel_order(order_for_regions.clone());
        }

        self.forget_composition();
    }

    pub fn shown_tab(&self) -> &str {
        self.shown_tab.map_or("", PropertiesTab::id)
    }

    pub fn set_navigation(&mut self, navigation: Option<PropertiesNavigation>) -> bool {
        if navigation == self.navigation {
            return false;
        }

        self.navigation = navigation;
        self.place_frames();
        self.refresh_search_matches();

        if let Some(shown) = self.shown_tab {
            self.ensure_region(shown);
        }
        if let Some(hovered) = self.hovered_tab
            && self.navigation.as_ref().is_none_or(|navigation| navigation.tab_of(hovered).is_none())
        {
            self.hovered_tab = None;
        }

        true
    }

    pub fn content(&self) -> &PropertiesContent {
        &self.content
    }

    pub fn set_content(&mut self, mut content: PropertiesContent) -> bool {
        self.chosen_links.mark_active(&mut content);
        if content == *self.content {
            return false;
        }

        self.content = Arc::new(content);
        if let Some(region) = self.shown_tab.and_then(|shown| self.regions.get_mut(&shown))
            && region.adopt_shared_content(&self.content)
        {
            self.forget_composition();
        }

        self.apply_search();

        true
    }

    pub fn chosen_texture_user(&self) -> Option<&str> {
        self.chosen_texture_user.as_deref()
    }

    pub fn matrix_rotation_mode(&self) -> RotationMode {
        self.matrix_rotation_mode
    }

    pub fn take_content_stale(&mut self) -> bool {
        std::mem::take(&mut self.content_stale)
    }

    pub fn limit_drawn_tabs(&mut self, tabs: &[&str]) {
        let drawn: Vec<PropertiesTab> = tabs.iter().filter_map(|tab| properties_tab_of(tab)).collect();

        self.regions.retain(|tab, _| drawn.contains(tab));
        self.recorded_tabs.retain(|tab, _| drawn.contains(tab));
        self.drawn_tabs = Some(drawn);
        self.forget_composition();
    }

    pub fn request_tab(&mut self, tab: &str) -> bool {
        let Some(tab) = properties_tab_of(tab) else { return false };

        if self.requested_tab == Some(tab) {
            return false;
        }

        self.requested_tab = Some(tab);
        self.chosen_tab = Some(tab);

        true
    }

    pub fn show_tab(&mut self, tab: &str) -> bool {
        properties_tab_of(tab).is_some_and(|tab| self.show_properties_tab(tab))
    }

    pub fn show_properties_tab(&mut self, tab: PropertiesTab) -> bool {
        if self.shown_tab == Some(tab) {
            return false;
        }

        self.shown_tab = Some(tab);
        self.content_grabbed = false;
        self.ensure_region(tab);
        self.apply_region_search();
        self.shown_unreported = true;
        self.forget_tab_composition();

        true
    }

    pub fn choose_tab(&mut self, tab: PropertiesTab) -> bool {
        self.chosen_tab = Some(tab);
        self.choice_unreported = true;

        self.show_properties_tab(tab)
    }

    pub fn take_report(&mut self) -> Option<TabReport> {
        if !self.shown_unreported && !self.choice_unreported {
            return None;
        }

        let chosen = self.choice_unreported.then(|| self.chosen_tab().to_owned());

        self.shown_unreported = false;
        self.choice_unreported = false;

        Some(TabReport { shown: self.shown_tab().to_owned(), chosen })
    }

    pub fn content_frame(&self) -> PointRect {
        self.frames.content
    }

    pub fn active_panels_mut(&mut self) -> Option<&mut InterfaceRegion> {
        let content = self.frames.content;
        let region = self.regions.get_mut(&self.shown_tab?)?;

        fit_region_to(region, content);

        Some(region)
    }

    pub(super) fn shown_region(&self) -> Option<&InterfaceRegion> {
        self.regions.get(&self.shown_tab?)
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted || self.shown_region().is_some_and(InterfaceRegion::needs_paint)
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        if !self.pointer_over_content {
            return None;
        }

        self.shown_region()?.hovered_tooltip()
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.resize(*width_points, *height_points);

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerMoved { point, .. } => self.move_pointer(*point, event),
            RegionEvent::PointerPressed { point, button, .. } => self.press_pointer(*point, *button, event),
            RegionEvent::PointerReleased { .. } => self.release_pointer(event),
            RegionEvent::PointerLeft => self.leave_editor(),
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } if self.frames.header.contains(*point) => {
                let by_points =
                    if delta_x_points.abs() > delta_y_points.abs() { -*delta_x_points } else { -*delta_y_points };

                self.scroll_header(by_points)
            }
            RegionEvent::Scrolled { point, delta_y_points, .. } if self.frames.rail.contains(*point) => {
                self.scroll_rail(-*delta_y_points)
            }
            RegionEvent::Scrolled { point, .. } if !self.frames.content.contains(*point) => RegionReply::default(),
            RegionEvent::KeyPressed { key, modifiers } if self.search_editing.is_some() => {
                self.edit_search_key(key, *modifiers)
            }
            RegionEvent::TextTyped { text } if self.search_editing.is_some() => self.type_search_text(text),
            RegionEvent::KeyPressed { key, modifiers } if key == SEARCH_KEY && modifiers.command => {
                self.start_search_editing()
            }
            RegionEvent::KeyPressed { key, modifiers } if key == SEARCH_KEY && modifiers.option => {
                self.set_search_query(String::new())
            }
            RegionEvent::KeyPressed { key, modifiers } if key == "tab" && modifiers.control => {
                self.cycle_tab(if modifiers.shift { -1 } else { 1 })
            }
            RegionEvent::MenuChosen {
                choice:
                    MenuChoice::Region(
                        operation @ (PressedOperation::UnsetProperty { .. }
                        | PressedOperation::CopyDataPath { .. }
                        | PressedOperation::PropertyAnimation { .. }
                        | PressedOperation::Operator {
                            operator: OperatorId::SCREEN_DRIVERS_EDITOR_SHOW,
                            ..
                        }
                        | PressedOperation::PropertyManual { .. }),
                    ),
                ..
            } => RegionReply {
                redraw: true,
                commands: vec![RegionCommand::RunOperator { operation: operation.clone() }],
                ..RegionReply::default()
            },
            _ => self.forward_to_content(event),
        }
    }

    fn cycle_tab(&mut self, step: i32) -> RegionReply {
        let neighbour = self
            .navigation
            .as_ref()
            .zip(self.shown_tab)
            .and_then(|(navigation, shown)| navigation.find_neighbour_of(shown, step))
            .map(|tab| tab.tab);
        let Some(neighbour) = neighbour else { return RegionReply::default() };

        let switched = self.choose_tab(neighbour);

        RegionReply { redraw: switched, ..RegionReply::default() }
    }

    fn move_pointer(&mut self, point: RegionPoint, event: &RegionEvent) -> RegionReply {
        if self.content_grabbed {
            return self.forward_to_content(event);
        }

        let mut reply = RegionReply::default();
        let over_tab = self.tab_at(point);
        let over_header = self.header_control_at(point);

        if over_header.as_deref() != self.hovered_header.as_deref() {
            self.hovered_header = over_header.clone();
            self.forget_composition();
            reply.redraw = true;
        }
        if self.header_press_at(point) == Some(PropertiesHeaderPress::Search) {
            reply.cursor = CursorShape::Text;
        }

        if self.rail_dragging
            && let Some(tab) = over_tab
            && Some(tab) != self.shown_tab
        {
            reply.redraw |= self.choose_tab(tab);
        }
        if over_tab != self.hovered_tab {
            self.hovered_tab = over_tab;
            self.forget_composition();
            reply.redraw = true;
        }

        let in_content = self.frames.content.contains(point);

        if in_content {
            let answered = self.forward_to_content(event);

            reply.redraw |= answered.redraw;
            reply.cursor = answered.cursor;
            reply.hides_cursor |= answered.hides_cursor;
            reply.tooltip = answered.tooltip;
            reply.commands = answered.commands;
        } else if self.pointer_over_content {
            reply.redraw |= self.forward_to_content(&RegionEvent::PointerLeft).redraw;
        }

        self.pointer_over_content = in_content;
        if let Some(hovered) = self.hovered_tab {
            reply.tooltip =
                self.navigation.as_ref().and_then(|navigation| navigation.tab_of(hovered)).map(|tab| tab.title.clone());
        }

        reply
    }

    fn press_pointer(&mut self, point: RegionPoint, button: LogicalPointerButton, event: &RegionEvent) -> RegionReply {
        let pressed_header = self.header_press_at(point);
        let mut ended = RegionReply::default();

        if self.search_editing.is_some() && pressed_header != Some(PropertiesHeaderPress::Search) {
            ended = self.finish_search_editing(true);
        }
        if button == LogicalPointerButton::Primary
            && let Some(press) = pressed_header
        {
            return self.press_header(press);
        }
        if self.frames.header.contains(point) {
            return ended;
        }
        if self.frames.rail.contains(point) {
            if button != LogicalPointerButton::Primary {
                return RegionReply::default();
            }

            self.rail_dragging = true;

            let switched = self.tab_at(point).is_some_and(|tab| Some(tab) != self.shown_tab && self.choose_tab(tab));

            return RegionReply { redraw: switched, ..RegionReply::default() };
        }

        if !self.frames.content.contains(point) {
            return RegionReply::default();
        }
        if button == LogicalPointerButton::Secondary
            && let Some(command) = self.field_menu_command(point)
        {
            return RegionReply { redraw: true, commands: vec![command], ..RegionReply::default() };
        }

        self.content_grabbed = true;

        self.forward_to_content(event)
    }

    fn field_menu_command(&self, point: RegionPoint) -> Option<RegionCommand> {
        let over = self.elements().into_iter().rev().find(|target| target.rect.contains(point))?;
        let path = over.hovered_control_facts().property_path.filter(|path| !path.is_empty())?;

        if !over.enabled {
            return None;
        }

        Some(RegionCommand::OpenPopup {
            popup: PopupIdentity::PropertyField { path },
            anchor: PointRect::new(point.x, point.y, 0.0, 0.0),
        })
    }

    fn release_pointer(&mut self, event: &RegionEvent) -> RegionReply {
        self.rail_dragging = false;
        if !self.content_grabbed {
            return RegionReply::default();
        }

        self.content_grabbed = false;

        self.forward_to_content(event)
    }

    fn leave_editor(&mut self) -> RegionReply {
        let mut reply = RegionReply::default();

        if self.hovered_tab.take().is_some() | self.hovered_header.take().is_some() {
            self.forget_composition();
            reply.redraw = true;
        }
        if self.pointer_over_content {
            self.pointer_over_content = false;
            reply.redraw |= self.forward_to_content(&RegionEvent::PointerLeft).redraw;
        }

        reply
    }

    fn forward_to_content(&mut self, event: &RegionEvent) -> RegionReply {
        let content = self.frames.content;
        let origin = RegionPoint { x: content.x, y: content.y };
        let Some(region) = self.shown_tab.and_then(|shown| self.regions.get_mut(&shown)) else {
            return RegionReply::default();
        };

        fit_region_to(region, content);

        let mut reply = region.respond(&moved_event(event, RegionPoint { x: -origin.x, y: -origin.y }));
        let mut chosen_user = None;
        let mut chosen_mode = None;
        let mut chosen_link = None;

        reply.commands.retain(|command| match command {
            RegionCommand::SetProperty { field: path, value: ShownValue::Choice(user), .. }
                if path == texture_user_path() =>
            {
                chosen_user = Some(user.clone());

                false
            }
            RegionCommand::SetProperty { field: path, value: ShownValue::Choice(mode), .. }
                if path == MATRIX_ROTATION_MODE =>
            {
                chosen_mode = rotation_mode_named(mode);

                false
            }
            RegionCommand::RunOperator { operation: PressedOperation::ListRow(row) }
                if is_light_link_list(&row.list) =>
            {
                chosen_link = Some(row.clone());

                false
            }
            _ => true,
        });
        if let Some(user) = chosen_user {
            self.chosen_texture_user = Some(user);
            self.content_stale = true;
            reply.redraw = true;
        }
        if let Some(mode) = chosen_mode {
            self.matrix_rotation_mode = mode;
            self.content_stale = true;
            reply.redraw = true;
        }

        if let Some(row) = chosen_link {
            self.chosen_links.choose(&self.content, &row);
            self.content_stale = true;
            reply.redraw = true;
        }

        for command in &mut reply.commands {
            if let RegionCommand::OpenMenu { below, .. }
            | RegionCommand::OpenRecordedMenu { below, .. }
            | RegionCommand::OpenOperationMenu { below, .. }
            | RegionCommand::OpenButtonContextMenu { below, .. }
            | RegionCommand::OpenHostedPopover { below, .. }
            | RegionCommand::OpenIconGrid { below, .. }
            | RegionCommand::OpenColourPicker { below, .. } = command
            {
                *below = moved_rect(*below, origin);
            }
        }

        reply
    }

    fn tab_at(&self, point: RegionPoint) -> Option<PropertiesTab> {
        if !self.frames.rail.contains(point) {
            return None;
        }

        let slot = self.placement.slots.iter().position(|slot| slot.rect.contains(point))?;

        self.navigation.as_ref()?.tabs().nth(slot).map(|tab| tab.tab)
    }

    fn resize(&mut self, width_points: f32, height_points: f32) {
        self.width_points = width_points;
        self.height_points = height_points;
        self.place_frames();
    }

    pub(super) fn place_frames(&mut self) {
        self.frames =
            EditorFrames::of(self.navigation.as_ref(), self.header_side, self.width_points, self.height_points);

        let rail = self.frames.rail;
        let laid_out = self
            .navigation
            .as_ref()
            .map(|navigation| RailPlacement::of(navigation, rail, self.theme.widget_unit_points))
            .unwrap_or_default();

        self.rail_hidden_points = rail_hidden_points(&laid_out, rail);
        self.rail_scrolled_points = self.rail_scrolled_points.min(self.rail_hidden_points);
        self.placement = rail_scrolled_to(&laid_out, self.rail_scrolled_points);
        self.forget_composition();
    }

    fn scroll_rail(&mut self, by_points: f32) -> RegionReply {
        let wanted = scrolled_by(self.rail_scrolled_points, by_points, self.rail_hidden_points);

        if (wanted - self.rail_scrolled_points).abs() < 0.01 {
            return RegionReply::default();
        }

        self.rail_scrolled_points = wanted;
        self.place_frames();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn ensure_region(&mut self, tab: PropertiesTab) {
        let drawn = self.navigation.is_none() || self.drawn_tabs.as_ref().is_none_or(|tabs| tabs.contains(&tab));
        if !drawn {
            return;
        }
        if let Some(region) = self.regions.get_mut(&tab) {
            region.adopt_shared_content(&self.content);

            return;
        }

        let mut region = InterfaceRegion::new_for_tab(
            self.frames.content.width,
            self.frames.content.height,
            tab.id(),
            &self.content,
            &self.search_query,
        );

        region.restore_panel_order(self.panel_order.clone());
        self.regions.insert(tab, region);
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        for region in self.regions.values_mut() {
            region.forget_painting();
        }

        self.placed_with = None;
        self.recorded_tabs.clear();
        self.forget_composition();
    }

    pub(super) fn forget_composition(&mut self) {
        self.header_stale = true;
        self.forget_tab_composition();
    }

    fn forget_tab_composition(&mut self) {
        self.tab_chrome_stale = true;
        self.composed = None;
        self.painted = false;
    }
}

pub(super) fn fit_region_to(region: &mut InterfaceRegion, content: PointRect) {
    if region.size_points() != (content.width, content.height) {
        region.resize(content.width, content.height);
    }
}
