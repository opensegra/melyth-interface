use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::button_context_menu::button_context_choices;
use crate::hit_path::hit_list::{HitAction, HitTarget, TextEditing, WidgetId, WidgetKind, WidgetStates};
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::edited_field::EditedField;
use crate::interface_widgets::hit_lookup::{find_enabled_target_at, find_target_with_widget};
use crate::interface_widgets::text_editing::{TextKeyOutcome, apply_text_key, begin_text_editing, insert_typed_text};
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use melyth_actions::keymap::keymap_guess::GuessedSpace;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_geometry::header_metrics::HEADER_PADDING_Y_POINTS;

use crate::top_bar::top_bar_colours::bar_back;
use crate::top_bar::top_bar_layout::lay_out_top_bar;
use crate::top_bar::top_bar_operation::TopBarOperation;
use crate::top_bar::top_bar_painter::TopBarPainter;
use crate::top_bar::top_bar_part_tree::adopt_top_bar_sections;
use crate::top_bar::top_bar_snapshot::TopBarSnapshot;
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

#[derive(Clone)]
struct EditedName {
    field: EditedField,
    editing: TextEditing,
}

#[derive(Clone)]
pub struct TopBarRegion {
    part_tree: SectionedPartTree,
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: TopBarSnapshot,
    edited_name: Option<EditedName>,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    states: WidgetStates,
    workspace_room: PointRect,
    workspace_strip: HeaderStrip,
    fresh: bool,
    painted: bool,
    shows_menus: bool,
}

impl Default for TopBarRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn compose_redraw_reply() -> RegionReply {
    RegionReply { redraw: true, ..RegionReply::default() }
}

