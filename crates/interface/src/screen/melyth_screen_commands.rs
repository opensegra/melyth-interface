use crate::hit_path::hit_list::HitAction;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::RegionEvent;
use crate::popup::popup_spec::PopupSpec;
use crate::screen::interface_screen::InterfaceScreen;
use crate::screen::melyth_screen_menus::{
    collapsed_menus_popup_spec, reference_menu_popup_spec, workspace_context_popup_spec,
};
use crate::screen::screen_reply::ScreenReply;
use crate::screen::window_frames::{STATUS_BAR_AREA, TOP_BAR_AREA, WORKSPACE_SIDEBAR_AREA};
use crate::view_state::active_tool_state::ChosenToolNames;
use crate::view_state::screen_entry::ScreenEntry;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use std::collections::HashMap;

pub const AREA_SEPARATOR: char = '.';

pub const WINDOW_BAR_AREAS: [i64; 3] = [TOP_BAR_AREA, WORKSPACE_SIDEBAR_AREA, STATUS_BAR_AREA];

pub fn answered_event(entry: &mut ScreenEntry, event: &RegionEvent) -> ScreenReply {
    if let RegionEvent::Resized { width_points, height_points, pixels_per_point } = event
        && !entry.surface.resize(*width_points, *height_points, *pixels_per_point)
    {
        entry.screen.forget_painting();
    }

    entry.screen.respond(event)
}

pub fn active_tools_of(title: &str) -> ChosenToolNames {
    let named = |text: &str| Some(text.to_owned());

    match title {
        "Cursor" => ChosenToolNames { cursor_chosen: true, ..ChosenToolNames::default() },
        "Measure" => ChosenToolNames { measure_chosen: true, ..ChosenToolNames::default() },
        "Annotate" | "Annotate Line" | "Annotate Polygon" | "Annotate Eraser" => {
            ChosenToolNames { annotate_tool_title: named(title), ..ChosenToolNames::default() }
        }
        "Move" => ChosenToolNames { gizmo_identifier: named("move"), ..ChosenToolNames::default() },
        "Rotate" => ChosenToolNames { gizmo_identifier: named("rotate"), ..ChosenToolNames::default() },
        "Scale" => ChosenToolNames { gizmo_identifier: named("scale"), ..ChosenToolNames::default() },
        "Transform" => ChosenToolNames { gizmo_identifier: named("transform"), ..ChosenToolNames::default() },
        "Add Cube" => ChosenToolNames { placement_primitive: named("cube"), ..ChosenToolNames::default() },
        "Add Cone" => ChosenToolNames { placement_primitive: named("cone"), ..ChosenToolNames::default() },
        "Add Cylinder" => ChosenToolNames { placement_primitive: named("cylinder"), ..ChosenToolNames::default() },
        "Add UV Sphere" => ChosenToolNames { placement_primitive: named("uv_sphere"), ..ChosenToolNames::default() },
        "Add Ico Sphere" => ChosenToolNames { placement_primitive: named("ico_sphere"), ..ChosenToolNames::default() },
        "Select" | "Select Box" | "Select Circle" | "Select Lasso" => {
            ChosenToolNames { select_tool_title: title.to_owned(), ..ChosenToolNames::default() }
        }
        _ => ChosenToolNames {
            shown_edit_mesh_tool_title: named(title),
            select_tool_title: title.to_owned(),
            ..ChosenToolNames::default()
        },
    }
}

pub fn reference_menu_asked_by_operator(
    screen: &InterfaceScreen,
    area_id: i64,
    operation: &PressedOperation,
) -> Option<PopupSpec> {
    let area = screen.shown_area(area_id)?;

    if let PressedOperation::Workspace(WorkspaceOperation::ContextMenu { workspace }) = operation {
        let below = area
            .targets()
            .into_iter()
            .find(|target| match &target.action {
                HitAction::RunOperator {
                    operation: PressedOperation::Workspace(WorkspaceOperation::Activate { workspace: shown }),
                } => shown == workspace,
                _ => false,
            })
            .map_or(area.outer, |target| target.rect);

        return Some(workspace_context_popup_spec(workspace, below, screen.bounds()));
    }

    if let PressedOperation::RegionContextMenu { region, at } = operation {
        return screen.region_context_popup(area_id, *region, *at);
    }

    if let PressedOperation::ButtonContextMenu { region, at, choices } = operation {
        return screen.button_context_popup(area_id, *region, *at, choices);
    }

    if let PressedOperation::CollapsedMenus { menus, .. } = operation {
        let below = area.target_with_control(&operation.control_id())?.rect;

        return collapsed_menus_popup_spec(menus, below, screen.bounds());
    }

    let PressedOperation::Menu { menu } = operation else { return None };

    let below = area.target_with_control(&operation.control_id())?.rect;

    reference_menu_popup_spec(menu, below, screen.bounds(), false)
}

pub fn forget_window_bar_values(screen: &mut InterfaceScreen) {
    for area in WINDOW_BAR_AREAS {
        screen.forget_area_values(area);
    }
}

pub fn bound_views_of(screen: &InterfaceScreen) -> HashMap<i64, u32> {
    screen.shown_areas().iter().filter_map(|area| Some((area.id, area.bound_view?))).collect()
}

pub fn show_workspace_from_bar(entry: &mut ScreenEntry, workspace: &str) -> Option<String> {
    if !entry.screen.knows_workspace(workspace) {
        return None;
    }

    entry.screen.show(workspace, None);
    forget_window_bar_values(&mut entry.screen);

    Some(workspace.to_owned())
}
