use crate::hit_path::pressed_operation::PressedOperation;
use melyth_action_values::operator_connection::OperatorId;

const TOOL_PREFIX: &str = "wm.tool_set_by_id.";
const CYCLE_PREFIX: &str = "cycle.";
const FALLBACK_PREFIX: &str = "as_fallback.";
const VIEWPORT_SUFFIX: &str = ".view_3d";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolRow {
    pub tool: String,
    pub cycles: bool,
    pub falls_back: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IdentifiedTool {
    pub title: String,
    pub tool: String,
}

impl ToolRow {
    pub fn of_operation(operation: &PressedOperation) -> Option<ToolRow> {
        if operation.operator()? != OperatorId::WM_TOOL_SET_BY_ID {
            return None;
        }

        Self::of_control(&operation.control_id())
    }

    fn of_control(control_id: &str) -> Option<ToolRow> {
        let named = control_id.strip_prefix(TOOL_PREFIX)?;

        let (named, falls_back) = match named.strip_prefix(FALLBACK_PREFIX) {
            Some(fallback) => (fallback, true),
            None => (named, false),
        };
        let (named, cycles) = match named.strip_prefix(CYCLE_PREFIX) {
            Some(cycled) => (cycled, true),
            None => (named, false),
        };
        let tool = named.strip_suffix(VIEWPORT_SUFFIX).unwrap_or(named);

        Some(ToolRow { tool: tool.to_owned(), cycles, falls_back })
    }

    pub fn title_in(&self, groups: &[Vec<IdentifiedTool>], active: Option<&str>) -> Option<String> {
        let group = groups.iter().find(|group| group.iter().any(|member| member.tool == self.tool))?;
        let active = group.iter().position(|member| self.cycles && Some(member.title.as_str()) == active);
        let place = match active {
            Some(shown) => (shown + 1) % group.len(),
            None => group.iter().position(|member| member.tool == self.tool)?,
        };

        Some(group[place].title.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn select_group() -> Vec<Vec<IdentifiedTool>> {
        let member = |title: &str, tool: &str| IdentifiedTool { title: title.to_owned(), tool: tool.to_owned() };

        vec![
            vec![member("Move", "builtin.move")],
            vec![member("Select Box", "builtin.select_box"), member("Select Circle", "builtin.select_circle")],
        ]
    }

    fn title_of(control_id: &str, active: &str) -> Option<String> {
        ToolRow::of_control(control_id).and_then(|row| row.title_in(&select_group(), Some(active)))
    }

    #[test]
    fn a_cycling_row_moves_on_only_when_its_group_is_active() {
        let row = "wm.tool_set_by_id.cycle.builtin.select_box";

        assert_eq!(title_of(row, "Move").as_deref(), Some("Select Box"));
        assert_eq!(title_of(row, "Select Box").as_deref(), Some("Select Circle"));
        assert_eq!(title_of(row, "Select Circle").as_deref(), Some("Select Box"));
    }

    #[test]
    fn a_plain_row_always_picks_its_own_tool() {
        assert_eq!(title_of("wm.tool_set_by_id.builtin.select_box", "Select Box").as_deref(), Some("Select Box"));
        assert_eq!(title_of("wm.tool_set_by_id.builtin.move.view_3d", "Select Box").as_deref(), Some("Move"));
        assert_eq!(title_of("wm.tool_set_by_id.builtin.knife", "Move"), None);
        assert!(ToolRow::of_control("wm.tool_set_by_id.builtin.knife").is_some_and(|row| !row.falls_back));
    }

    #[test]
    fn a_fallback_row_names_the_tool_a_drag_uses() {
        let row = "wm.tool_set_by_id.as_fallback.builtin.select_circle.view_3d";

        assert!(ToolRow::of_control(row).is_some_and(|row| row.falls_back));
        assert_eq!(title_of(row, "Move").as_deref(), Some("Select Circle"));
    }
}
