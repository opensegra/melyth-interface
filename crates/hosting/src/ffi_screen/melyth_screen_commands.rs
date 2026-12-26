use crate::ffi_host::melyth_engine::MelythEngine;
use crate::ffi_screen::brush_shelf_popover::applied_brush_shelf_pick;
use crate::ffi_screen::melyth_screen_tool_keys::{key_the_tool_tooltip, shown_tool_record_mode};
use crate::ffi_screen::operation_panels::applied_operation_panel_press;
use crate::part_hosts::annotation_presses::applied_annotation_press;
use crate::part_hosts::node_editor_host::drop_on_node_area;
use crate::part_hosts::part_host::{AreaCommandRun, OperatorPress, PropertySet};
use crate::part_hosts::part_host_factory::part_host_of;
use crate::part_hosts::properties_host::take_properties_report;
use melyth_actions::data::FileAction;
use melyth_actions::operator_ids::Action;
use melyth_actions::operator_names::description_of;
use melyth_actions::operator_names::name_of;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::app_windows::app_window_reply::CLOSE_WINDOW_OPERATOR;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{RegionCommand, RegionEvent};
use melyth_interface::media_editors::media_editor_kind::MediaEditorKind;
use melyth_interface::media_editors::media_popover_kind::MediaPopover;
use melyth_interface::operations::node_editor_operator::NodeEditorOperator;
use melyth_interface::operations::row_operation::AppWindowOperation;
use melyth_interface::popup::hosted_key::{HostedKey, HostedPopoverOpening};
use melyth_interface::popup::popup_identity::PopupIdentity;
use melyth_interface::popup::popup_spec::PopupContent;
use melyth_interface::popup::popup_spec::PopupSpec;
use melyth_interface::popup::viewport_shelf::viewport_shelf_content;
use melyth_interface::screen::area_family::AreaFamily;
use melyth_interface::screen::interface_screen::InterfaceScreen;
use melyth_interface::screen::melyth_popup_hosted::hosted_popover_spec;
use melyth_interface::screen::melyth_screen_commands::{
    AREA_SEPARATOR, active_tools_of, answered_event, bound_views_of, reference_menu_asked_by_operator,
    show_workspace_from_bar,
};
use melyth_interface::screen::melyth_screen_editor_types::editor_type_menu_control_id;
use melyth_interface::screen::melyth_screen_editor_types::editor_type_menu_spec;
use melyth_interface::screen::melyth_screen_menus::{
    colour_picker_popup_spec, menu_popup_spec, operation_menu_popup_spec, reference_menu_popup_spec,
};
use melyth_interface::screen::melyth_screen_refresh::editor_area_key;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::screen_command_outcome::CommandOutcome;
use melyth_interface::screen::screen_command_outcome::StartedDrag;
use melyth_interface::screen::screen_reply::{AreaCommand, ScreenReply};
use melyth_interface::view_state::screen_entry::ScreenEntry;
use melyth_interface::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu, TOOL_PREFIX};
use melyth_interface::viewport_chrome::curves_tool_header::curves_toolbar_action;
use melyth_interface::viewport_chrome::stroke_tool_header::stroke_toolbar_action;
use melyth_interface::window_bars::workspace_operation::WorkspaceOperation;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::screen_layout::editor_tool::ToolMember;
use std::collections::{HashMap, VecDeque};

pub fn emptied_copy_buffers(melyth: &mut MelythEngine) -> bool {
    melyth.engine.empty_copy_buffers()
}

pub fn ended_playback(melyth: &mut MelythEngine) -> bool {
    let playing = melyth.engine.ended_playback();

    if playing {
        melyth.note_unpublished_change();
    }

    playing
}

pub fn started_new_project(melyth: &mut MelythEngine) -> bool {
    let action = Action::File(FileAction::NewProject { startup: None, template: None, installed_template: None });
    let applied = melyth.engine.apply_action(action).is_ok();

    if applied {
        melyth.note_unpublished_change();
    }

    applied
}

pub fn routed_event(melyth: &mut MelythEngine, entry: &mut ScreenEntry, event: &RegionEvent) -> CommandOutcome {
    let answered = answered_event(entry, event);
    let outcome = routed_outcome(melyth, entry, &answered);

    take_chosen_tabs(&mut entry.screen);
    entry.screen.share_visible_frames();

    outcome
}

