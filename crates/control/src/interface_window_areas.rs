use melyth_interface::app_windows::interface_app_windows_requests::{
    InterfaceAppWindowsRequest, answer_interface_app_windows_request,
};
use melyth_interface::panels::interface_panels_requests::{InterfacePanelsRequest, answer_interface_panels_request};
use melyth_interface::popup::popup_requests::{PopupRequest, answer_popup_request};
use melyth_screen::editor_area_state::editor_area_state_requests::answer_editor_area_state_request;
use melyth_screen::editor_area_state::workspace_layout_edit_requests::answer_workspace_layout_edit_request;
use melyth_screen::editor_area_state::workspace_layout_requests::answer_workspace_layout_request;
use melyth_screen::input::interface_input_requests::answer_interface_input_request;
use melyth_screen::screen_layout::screen_layout_editor_requests::answer_screen_layout_editor_request;
use melyth_screen::screen_layout::screen_layout_requests::answer_screen_layout_request;
use melyth_screen::workspace::workspace_requests::answer_workspace_request;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

fn answered<Request: DeserializeOwned, Reply: Serialize>(
    request: Value,
    answer: impl FnOnce(Request) -> Reply,
) -> Result<Value, serde_json::Error> {
    serde_json::from_value(request).and_then(|typed| serde_json::to_value(answer(typed)))
}

pub fn answer_interface_window_area(area: &str, request: Value) -> Option<Result<Value, serde_json::Error>> {
    match area {
        "interface_panels" => Some(answered::<InterfacePanelsRequest, _>(request, answer_interface_panels_request)),
        "popup" => Some(answered::<PopupRequest, _>(request, answer_popup_request)),
        "interface_app_windows" => {
            Some(answered::<InterfaceAppWindowsRequest, _>(request, answer_interface_app_windows_request))
        }
        "editor_area_state" => Some(answered(request, answer_editor_area_state_request)),
        "interface_input" => Some(answered(request, answer_interface_input_request)),
        "screen_layout_editor" => Some(answered(request, answer_screen_layout_editor_request)),
        "screen_layout" => Some(answered(request, answer_screen_layout_request)),
        "workspace_layout_edits" => Some(answered(request, answer_workspace_layout_edit_request)),
        "workspace_layout" => Some(answered(request, answer_workspace_layout_request)),
        "workspace" => Some(answered(request, answer_workspace_request)),
        _ => None,
    }
}
