#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SuggestedForm {
    #[default]
    Steps,
    Script,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SuggestedStep {
    pub label: String,
    pub why: String,
    pub held: usize,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SuggestedSteps {
    pub form: SuggestedForm,
    pub steps: Vec<SuggestedStep>,
    pub script: Option<SuggestedStep>,
}

impl SuggestedSteps {
    pub fn offers_anything(&self) -> bool {
        match self.form {
            SuggestedForm::Steps => !self.steps.is_empty(),
            SuggestedForm::Script => self.script.is_some(),
        }
    }
}
