use std::collections::BTreeMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChosenToolNames {
    pub placement_primitive: Option<String>,
    pub cursor_chosen: bool,
    pub measure_chosen: bool,
    pub annotate_tool_title: Option<String>,
    pub sculpt_tool: Option<String>,
    pub sculpt_gesture_target: String,
    pub sculpt_gesture_line: bool,
    pub paint_tool_title: Option<String>,
    pub shown_edit_curve_tool_title: Option<String>,
    pub shown_edit_mesh_tool_title: Option<String>,
    pub gizmo_identifier: Option<String>,
    pub select_tool_title: String,
    pub tool_falls_back: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ActiveToolState {
    pub chosen: ChosenToolNames,
    pub values: BTreeMap<String, ShownValue>,
    pub choices: BTreeMap<String, Vec<String>>,
    pub select_tool: String,
    pub select_modes: BTreeMap<String, ShownValue>,
    pub placement_slot: Option<String>,
    pub placement_default: BTreeMap<String, ShownValue>,
    pub placement_by_tool: BTreeMap<String, BTreeMap<String, ShownValue>>,
    pub drag_tool: String,
    pub revision: u64,
}

fn changed_entry(entries: &mut BTreeMap<String, ShownValue>, key: &str, changed: ShownValue) -> bool {
    if entries.get(key) == Some(&changed) {
        return false;
    }

    entries.insert(key.to_owned(), changed);

    true
}

impl ActiveToolState {
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn choose(&mut self, chosen: ChosenToolNames) {
        if self.chosen != chosen {
            self.chosen = chosen;
            self.revision += 1;
        }
    }

    pub fn has_values_under(&self, prefix: &str) -> bool {
        self.values.keys().any(|key| key.strip_prefix(prefix).is_some_and(|rest| rest.starts_with('.')))
    }

    pub fn change(&mut self, key: &str, changed: ShownValue) -> bool {
        let changed = changed_entry(&mut self.values, key, changed);

        if changed {
            self.revision += 1;
        }

        changed
    }

    pub fn change_select_mode(&mut self, changed: ShownValue) -> bool {
        let changed = changed_entry(&mut self.select_modes, &self.select_tool.clone(), changed);

        if changed {
            self.revision += 1;
        }

        changed
    }

    pub fn change_placement(&mut self, field: &str, changed: ShownValue) -> bool {
        let Some(slot) = self.placement_slot.clone() else { return false };

        let default = self.placement_default.clone();
        let stored = self.placement_by_tool.entry(slot).or_insert(default);
        let changed = changed_entry(stored, field, changed);

        if changed {
            self.revision += 1;
        }

        changed
    }

    pub fn change_drag_tool(&mut self, choice: &str) {
        if self.drag_tool != choice {
            choice.clone_into(&mut self.drag_tool);
            self.revision += 1;
        }
    }
}
