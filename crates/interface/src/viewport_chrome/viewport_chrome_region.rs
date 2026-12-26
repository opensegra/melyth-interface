use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::button_context_menu::button_context_choices;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetId};
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::OperationChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::in_strip_rows;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::tree::sectioned_part_tree::{SectionReads, SectionedPartTree};
use crate::viewport_chrome::viewport_reads::{viewport_reads_of, viewport_region_reads};
use melyth_action_values::data_keys::DataKey;
use melyth_actions::keymap::keymap_guess::GuessedSpace;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::menu_ids::TOOL_GROUP_MENU_ID;
use crate::popup::hosted_key::HostedPopoverOpening;
use crate::tree::node_id::TreePartId;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::chrome_drag::{ChromeDrag, begin_drag, continue_drag, finish_drag, hovered_axis_at};
use crate::viewport_chrome::chrome_layout::{ChromeLayout, ChromeLayoutInputs, ChromeStrips, lay_out_chrome};
use crate::viewport_chrome::chrome_panels::{
    ChromePanels, ChromeRegionsShown, SIDEBAR_REGION_NAME, SIDEBAR_REGION_WIDTH_POINTS,
};
use crate::viewport_chrome::chrome_press::ChromeWidgetStates;
use crate::viewport_chrome::header_layout::HEADER_HEIGHT_POINTS;
use crate::viewport_chrome::panel_surface::PanelSurface;
use crate::viewport_chrome::sidebar_tab::SidebarTab;
use crate::viewport_chrome::sidebar_tab_wheel::SidebarTabWheel;
use crate::viewport_chrome::tool_column_layout::RememberedMember;
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_guides_snapshot::ViewGuidesFacts;
use crate::viewport_chrome::viewport_part_tree::adopt_viewport_sections;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

mod tab_wheel_events;

const DISMISS_KEY: &str = "escape";

#[derive(Clone)]
pub struct ViewportChromeRegion {
    snapshot: ViewportChromeSnapshot,
    snapshot_generation: u64,
    layout: Option<ChromeLayout>,
    layout_is_stale: bool,
    view: RegionView,
    states: ChromeWidgetStates,
    remembered_members: Vec<(String, String)>,
    theme: DrawnTheme,
    painted: bool,
    passes_through: bool,
    panels: ChromePanels,
    captured_surface: Option<usize>,
    drag: Option<ChromeDrag>,
    strips: ChromeStrips,
    tab_wheel: SidebarTabWheel,
    pub(crate) part_tree: SectionedPartTree,
}

