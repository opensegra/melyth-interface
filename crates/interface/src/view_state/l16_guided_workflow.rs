use crate::outliner::l16_parts_list::PartsListPanelState;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GuidedWorkflowStep {
    ImportPhotos = 1,
    MarkViews = 2,
    AutoAlign = 3,
    AutoOutline = 4,
    CheckViews = 5,
    Export = 6,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct GuidedWorkflowBarState {
    pub current_step: GuidedWorkflowStep,
    pub step_index: u8,
    pub total_steps: u8,
    pub prompt_text: String,
    pub action_label: String,
    pub action_id: String,
    pub visible: bool,
    pub dismissed: bool,
}

impl GuidedWorkflowBarState {
    pub fn evaluate(
        photo_count: usize,
        marked_views_count: usize,
        aligned: bool,
        outlined_parts: usize,
        views_checked: bool,
        exported: bool,
        dismissed: bool,
    ) -> Self {
        let (step, idx, prompt, label, action_id, done) = if photo_count < 2 {
            (
                GuidedWorkflowStep::ImportPhotos,
                1,
                "Import a front and a side picture",
                "Import Photos",
                "import",
                false,
            )
        } else if marked_views_count < photo_count {
            (
                GuidedWorkflowStep::MarkViews,
                2,
                "Mark each picture's view",
                "Mark Views",
                "set_reference_view",
                false,
            )
        } else if !aligned {
            (
                GuidedWorkflowStep::AutoAlign,
                3,
                "Align (Auto Align)",
                "Auto Align",
                "auto_align",
                false,
            )
        } else if outlined_parts == 0 {
            (
                GuidedWorkflowStep::AutoOutline,
                4,
                "Trace (Auto Outline)",
                "Auto Outline",
                "auto_outline",
                false,
            )
        } else if !views_checked {
            (
                GuidedWorkflowStep::CheckViews,
                5,
                "Check views",
                "Check Views",
                "check_views",
                false,
            )
        } else if !exported {
            (
                GuidedWorkflowStep::Export,
                6,
                "Export",
                "Export OBJ",
                "export_obj",
                false,
            )
        } else {
            (GuidedWorkflowStep::Export, 6, "Done", "Export OBJ", "export_obj", true)
        };

        Self {
            current_step: step,
            step_index: idx,
            total_steps: 6,
            prompt_text: prompt.to_owned(),
            action_label: label.to_owned(),
            action_id: action_id.to_owned(),
            visible: !dismissed && !done,
            dismissed,
        }
    }

    pub fn evaluate_for_parts_list(
        photo_count: usize,
        marked_views_count: usize,
        aligned: bool,
        parts: &PartsListPanelState,
        views_checked: bool,
        exported: bool,
        dismissed: bool,
    ) -> Self {
        let outlined_parts = if parts.next_part_to_outline().is_some() { 0 } else { parts.outlined_part_count() };

        Self::evaluate(photo_count, marked_views_count, aligned, outlined_parts, views_checked, exported, dismissed)
    }

    pub fn progress_label(&self) -> String {
        format!("{} of {}", self.step_index, self.total_steps)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_action_values::document::part::id::PartId;

    fn bar_for(parts: &PartsListPanelState) -> GuidedWorkflowBarState {
        GuidedWorkflowBarState::evaluate_for_parts_list(2, 2, true, parts, false, false, false)
    }

    #[test]
    fn the_outline_step_lasts_until_every_bound_part_is_traced() {
        let mut parts = PartsListPanelState::default();

        parts.add_bound_from_palette("shirt", PartId(7));
        parts.add_bound_from_palette("pants", PartId(8));

        assert_eq!(bar_for(&parts).current_step, GuidedWorkflowStep::AutoOutline);

        parts.advance_status(0);

        assert_eq!(bar_for(&parts).current_step, GuidedWorkflowStep::AutoOutline);

        parts.advance_status(1);

        assert_eq!(bar_for(&parts).current_step, GuidedWorkflowStep::CheckViews);
    }

    #[test]
    fn an_empty_parts_list_keeps_the_outline_step() {
        assert_eq!(bar_for(&PartsListPanelState::default()).current_step, GuidedWorkflowStep::AutoOutline);
    }
}