pub fn advanced_screen(melyth: &mut MelythEngine, entry: &mut ScreenEntry, elapsed_seconds: f32) -> CommandOutcome {
    let answered = entry.screen.advance_time(elapsed_seconds);
    let outcome = routed_outcome(melyth, entry, &answered);

    take_chosen_tabs(&mut entry.screen);
    entry.screen.share_visible_frames();

    outcome
}

pub fn routed_outcome(melyth: &mut MelythEngine, entry: &mut ScreenEntry, answered: &ScreenReply) -> CommandOutcome {
    let workspace = entry.screen.shown_workspace().map(str::to_owned).unwrap_or_default();
    let bound_views = bound_views_of(&entry.screen);
    let mut outcome =
        CommandOutcome { cursor: answered.cursor, hides_cursor: answered.hides_cursor, ..CommandOutcome::default() };
    let mut pending: VecDeque<AreaCommand> = answered.commands.iter().cloned().collect();

    while let Some(area_command) = pending.pop_front() {
        let before_engine = outcome.engine_changed;
        let forwarded = route_command(melyth, entry, &workspace, &bound_views, &area_command, &mut outcome);

        if outcome.engine_changed
            && !before_engine
            && let Some(operation) = area_command.command.run_operation()
            && !closes_or_opens_a_menu(operation)
        {
            entry.hosts.record_operator(&operation.control_id());
        }
        if outcome.engine_changed
            && !before_engine
            && let RegionCommand::SetProperty { field, value: shown, gesture } = &area_command.command
        {
            entry.hosts.info_log.record_property(field, shown, *gesture);
        }

        pending.extend(forwarded);
    }

    if outcome.engine_changed {
        melyth.note_unpublished_change();
    }
    if let Some(request) = &answered.tooltip_popup {
        let mut request = request.clone();

        name_the_tooltip(&mut request.spec, &entry.screen);

        entry.opened_popups.push((request.control_id.clone(), request.spec.clone()));
    }

    if let Some((area_id, below)) = outcome.editor_type_menu {
        let spec = editor_type_menu_spec(area_id, below, entry.screen.bounds());
        let control_id = editor_type_menu_control_id(area_id);

        entry.opened_popups.push((control_id, spec));
    }

    outcome
}

fn closes_or_opens_a_menu(operation: &PressedOperation) -> bool {
    match operation {
        PressedOperation::Menu { .. } => true,
        PressedOperation::AppWindow(window) => *window == AppWindowOperation::constant(CLOSE_WINDOW_OPERATOR),
        _ => false,
    }
}

