use crate::viewport_chrome::suggested_steps::{SuggestedForm, SuggestedStep, SuggestedSteps};
use melyth_action_values::document::preferences::suggestion::SuggestionForm;
use melyth_engine_session::next_steps::SuggestedNextSteps;

pub const SCRIPT_STEP_LABEL: &str = "Run the Script";

pub const SCRIPT_STEP_WHY: &str = "Runs the suggested steps as one undo step.";

pub const SCRIPT_UNDO_LABEL: &str = "Suggested Steps";

pub fn is_script(suggested: &SuggestedNextSteps) -> bool {
    suggested.form == SuggestionForm::Script && !suggested.steps.is_empty()
}

pub fn suggested_steps_of(suggested: &SuggestedNextSteps) -> SuggestedSteps {
    let script = is_script(suggested);
    let steps = suggested
        .steps
        .iter()
        .enumerate()
        .map(|(held, step)| SuggestedStep { label: step.label.clone(), why: step.why.clone(), held })
        .collect();

    SuggestedSteps {
        form: if script { SuggestedForm::Script } else { SuggestedForm::Steps },
        steps: if script { Vec::new() } else { steps },
        script: script.then(|| SuggestedStep {
            label: SCRIPT_STEP_LABEL.to_owned(),
            why: SCRIPT_STEP_WHY.to_owned(),
            held: 0,
        }),
    }
}
