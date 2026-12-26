use super::*;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::ffi_screen::melyth_screen_tool_keys::shown_tool_record_mode;
use melyth_hosting::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_tool_header_glue::apply_tool_header_setting;
use melyth_interface::popup::popup_spec::{PopupContent, PopupSpec};
use melyth_interface::screen::melyth_screen_operator::operator_area_of_screen;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::tool_rows::{IdentifiedTool, TOOL_GROUP_MENU, ToolRow, tool_group_rows};
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::melyth_viewport_tool_header_glue::DRAG_KEY;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_screen_values::screen_layout::editor_kind::EditorFamily;
use melyth_screen_values::screen_layout::editor_tool::ToolMember;

fn identified_tool(title: &str, viewport_mode: Option<&str>) -> Option<IdentifiedTool> {
    let identity = ToolMember::recorded_identity(title, viewport_mode)?;

    Some(IdentifiedTool { title: title.to_owned(), tool: identity.idname.clone() })
}

fn tools_shown_in(area: &ScreenArea, viewport_mode: Option<&str>) -> Vec<Vec<IdentifiedTool>> {
    if let Some(viewport) = area.typed_region::<ViewportChromeRegion>() {
        let slots = viewport.snapshot().tool_groups.iter().flat_map(|group| &group.slots);

        return slots
            .map(|slot| slot.wired_members().filter_map(|tool| identified_tool(&tool.title, viewport_mode)).collect())
            .collect();
    }

    let Some(EditorFamily::Other(editor)) = area.region().family().editor_family() else { return Vec::new() };

    editor
        .tools()
        .into_iter()
        .flatten()
        .map(|slot| {
            let wired = slot.members.iter().filter(|tool| tool.is_wired());

            wired.filter_map(|tool| identified_tool(&tool.title, None)).collect()
        })
        .collect()
}

impl InterfaceSession {
    pub(super) fn listed_tool_group(&mut self, spec: &mut PopupSpec) {
        let PopupContent::MenuList(list) = &mut spec.content else { return };

        if list.searched_menu.as_deref() != Some(TOOL_GROUP_MENU) {
            return;
        }

        let screen = &self.entry.screen;
        let shown = operator_area_of_screen(screen)
            .and_then(|area_id| screen.every_shown_area().find(|area| area.id == area_id))
            .map(|area| {
                let groups = tools_shown_in(area, shown_tool_record_mode(screen));

                tool_group_rows(&groups, screen.active_tool_of(area.region().family()))
            })
            .unwrap_or_default();

        if !shown.is_empty() {
            list.rows = shown;
        }
    }

    pub(super) fn ran_tool_row(&mut self, operation: &PressedOperation) -> Option<bool> {
        let row = ToolRow::of_operation(operation)?;
        let area_id = operator_area_of_screen(&self.entry.screen)?;
        let area = self.entry.screen.every_shown_area().find(|area| area.id == area_id)?;
        let groups = tools_shown_in(area, shown_tool_record_mode(&self.entry.screen));
        let active = self.entry.screen.active_tool_of(area.region().family());
        let title = row.title_in(&groups, active)?;

        if row.falls_back {
            return Some(apply_tool_header_setting(&mut self.melyth, DRAG_KEY, &ShownValue::Choice(title)));
        }

        Some(self.run_operator(&PressedOperation::Chrome(ChromeCommand::ActivateTool { title })))
    }
}