fn route_command(
    melyth: &mut MelythEngine,
    entry: &mut ScreenEntry,
    workspace: &str,
    bound_views: &HashMap<i64, u32>,
    area_command: &AreaCommand,
    outcome: &mut CommandOutcome,
) -> Vec<AreaCommand> {
    let area_id = area_command.area;
    let key = (workspace.to_owned(), area_id);

    if let RegionCommand::RunOperator {
        operation: PressedOperation::Workspace(WorkspaceOperation::Activate { workspace: chosen }),
    } = &area_command.command
        && area_command.family.belongs_to_window()
        && let Some(shown) = show_workspace_from_bar(entry, chosen)
    {
        outcome.workspace_shown = Some(shown);

        return Vec::new();
    }

    if let RegionCommand::RunOperator { operation: PressedOperation::Chrome(ChromeCommand::ActivateTool { title }) } =
        &area_command.command
    {
        let title = title.clone();
        let activation = PressedOperation::Chrome(ChromeCommand::ActivateTool { title: title.clone() });
        let id = activation.control_id();

        melyth.active_tool.choose(active_tools_of(&title));

        if title.starts_with("Add ") && !melyth.active_tool.has_values_under("placement") {
            for (field, choice) in
                [("base_origin", "edge"), ("base_aspect", "free"), ("height_origin", "edge"), ("height_aspect", "free")]
            {
                melyth.active_tool.change(&format!("placement.{field}"), ShownValue::Choice(choice.to_owned()));
            }
        }

        let snapshot = melyth.engine.published_snapshot();
        let brush = curves_toolbar_action(&*snapshot, &title).or_else(|| stroke_toolbar_action(&*snapshot, &title));
        let brush_chosen = brush.is_some_and(|action| melyth.engine.start_or_apply_action(action).is_ok());
        let changed = entry.screen.set_active_tool(Some(title)) || brush_chosen;

        entry.hosts.record_operator(&id);
        outcome.adopt_applied(changed, &activation, area_id);

        return Vec::new();
    }

    if let RegionCommand::RunOperator { operation } = &area_command.command
        && let Some(spec) = reference_menu_asked_by_operator(&entry.screen, area_id, operation)
    {
        entry.opened_popups.push((operation.control_id(), spec));

        return Vec::new();
    }

    let ScreenEntry { screen, hosts, opened_popups, .. } = entry;
    let bounds = screen.bounds();

    screen.note_text_editing(area_id, &area_command.command);

    let Some(area) = screen.area_mut(area_id) else { return Vec::new() };

    let host = part_host_of(area.part());

    match &area_command.command {
        RegionCommand::OpenPopup { popup, anchor } => {
            let popup_id = popup.id();
            let recorded = match popup {
                PopupIdentity::Recorded { id } => Some(id.as_str()),
                _ => None,
            };
            let in_sequencer = area.region().family() == AreaFamily::Media(MediaEditorKind::Sequencer);

            if let Some(popover) = recorded.and_then(|panel| MediaPopover::opened_from(panel, in_sequencer)) {
                let hosted = HostedKey::Media { popover, area_key: editor_area_key(workspace, area_id) };

                opened_popups.push((popup_id, hosted_popover_spec(hosted, *anchor, bounds)));

                return Vec::new();
            }

            if let PopupIdentity::FileBrowser(popover) = popup {
                let hosted = HostedKey::Browser { popover: *popover, workspace: workspace.to_owned(), area: area_id };

                opened_popups.push((popup_id, hosted_popover_spec(hosted, *anchor, bounds)));

                return Vec::new();
            }

            let spec = host
                .popup_spec(&*melyth.engine.published_snapshot(), area, popup, *anchor, bounds)
                .or_else(|| reference_menu_popup_spec(recorded?, *anchor, bounds, false));

            if let Some(spec) = spec {
                opened_popups.push((popup_id, spec));
            }

            return Vec::new();
        }
        RegionCommand::OpenMenu { control_id, options, below } => {
            if !options.is_empty() {
                opened_popups.push((control_id.clone(), menu_popup_spec(control_id, options, *below, bounds)));
            }

            return Vec::new();
        }
        RegionCommand::OpenRecordedMenu { menu, below } => {
            if let Some(spec) = reference_menu_popup_spec(menu, *below, bounds, true) {
                opened_popups.push((PressedOperation::Menu { menu: menu.clone() }.control_id(), spec));
            }

            return Vec::new();
        }
        RegionCommand::OpenOperationMenu { control_id, choices, below } => {
            opened_popups.push((control_id.clone(), operation_menu_popup_spec(control_id, choices, *below, bounds)));

            return Vec::new();
        }
        RegionCommand::OpenHostedPopover { popover, below } => {
            let hosted = match *popover {
                HostedPopoverOpening::Viewport(popup) => HostedKey::Viewport { view: area.bound_view, popup },
                HostedPopoverOpening::Animation { popover, search_focused } => {
                    HostedKey::Animation { popover, area_key: editor_area_key(workspace, area_id), search_focused }
                }
                HostedPopoverOpening::Media(popover) => {
                    HostedKey::Media { popover, area_key: editor_area_key(workspace, area_id) }
                }
            };
            let popup_id = match *popover {
                HostedPopoverOpening::Viewport(popup) => ChromeMenu::Popover(popup).id(),
                HostedPopoverOpening::Animation { popover, .. } => popover.control_id().to_owned(),
                HostedPopoverOpening::Media(popover) => popover.panel_id().to_owned(),
            };

            opened_popups.push((popup_id, hosted_popover_spec(hosted, *below, bounds)));

            return Vec::new();
        }
        RegionCommand::OpenColourPicker { control_id, colour, has_alpha, below } => {
            let spec = colour_picker_popup_spec(control_id, *colour, *has_alpha, *below, bounds);

            opened_popups.push((control_id.clone(), spec));

            return Vec::new();
        }
        RegionCommand::StartDrag { payload, from } => {
            outcome.drag = Some(StartedDrag { payload: payload.clone(), from: *from, area: area_id });

            return Vec::new();
        }
        RegionCommand::ResizeRegion { .. } => return Vec::new(),
        _ => {}
    }

    let mut run = AreaCommandRun { melyth: &mut *melyth, hosts: &mut *hosts, key: &key, outcome: &mut *outcome };

    let forwarded = match &area_command.command {
        _ if host.applied_area_command(area, &mut run, &area_command.command) => Vec::new(),
        RegionCommand::SetProperty { field: path, value: shown_value, gesture } => {
            let property = PropertySet { path: path.path(), value: shown_value, gesture: *gesture };

            host.set_property(area, &mut run, &property)
        }
        RegionCommand::RunOperator { operation } => {
            route_operator(area, &mut run, bound_views.get(&area_id).copied(), operation)
        }
        _ => Vec::new(),
    };
    let reads_again = area.read_revision.is_none();

    if reads_again {
        screen.ask_area(area_id);
    }

    forwarded
}