impl TopBarRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.workspace_strip.tree()]
    }

    pub fn new() -> Self {
        Self {
            part_tree: SectionedPartTree::new(TreePartId::TOP_BAR),
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: TopBarSnapshot::default(),
            edited_name: None,
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            states: WidgetStates::default(),
            workspace_room: PointRect::default(),
            workspace_strip: HeaderStrip::default(),
            fresh: false,
            painted: false,
            shows_menus: true,
        }
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    pub fn adopt(&mut self, snapshot: TopBarSnapshot) {
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn preferred_height_points(&self) -> f32 {
        self.theme.widget_unit_points + HEADER_PADDING_Y_POINTS
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let hovered = self.states.hovered?;

        find_target_with_widget(&self.laid_out.hits, hovered)?.tooltip.as_deref()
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
        draw.background = Some(bar_back());
        hits.targets.clear();

        let mut states = self.states.clone();

        if let Some(edited) = &self.edited_name {
            states.editing = edited.editing.clone();
        }

        let mut painter = TopBarPainter::new(&mut draw, &mut hits, atlas, &self.theme, &states);

        self.workspace_room = lay_out_top_bar(
            &mut painter,
            &self.snapshot,
            self.shows_menus,
            self.view.width_points,
            self.view.height_points,
            &mut self.workspace_strip,
        );

        let placed = painter.placer.take();
        let shown = painter.shown.take();
        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        let mut cuts = SectionCuts::default();

        cuts.cut(RegionType::Header, draw.items.len(), hits.targets.len());

        let sections = cuts.into_sections();

        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };

        let region_reads = self.reads_of(RegionType::Header);
        let widgets = self.workspace_strip.tree().widget_reads().chain(self.body_tree.widget_reads());

        adopt_top_bar_sections(&mut self.part_tree, &self.laid_out, (&sections, &shown), widgets, &region_reads);
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();

                compose_redraw_reply()
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points }
                if self.workspace_strip.scrolls() && self.workspace_room.contains(*point) =>
            {
                self.scroll_workspace_tabs(*delta_x_points, *delta_y_points)
            }
            RegionEvent::PointerMoved { point, .. } => self.hover_at(*point),
            RegionEvent::PointerLeft => self.set_hovered(None),
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } => self.press_at(*point),
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, .. } => {
                self.context_menu_at(*point)
            }
            RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, .. } => {
                self.release_at(*point)
            }
            RegionEvent::TextTyped { text } => self.type_into_name(text),
            RegionEvent::KeyPressed { key, modifiers } => self.press_key_in_name(key, *modifiers),
            RegionEvent::MenuChosen { choice: MenuChoice::Region(PressedOperation::TopBar(operation)), .. } => {
                self.choose_operation(operation)
            }
            RegionEvent::MenuDismissed { .. } => self.close_menu(),
            _ => RegionReply::default(),
        }
    }

    fn scroll_workspace_tabs(&mut self, delta_x_points: f32, delta_y_points: f32) -> RegionReply {
        if !self.workspace_strip.scrolled(delta_x_points, delta_y_points) {
            return RegionReply::default();
        }

        self.forget_layout();

        compose_redraw_reply()
    }

    fn hover_at(&mut self, point: RegionPoint) -> RegionReply {
        let hovered = find_enabled_target_at(&self.laid_out.hits, point).map(|target| target.widget);

        self.set_hovered(hovered)
    }

    fn set_hovered(&mut self, hovered: Option<WidgetId>) -> RegionReply {
        if hovered == self.states.hovered {
            return RegionReply::default();
        }

        self.states.hovered = hovered;
        self.forget_layout();

        RegionReply { redraw: true, tooltip: self.hovered_tooltip().map(str::to_owned), ..RegionReply::default() }
    }

    fn type_into_name(&mut self, typed: &str) -> RegionReply {
        let Some(edited) = self.edited_name.as_mut() else { return RegionReply::default() };

        insert_typed_text(&mut edited.editing, typed);
        self.forget_layout();

        compose_redraw_reply()
    }

    fn press_key_in_name(&mut self, key: &str, modifiers: KeyModifiers) -> RegionReply {
        let Some(edited) = self.edited_name.as_mut() else { return RegionReply::default() };

        let outcome = apply_text_key(&mut edited.editing, key, modifiers);
        let committed = match outcome {
            TextKeyOutcome::Committed => edited.field.build_commit_command(&edited.editing.text).ok(),
            _ => None,
        };

        match outcome {
            TextKeyOutcome::Ignored => RegionReply::default(),
            TextKeyOutcome::Edited => {
                self.forget_layout();

                compose_redraw_reply()
            }
            _ => self.end_name_editing(committed.into_iter().collect()),
        }
    }

    fn end_name_editing(&mut self, mut commands: Vec<RegionCommand>) -> RegionReply {
        if self.edited_name.take().is_none() {
            return RegionReply::default();
        }

        self.forget_layout();
        commands.push(RegionCommand::EndTextEditing);

        RegionReply { redraw: true, commands, ..RegionReply::default() }
    }

    fn begin_name_editing(&mut self, target: &HitTarget) -> Option<RegionCommand> {
        let field = EditedField::from_target(target)?;
        let starting = field.format_starting_text()?;
        let mut editing = begin_text_editing(starting);

        editing.widget = Some(target.widget);
        self.edited_name = Some(EditedName { field, editing });

        Some(RegionCommand::StartTextEditing { control_id: target.control_id.clone() })
    }

    fn context_menu_at(&mut self, point: RegionPoint) -> RegionReply {
        let Some(target) = find_enabled_target_at(&self.laid_out.hits, point).cloned() else {
            return RegionReply::default();
        };

        if let HitAction::RunOperator {
            operation: PressedOperation::Workspace(WorkspaceOperation::Activate { workspace }),
        } = &target.action
        {
            return RegionReply {
                redraw: true,
                commands: vec![RegionCommand::RunOperator {
                    operation: PressedOperation::Workspace(WorkspaceOperation::ContextMenu {
                        workspace: workspace.clone(),
                    }),
                }],
                ..RegionReply::default()
            };
        }

        let pressed = match &target.action {
            HitAction::RunOperator { operation } => Some(operation),
            _ => None,
        };
        let choices = button_context_choices(pressed, GuessedSpace::Other);

        if choices.is_empty() {
            return RegionReply::default();
        }

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::OpenButtonContextMenu {
                choices,
                below: PointRect::new(point.x, point.y, 0.0, 0.0),
            }],
            ..RegionReply::default()
        }
    }

    fn press_at(&mut self, point: RegionPoint) -> RegionReply {
        let Some(target) = find_enabled_target_at(&self.laid_out.hits, point).cloned() else {
            return self.end_name_editing(Vec::new());
        };

        let widget = target.widget;
        let command = match &target.action {
            HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } => {
                Some(RegionCommand::OpenMenu {
                    control_id: target.control_id.clone(),
                    options: options.clone(),
                    below: target.rect,
                })
            }
            HitAction::ChooseOperation { choices } => Some(RegionCommand::OpenOperationMenu {
                control_id: target.control_id.clone(),
                choices: choices.clone(),
                below: target.rect,
            }),
            HitAction::SetProperty { control: PropertyControl::Text, .. } => self.begin_name_editing(&target),
            HitAction::RunOperator { operation } if target.kind == WidgetKind::Menu => {
                Some(RegionCommand::RunOperator { operation: operation.clone() })
            }
            _ => None,
        };

        self.states.hovered = Some(widget);
        self.states.pressed = Some(widget);
        self.forget_layout();

        RegionReply { redraw: true, commands: command.into_iter().collect(), ..RegionReply::default() }
    }

    fn release_at(&mut self, point: RegionPoint) -> RegionReply {
        let Some(pressed) = self.states.pressed else { return RegionReply::default() };

        let pressed_kind = find_target_with_widget(&self.laid_out.hits, pressed).map(|target| target.kind);
        if pressed_kind == Some(WidgetKind::Menu) {
            return RegionReply::default();
        }

        self.states.pressed = None;
        self.forget_layout();

        let operator = find_enabled_target_at(&self.laid_out.hits, point)
            .filter(|target| target.widget == pressed)
            .and_then(|target| match &target.action {
                HitAction::RunOperator { operation } => {
                    Some(RegionCommand::RunOperator { operation: operation.clone() })
                }
                _ => None,
            });

        RegionReply { redraw: true, commands: operator.into_iter().collect(), ..RegionReply::default() }
    }

    fn choose_operation(&mut self, operation: &TopBarOperation) -> RegionReply {
        let mut reply = self.close_menu();
        let already_active = match operation {
            TopBarOperation::ActivateScene { name } => *name == self.snapshot.active_scene,
            TopBarOperation::ActivateViewLayer { name } => *name == self.snapshot.active_view_layer,
            _ => false,
        };

        if !already_active {
            reply.commands.push(RegionCommand::RunOperator { operation: PressedOperation::TopBar(operation.clone()) });
            reply.redraw = true;
        }

        reply
    }

    fn close_menu(&mut self) -> RegionReply {
        if self.states.pressed.take().is_none() {
            return RegionReply::default();
        }

        self.forget_layout();

        compose_redraw_reply()
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
