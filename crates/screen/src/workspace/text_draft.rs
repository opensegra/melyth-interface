use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct TextDraft {
    typed: Option<String>,
}

impl TextDraft {
    pub fn typed(&self) -> Option<&str> {
        self.typed.as_deref()
    }

    pub fn shown_over(&self, saved: &str) -> String {
        self.typed.clone().unwrap_or_else(|| saved.to_owned())
    }

    pub fn type_text(&mut self, text: &str) {
        self.typed = Some(text.to_owned());
    }

    pub fn commit_over(&mut self, saved: &str) -> Option<String> {
        let typed = self.typed.take()?;

        (typed != saved).then_some(typed)
    }

    pub fn cancel(&mut self) {
        self.typed = None;
    }
}