fn route_operator(
    area: &mut ScreenArea,
    run: &mut AreaCommandRun<'_>,
    bound_view: Option<u32>,
    operation: &PressedOperation,
) -> Vec<AreaCommand> {
    let area_id = area.id;
    let content = area.content;

    if operation.opens_editor_type_menu() {
        let below = area
            .targets()
            .into_iter()
            .find(|target| matches!(&target.action, HitAction::RunOperator { operation } if operation.opens_editor_type_menu()))
            .map(|target| target.rect)
            .unwrap_or(content);

        run.outcome.editor_type_menu = Some((area_id, below));

        return Vec::new();
    }

    if let PressedOperation::AssetShelf(pick) = operation
        && let Some(content) = viewport_shelf_content(&*run.melyth.engine.published_snapshot())
        && area.dock.as_ref().and_then(|dock| dock.shelf_id()) == Some(content.id.as_str())
    {
        run.outcome.engine_changed |= applied_brush_shelf_pick(run.melyth, run.hosts, pick);

        return Vec::new();
    }

    if applied_operation_panel_press(area, run, operation) || applied_annotation_press(area, run, operation) {
        return Vec::new();
    }

    let press = OperatorPress { operation, bound_view, area_id, family: area.region().family(), content };

    part_host_of(area.part()).run_operator(area, run, &press)
}

pub fn drop_node_asset(melyth: &mut MelythEngine, entry: &mut ScreenEntry, point: RegionPoint, asset: &str) -> bool {
    drop_on_node_area(melyth, entry, point, |location| {
        Some(NodeEditorOperator::AddGroupAsset { asset: asset.to_owned(), location })
    })
}

fn take_chosen_tabs(screen: &mut InterfaceScreen) {
    for area in screen.every_shown_area_mut() {
        take_properties_report(area);
    }
}

fn name_the_tooltip(popup: &mut PopupSpec, screen: &InterfaceScreen) {
    let PopupContent::Tooltip(spec) = &mut popup.content else {
        return;
    };

    let named_tool = spec
        .control_id
        .rsplit_once(TOOL_PREFIX)
        .filter(|(before, _)| before.is_empty() || before.ends_with(AREA_SEPARATOR))
        .map(|(_, title)| title.to_owned());

    if let Some(title) = &named_tool {
        key_the_tool_tooltip(screen, spec, title);
    }

    let id = match &named_tool {
        Some(title) => match ToolMember::recorded_identity(title, shown_tool_record_mode(screen))
            .and_then(|tool| tool.operation.clone())
        {
            Some(operation) => operation,
            None => return,
        },
        None => spec.control_id.clone(),
    };
    let Some(name) = name_of(&id) else { return };

    if spec.label.is_none() {
        spec.label = Some(name.to_owned());
        spec.has_quick_tooltip = spec.drawn_text.trim().is_empty();
    }

    if let Some(description) = description_of(&id) {
        spec.description = Some(description.to_owned());
    }
}