impl Default for ViewportChromeRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl ViewportChromeRegion {
    pub fn panel_trees(&self) -> Vec<&crate::tree::kept_region::KeptRegion> {
        vec![
            self.panels.sidebar.kept_region(),
            self.panels.last_operation.kept_region(),
            self.panels.tool_fields.kept_region(),
        ]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.strips.header.tree(), self.strips.tool.tree(), self.strips.tool_settings.tree()]
    }

    pub fn new() -> Self {
        Self {
            snapshot: ViewportChromeSnapshot::default(),
            snapshot_generation: 0,
            layout: None,
            layout_is_stale: false,
            view: RegionView::default(),
            states: ChromeWidgetStates::default(),
            remembered_members: Vec::new(),
            theme: default_theme(),
            painted: false,
            passes_through: false,
            panels: ChromePanels::default(),
            captured_surface: None,
            drag: None,
            strips: ChromeStrips::default(),
            tab_wheel: SidebarTabWheel::default(),
            part_tree: SectionedPartTree::new(TreePartId::VIEWPORT),
        }
    }

    pub fn panel_order(&self) -> &[String] {
        self.panels.sidebar.panel_order()
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panels.sidebar.restore_panel_order(order);
        self.forget_layout();
    }

    pub fn sidebar_shown(&self) -> bool {
        self.panels.sidebar_shown()
    }

    pub fn sidebar_tab(&self) -> SidebarTab {
        self.panels.sidebar_tab
    }

    pub fn shown_sidebar_tabs(&self) -> Vec<SidebarTab> {
        self.panels.shown_tabs()
    }

    pub fn show_gltf_variants(&mut self, shows: bool) {
        if self.panels.shows_gltf_variants == shows {
            return;
        }

        self.panels.shows_gltf_variants = shows;

        if !self.panels.shown_tabs().contains(&self.panels.sidebar_tab) {
            self.panels.show_sidebar_tab(SidebarTab::default());
        }

        self.forget_layout();
    }

    pub fn toggle_sidebar(&mut self) {
        let width = match self.panels.regions.sidebar_width_points {
            Some(_) => None,
            None => Some(SIDEBAR_REGION_WIDTH_POINTS),
        };

        self.adopt_regions_shown(ChromeRegionsShown { sidebar_width_points: width, ..self.panels.regions });
    }

    pub fn show_sidebar_tab(&mut self, title: &str) -> bool {
        let Some(tab) = self.shown_sidebar_tabs().into_iter().find(|tab| tab.title() == title) else { return false };

        self.panels.sidebar_tab = tab;
        self.forget_layout();

        true
    }

    pub fn header_bar(&self) -> PointRect {
        let whole = PointRect::new(0.0, 0.0, self.view.width_points.max(0.0), self.view.height_points.max(0.0));

        self.panels.regions.header_side.split(whole, HEADER_HEIGHT_POINTS).0
    }

    pub fn regions_shown(&self) -> ChromeRegionsShown {
        self.panels.regions
    }

    pub fn adopt_regions_shown(&mut self, shown: ChromeRegionsShown) {
        if self.panels.regions != shown {
            self.panels.regions = shown;
            self.forget_layout();
        }
    }

    pub fn shows_last_operation(&self) -> bool {
        self.panels.shows_last_operation
    }

    pub fn reads_of(&self, region: RegionType) -> Vec<DataKey> {
        viewport_reads_of(region)
    }

    pub fn snapshot(&self) -> &ViewportChromeSnapshot {
        &self.snapshot
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus != self.snapshot.menus_collapsed {
            return;
        }

        self.snapshot.menus_collapsed = !shows_menus;
        self.snapshot_generation += 1;
        self.forget_layout();
    }

    pub fn adopt(&mut self, mut snapshot: ViewportChromeSnapshot) {
        snapshot.menus_collapsed = self.snapshot.menus_collapsed;

        if snapshot == self.snapshot {
            return;
        }

        let guides = std::mem::take(&mut snapshot.panels.guides);

        self.snapshot.panels.guides = ViewGuidesFacts::default();

        if snapshot == self.snapshot {
            self.snapshot.panels.guides = guides;
        } else {
            snapshot.panels.guides = guides;
            self.snapshot = snapshot;
            self.snapshot_generation += 1;
        }

        self.forget_layout();
    }

    pub fn header_item_builds(&self) -> u64 {
        self.panels.header.item_builds()
    }

    pub fn tool_column_builds(&self) -> u64 {
        self.panels.tool_column.builds()
    }

    pub fn tool_settings_item_builds(&self) -> u64 {
        self.panels.tool_settings.item_builds()
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if *view != self.view {
            self.view = *view;
            self.forget_layout();
        }

        if self.layout.is_none() || self.layout_is_stale {
            let remembered: Vec<RememberedMember<'_>> = self
                .remembered_members
                .iter()
                .map(|(group_head, member)| RememberedMember { group_head, member })
                .collect();
            let inputs = ChromeLayoutInputs {
                snapshot: &self.snapshot,
                snapshot_generation: self.snapshot_generation,
                states: self.states,
                remembered: &remembered,
                theme: &self.theme,
                view: &self.view,
            };
            let built = lay_out_chrome(&inputs, &mut self.panels, &mut self.strips, atlas);

            self.layout = Some(built);
            self.layout_is_stale = false;
            self.adopt_part_tree();
        }

        &self.layout.get_or_insert_with(empty_layout).laid_out
    }

    pub fn targets(&self) -> &[HitTarget] {
        self.layout.as_ref().map_or(&[], |layout| &layout.laid_out.hits.targets[..])
    }

    pub fn hits_anything(&self, point: RegionPoint) -> bool {
        self.targets().iter().any(|target| target.rect.contains(point))
    }

    pub fn owns_point(&self, point: RegionPoint) -> bool {
        self.hits_anything(point)
            || self.layout.as_ref().is_some_and(|layout| layout.owned_bands.iter().any(|band| band.contains(point)))
    }

    pub fn passes_through(&self) -> bool {
        self.passes_through
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        if let Some(tooltip) = self.panels.hovered_tooltip() {
            return Some(tooltip);
        }

        let hovered = self.states.hovered?;

        self.targets().iter().find(|target| target.widget == hovered)?.tooltip.as_deref()
    }

    pub fn hides_cursor(&self) -> bool {
        self.snapshot.panels.guides.helpline.as_ref().is_some_and(|helpline| helpline.shape.draws_its_own_pointer())
    }

    pub fn needs_paint(&self) -> bool {
        !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let mut reply = self.respond_to_event(event);

        reply.hides_cursor = self.hides_cursor();

        reply
    }

    fn respond_in_drag(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let mut drag = self.drag?;
        let mut reply = RegionReply { redraw: true, ..RegionReply::default() };

        match event {
            RegionEvent::PointerMoved { point, modifiers } => {
                reply.commands = continue_drag(&mut drag, *point, *modifiers);
                self.drag = Some(drag);
            }
            RegionEvent::PointerReleased { point, .. } => {
                reply.commands = finish_drag(drag, *point, &self.snapshot);
                self.drag = None;
                self.states.pressed = None;
                self.forget_layout();
            }
            _ => return None,
        }

        self.passes_through = false;

        Some(reply)
    }

    fn respond_to_event(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.respond_in_drag(event) {
            return reply;
        }
        if let Some(reply) = self.respond_in_tab_wheel(event) {
            return reply;
        }
        if let Some(reply) = self.respond_in_surface(event) {
            return reply;
        }

        let mut reply = RegionReply::default();
        let states_before = self.states;

        self.passes_through = false;
        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();
                reply.redraw = true;
            }
            RegionEvent::PointerMoved { point, .. } => self.move_pointer(*point),
            RegionEvent::PointerPressed { point, button, .. } => self.press_pointer(*point, *button, &mut reply),
            RegionEvent::PointerReleased { point, button, modifiers } => {
                self.release_pointer(*point, *button, *modifiers, &mut reply)
            }
            RegionEvent::PointerLeft => {
                self.states.hovered = None;
                self.passes_through = self.states.pressed.is_none();
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
            | RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, .. } => {
                self.scroll_header(*point, *delta_x_points, *delta_y_points, &mut reply)
            }
            RegionEvent::Magnified { point, .. } => self.passes_through = !self.owns_point(*point),
            RegionEvent::ColourChosen { .. } => {}
            RegionEvent::KeyPressed { key, .. } => {
                let dismissed = key == DISMISS_KEY && self.dismiss_suggestions();

                self.passes_through = !dismissed;
                reply.redraw = dismissed;
            }
            RegionEvent::TextTyped { .. } => self.passes_through = true,
            RegionEvent::MenuChosen { choice, .. } => {
                self.states.menu_opener = None;

                match choice {
                    MenuChoice::Region(PressedOperation::Chrome(command)) => {
                        self.choose_menu_operation(command, &mut reply);
                    }
                    MenuChoice::Region(PressedOperation::Setting(change)) => {
                        let command = ChromeCommand::ChangeSetting { change: change.clone() };

                        self.choose_menu_operation(&command, &mut reply);
                    }
                    _ => {}
                }
            }
            RegionEvent::MenuDismissed { .. } => self.states.menu_opener = None,
        }

        if self.states != states_before {
            if self.states.hovered != states_before.hovered {
                reply.tooltip = self.hovered_tooltip().map(str::to_owned);
            }

            self.forget_layout();
            reply.redraw = true;
        }

        self.run_local_commands(&mut reply);
        if !reply.commands.is_empty() {
            reply.redraw = true;
        }

        reply
    }

    fn scroll_header(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32, reply: &mut RegionReply) {
        let Some(layout) = self.layout.as_ref() else {
            self.passes_through = true;
            return;
        };

        let over_tool_settings = layout.tool_settings_band.contains(point);
        let over_tools = layout.tool_band.contains(point);
        let (strip, delta) = if in_strip_rows(self.header_bar(), point) {
            (&mut self.strips.header, (delta_x, delta_y))
        } else if over_tool_settings {
            (&mut self.strips.tool_settings, (delta_x, delta_y))
        } else if over_tools {
            (&mut self.strips.tool, (0.0, delta_y))
        } else {
            self.passes_through = !self.owns_point(point);

            return;
        };
        let moved = strip.scrolled(delta.0, delta.1);

        self.passes_through = false;

        if moved {
            self.forget_layout();
            reply.redraw = true;
        }
    }

    fn surface_mut(&mut self, index: usize) -> Option<&mut PanelSurface> {
        self.panels.surfaces_mut().into_iter().nth(index)
    }

    fn surface_index_for(&mut self, event: &RegionEvent) -> Option<usize> {
        if let Some(index) = self.captured_surface {
            return Some(index);
        }

        let point =
            match event {
                RegionEvent::PointerMoved { point, .. }
                | RegionEvent::PointerPressed { point, .. }
                | RegionEvent::PointerReleased { point, .. }
                | RegionEvent::Scrolled { point, .. }
                | RegionEvent::ModifiedScroll { point, .. }
                | RegionEvent::Magnified { point, .. } => *point,
                RegionEvent::ColourChosen { control_id, .. } | RegionEvent::MenuChosen { control_id, .. } => {
                    return self.panels.surfaces_mut().into_iter().position(|surface| {
                        surface.hits().targets.iter().any(|target| target.control_id == *control_id)
                    });
                }
                _ => return None,
            };

        let strip_owns_the_wheel = matches!(event, RegionEvent::Scrolled { .. });

        self.panels.surfaces_mut().into_iter().enumerate().position(|(index, surface)| {
            let field_of_a_strip = index == ChromePanels::TOOL_FIELDS_SURFACE;

            !(strip_owns_the_wheel && field_of_a_strip) && surface.contains(point)
        })
    }

    fn respond_in_surface(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        let index = self.surface_index_for(event);
        let left_surfaces = matches!(event, RegionEvent::PointerMoved { .. }) && index.is_none();

        if left_surfaces {
            for surface in self.panels.surfaces_mut() {
                if surface.states().hovered.is_some() {
                    surface.respond(&RegionEvent::PointerLeft);
                    self.painted = false;
                    self.layout_is_stale = true;
                }
            }
        }

        let index = index?;
        let surface = self.surface_mut(index)?;
        let mut reply = surface.respond(event);
        let capturing = surface.is_capturing();

        for command in &mut reply.commands {
            if let RegionCommand::RunOperator { operation: PressedOperation::AreaDrag(drag) } = command {
                let adjusts_last_operation = index == ChromePanels::LAST_OPERATION_SURFACE;

                *command = RegionCommand::RunOperator {
                    operation: ChromeCommand::EditProfile { drag: drag.clone(), adjusts_last_operation }.into(),
                };
            }
        }

        self.captured_surface = capturing.then_some(index);
        self.passes_through = false;
        if self.states.hovered.take().is_some() {
            reply.redraw = true;
        }

        self.run_local_commands(&mut reply);
        if reply.redraw || !reply.commands.is_empty() {
            reply.redraw = true;
            self.forget_layout();
        }

        Some(reply)
    }

    fn run_local_commands(&mut self, reply: &mut RegionReply) {
        let commands = std::mem::take(&mut reply.commands);

        for command in commands {
            match &command {
                RegionCommand::RunOperator { operation: PressedOperation::Chrome(ChromeCommand::ToggleSidebar) } => {
                    reply.commands.push(RegionCommand::ToggleRegion { region: SIDEBAR_REGION_NAME.to_owned() });
                }
                RegionCommand::RunOperator {
                    operation: PressedOperation::Chrome(ChromeCommand::ShowSidebarTab { tab }),
                } => {
                    self.panels.show_sidebar_tab(*tab);
                    self.forget_layout();
                    reply.redraw = true;
                }
                _ => reply.commands.push(command),
            }
        }
    }

    fn target_at(&self, point: RegionPoint) -> Option<(WidgetId, usize)> {
        let layout = self.layout.as_ref()?;
        let index = layout.laid_out.hits.targets.iter().rposition(|target| target.rect.contains(point))?;

        layout.laid_out.hits.targets.get(index).map(|target| (target.widget, index))
    }

    fn press_at(&self, index: usize) -> Option<(&HitTarget, &PressedOperation)> {
        let target = self.layout.as_ref()?.laid_out.hits.targets.get(index)?;
        let HitAction::RunOperator { operation } = &target.action else { return None };

        Some((target, operation))
    }

    fn open_button_context_menu(&self, index: usize, point: RegionPoint, reply: &mut RegionReply) {
        let pressed = self.press_at(index).map(|(_, press)| press);
        let choices = button_context_choices(pressed, GuessedSpace::View3d);

        if choices.is_empty() {
            return;
        }

        reply
            .commands
            .push(RegionCommand::OpenButtonContextMenu { choices, below: PointRect::new(point.x, point.y, 0.0, 0.0) });
        reply.redraw = true;
    }

    fn move_pointer(&mut self, point: RegionPoint) {
        if self.states.pressed.is_some() {
            return;
        }

        let hovered = self.target_at(point).map(|(widget, _)| widget);

        self.passes_through = !self.owns_point(point);
        self.states.hovered = hovered;
        self.states.hovered_axis = hovered_axis_at(self.layout.as_ref(), &self.snapshot, point);
    }

    fn press_pointer(&mut self, point: RegionPoint, button: LogicalPointerButton, reply: &mut RegionReply) {
        let Some((widget, index)) = self.target_at(point) else {
            self.passes_through = !self.owns_point(point);
            return;
        };
        if button == LogicalPointerButton::Secondary {
            self.open_button_context_menu(index, point, reply);

            return;
        }
        if button != LogicalPointerButton::Primary {
            return;
        }
        let Some((target, press)) = self.press_at(index) else {
            return;
        };
        if !target.enabled {
            return;
        }

        match press {
            PressedOperation::Chrome(ChromeCommand::Drag { gesture }) => {
                let (drag, commands) = begin_drag(*gesture, point, self.layout.as_ref());

                reply.commands.extend(commands);
                self.drag = Some(drag);
                self.states.pressed = Some(widget);
            }
            PressedOperation::Chrome(ChromeCommand::OpenMenu { menu: ChromeMenu::Popover(popup), .. }) => {
                reply.commands.push(RegionCommand::OpenHostedPopover {
                    popover: HostedPopoverOpening::Viewport(*popup),
                    below: target.rect,
                });
                self.states.menu_opener = Some(widget);
            }
            PressedOperation::Chrome(ChromeCommand::OpenMenu { menu: ChromeMenu::Recorded(menu), .. }) => {
                reply.commands.push(RegionCommand::OpenRecordedMenu { menu: menu.clone(), below: target.rect });
                self.states.menu_opener = Some(widget);
            }
            PressedOperation::Chrome(ChromeCommand::OpenMenu { menu: ChromeMenu::Named(menu), options, .. }) => {
                reply.commands.push(RegionCommand::OpenMenu {
                    control_id: menu.clone(),
                    options: options.clone(),
                    below: target.rect,
                });
                self.states.menu_opener = Some(widget);
            }
            PressedOperation::EditorTypeMenu => {
                reply.commands.push(RegionCommand::RunOperator { operation: PressedOperation::EditorTypeMenu });
                self.states.menu_opener = Some(widget);
            }
            PressedOperation::Chrome(ChromeCommand::OpenToolGroup { head, options }) => {
                let choices = options
                    .iter()
                    .map(|option| OperationChoice {
                        option: option.clone(),
                        operation: ChromeCommand::PickGroupTool {
                            head: head.clone(),
                            title: option.identifier.clone(),
                        }
                        .into(),
                    })
                    .collect();

                reply.commands.push(RegionCommand::OpenOperationMenu {
                    control_id: TOOL_GROUP_MENU_ID.to_owned(),
                    choices,
                    below: target.rect,
                });
                self.states.menu_opener = Some(widget);
            }
            PressedOperation::OpenChoices { menu, choices } => {
                reply.commands.push(RegionCommand::OpenOperationMenu {
                    control_id: menu.id(),
                    choices: choices.clone(),
                    below: target.rect,
                });
                self.states.menu_opener = Some(widget);
            }
            _ => self.states.pressed = Some(widget),
        }

        self.states.hovered = Some(widget);
    }

    fn release_pointer(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        reply: &mut RegionReply,
    ) {
        let Some(pressed) = self.states.pressed else {
            self.passes_through = !self.owns_point(point);
            return;
        };
        if button == LogicalPointerButton::Secondary {
            if let Some((_, index)) = self.target_at(point) {
                self.open_button_context_menu(index, point, reply);
            }

            return;
        }
        if button != LogicalPointerButton::Primary {
            return;
        }

        self.states.pressed = None;

        let released_on = self.target_at(point).filter(|(widget, _)| *widget == pressed);
        let Some((_, index)) = released_on else {
            self.states.hovered = self.target_at(point).map(|(widget, _)| widget);
            return;
        };

        let operation = match self.press_at(index) {
            Some((_, PressedOperation::Chrome(ChromeCommand::SetMeshSelectMode { kind, .. }))) => {
                ChromeCommand::select_mesh_mode(*kind, modifiers.shift, modifiers.control).into()
            }
            Some((_, PressedOperation::Chrome(ChromeCommand::Drag { .. } | ChromeCommand::OpenMenu { .. }))) => return,
            Some((
                _,
                PressedOperation::Chrome(ChromeCommand::OpenToolGroup { .. }) | PressedOperation::OpenChoices { .. },
            )) => {
                return;
            }
            Some((_, PressedOperation::EditorTypeMenu)) | None => return,
            Some((_, operation)) => operation.clone(),
        };

        reply.commands.push(RegionCommand::RunOperator { operation });
    }

    fn dismiss_suggestions(&mut self) -> bool {
        if !self.panels.dismiss_suggestions(&self.snapshot.next_steps) {
            return false;
        }

        self.forget_layout();

        true
    }

    fn choose_menu_operation(&mut self, command: &ChromeCommand, reply: &mut RegionReply) {
        match command {
            ChromeCommand::SetMode { .. } => {
                reply.commands.push(RegionCommand::RunOperator { operation: command.clone().into() });
            }
            ChromeCommand::PickGroupTool { head, title } => {
                self.remember_member(head, title);
                reply.commands.push(RegionCommand::RunOperator {
                    operation: ChromeCommand::ActivateTool { title: title.clone() }.into(),
                });
            }
            _ => {}
        }
    }

    fn remember_member(&mut self, group_head: &str, member: &str) {
        match self.remembered_members.iter_mut().find(|(head, _)| head == group_head) {
            Some((_, remembered)) => member.clone_into(remembered),
            None => self.remembered_members.push((group_head.to_owned(), member.to_owned())),
        }

        self.forget_layout();
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.layout_is_stale = true;
        self.painted = false;
    }

    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    fn adopt_part_tree(&mut self) {
        let placed = self.header_trees().into_iter().flat_map(|tree| tree.widget_reads());
        let panels = self.panel_trees();
        let kept = panels.iter().flat_map(|kept| kept.widget_reads().iter());
        let reads = SectionReads::with_regions(placed.chain(kept), viewport_region_reads());

        if let Some(layout) = &self.layout {
            adopt_viewport_sections(&mut self.part_tree, layout, &reads);
        }
    }
}

fn empty_layout() -> ChromeLayout {
    ChromeLayout {
        laid_out: LaidOutRegion::default(),
        axes_rect: None,
        quad_area: None,
        tool_band: PointRect::default(),
        owned_bands: Vec::new(),
        tool_settings_band: PointRect::default(),
        sections: Vec::new(),
    }
}
