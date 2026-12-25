use melyth_action_values::rigging::preferences::batch_rename::{
    CaseMethod, RenameDataType, RenameSource, SetMethod, StripCharacters, StripPart,
};
use melyth_actions::interface::InterfaceAction;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_action_values::preference_values::batch_rename::{RenameOperation, RenameStepDraft};
use melyth_action_values::preference_values::batch_rename_form::BatchRenameFormWords;

use crate::popup::form_rows::{FormButton, FormOption, FormRow, FormSpec};
use crate::popup::popup_reply::PickedValue;

const DIALOG_WIDTH_POINTS: f32 = 400.0;
const SOURCE_KEY: &str = "batch_rename.source";
const DATA_TYPE_KEY: &str = "batch_rename.data_type";
const STEP_PREFIX: &str = "batch_rename.step.";
const CANCEL_KEY: &str = "batch_rename.cancel";
const CONFIRM_KEY: &str = "batch_rename.confirm";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BatchRenameAnswer {
    Cancel,
    Confirm,
}

impl BatchRenameAnswer {
    pub fn control_id(self) -> &'static str {
        match self {
            Self::Cancel => CANCEL_KEY,
            Self::Confirm => CONFIRM_KEY,
        }
    }

    pub fn of_control(control_id: &str) -> Option<BatchRenameAnswer> {
        [Self::Cancel, Self::Confirm].into_iter().find(|answer| answer.control_id() == control_id)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RenameField {
    Operation,
    Method,
    Name,
    Characters(StripCharacters),
    Part(StripPart),
    Find,
    FindsByExpression,
    Replace,
    ReplacesByExpression,
    MatchCase,
    CaseMethod,
    Remove,
    Add,
}

impl RenameField {
    pub const ALL: [RenameField; 16] = [
        Self::Operation,
        Self::Method,
        Self::Name,
        Self::Characters(StripCharacters::Space),
        Self::Characters(StripCharacters::Digit),
        Self::Characters(StripCharacters::Punct),
        Self::Part(StripPart::Start),
        Self::Part(StripPart::End),
        Self::Find,
        Self::FindsByExpression,
        Self::Replace,
        Self::ReplacesByExpression,
        Self::MatchCase,
        Self::CaseMethod,
        Self::Remove,
        Self::Add,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::Operation => "operation",
            Self::Method => "method",
            Self::Name => "name",
            Self::Characters(StripCharacters::Space) => "strips_spaces",
            Self::Characters(StripCharacters::Digit) => "strips_digits",
            Self::Characters(StripCharacters::Punct) => "strips_punctuation",
            Self::Part(StripPart::Start) => "strips_start",
            Self::Part(StripPart::End) => "strips_end",
            Self::Find => "find",
            Self::FindsByExpression => "finds_by_expression",
            Self::Replace => "replace",
            Self::ReplacesByExpression => "replaces_by_expression",
            Self::MatchCase => "match_case",
            Self::CaseMethod => "case_method",
            Self::Remove => "remove",
            Self::Add => "add",
        }
    }

    pub fn control_id(self, step: usize) -> String {
        format!("{STEP_PREFIX}{step}.{}", self.word())
    }

    pub fn of_control(control_id: &str) -> Option<(usize, RenameField)> {
        let (step, word) = control_id.strip_prefix(STEP_PREFIX)?.split_once('.')?;
        let field = Self::ALL.into_iter().find(|field| field.word() == word)?;

        Some((step.parse().ok()?, field))
    }
}

fn method_title(method: SetMethod) -> &'static str {
    match method {
        SetMethod::New => "New",
        SetMethod::Prefix => "Prefix",
        SetMethod::Suffix => "Suffix",
    }
}

fn part_title(part: StripPart) -> &'static str {
    match part {
        StripPart::Start => "Start",
        StripPart::End => "End",
    }
}

fn toggled<Choice: PartialEq>(chosen: &mut Vec<Choice>, choice: Choice, on: bool) {
    chosen.retain(|kept| *kept != choice);

    if on {
        chosen.push(choice);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct BatchRenameDraft {
    pub data_type: RenameDataType,
    pub source: RenameSource,
    pub steps: Vec<RenameStepDraft>,
}

impl BatchRenameDraft {
    pub fn of(data_type: RenameDataType) -> Self {
        Self { data_type, source: RenameSource::Select, steps: vec![RenameStepDraft::default()] }
    }

    pub fn action(&self) -> InterfaceAction {
        InterfaceAction::BatchRename {
            data_type: self.data_type,
            data_source: self.source,
            steps: self.steps.iter().map(RenameStepDraft::rename_step).collect(),
        }
    }

    pub fn refusals(&self, engine: &EngineSnapshot) -> Vec<Option<String>> {
        self.steps.iter().map(|step| engine.rename_step_refusal(&step.rename_step())).collect()
    }

    pub fn adopted(&mut self, control_id: &str, picked: &PickedValue) -> bool {
        match (control_id, picked) {
            (SOURCE_KEY, PickedValue::Choice(chosen)) => self.adopted_source(chosen),
            (DATA_TYPE_KEY, PickedValue::Choice(chosen)) => self.adopted_data_type(chosen),
            _ => match RenameField::of_control(control_id) {
                Some((step, field)) => self.adopted_field(step, field, picked),
                None => false,
            },
        }
    }

    fn adopted_source(&mut self, chosen: &str) -> bool {
        let words = BatchRenameFormWords::shown();

        self.source = if chosen == words.source_all { RenameSource::All } else { RenameSource::Select };

        true
    }

    fn adopted_data_type(&mut self, chosen: &str) -> bool {
        let targets = BatchRenameFormWords::shown().targets;
        let Some(data_type) = targets.iter().find(|target| target.id == chosen).and_then(|target| target.data_type)
        else {
            return false;
        };

        self.data_type = data_type;

        true
    }

    fn adopted_field(&mut self, index: usize, field: RenameField, picked: &PickedValue) -> bool {
        if index >= self.steps.len() {
            return false;
        }

        match field {
            RenameField::Add => self.steps.insert(index + 1, RenameStepDraft::default()),
            RenameField::Remove if self.steps.len() > 1 => {
                self.steps.remove(index);
            }
            RenameField::Remove => return false,
            _ => return adopted_step_field(&mut self.steps[index], field, picked),
        }

        true
    }

    pub fn form(&self, target_count: usize, refusals: &[Option<String>]) -> FormSpec {
        let words = BatchRenameFormWords::shown();
        let mut rows = self.target_rows(&words);

        for (index, step) in self.steps.iter().enumerate() {
            rows.push(FormRow::Separator);
            rows.extend(step_rows(index, step, refusals.get(index).cloned().flatten(), &words));
        }

        let count = u32::try_from(target_count).unwrap_or(u32::MAX);

        rows.push(FormRow::Separator);
        rows.push(FormRow::Text {
            text: BatchRenameFormWords::renamed_count_sentence(count, self.data_type.target_noun()),
            secondary: false,
        });
        rows.push(FormRow::Buttons {
            buttons: vec![
                closing_button(BatchRenameAnswer::Cancel, &words.cancel),
                closing_button(BatchRenameAnswer::Confirm, &words.confirm),
            ],
        });

        FormSpec { title: Some(words.title), rows, width_points: Some(DIALOG_WIDTH_POINTS) }
    }

    fn target_rows(&self, words: &BatchRenameFormWords) -> Vec<FormRow> {
        let source = match self.source {
            RenameSource::Select => &words.source_selected,
            RenameSource::All => &words.source_all,
        };
        let current = words.targets.iter().find(|target| target.data_type == Some(self.data_type));
        let options = words
            .targets
            .iter()
            .map(|target| FormOption {
                identifier: target.id.clone(),
                label: target.title.clone(),
                enabled: target.data_type.is_some(),
            })
            .collect();

        vec![
            segments(SOURCE_KEY.to_owned(), None, [words.source_selected.as_str(), words.source_all.as_str()], source),
            FormRow::Choice {
                key: DATA_TYPE_KEY.to_owned(),
                label: None,
                options,
                current: current.map(|target| target.id.clone()).unwrap_or_default(),
                segmented: false,
                enabled: true,
            },
        ]
    }
}

fn adopted_step_field(step: &mut RenameStepDraft, field: RenameField, picked: &PickedValue) -> bool {
    match (field, picked) {
        (RenameField::Operation, PickedValue::Choice(chosen)) => {
            let Some(operation) = RenameOperation::ALL.into_iter().find(|kind| kind.title() == chosen) else {
                return false;
            };

            step.operation = operation;
        }
        (RenameField::Method, PickedValue::Choice(chosen)) => {
            let Some(method) = SetMethod::ALL.into_iter().find(|kind| method_title(*kind) == chosen) else {
                return false;
            };

            step.set_method = method;
        }
        (RenameField::CaseMethod, PickedValue::Choice(chosen)) => {
            let Some(method) = CaseMethod::ALL.into_iter().find(|kind| kind.title() == chosen) else {
                return false;
            };

            step.case_method = method;
        }
        (RenameField::Name, PickedValue::Text(text)) => step.name = text.clone(),
        (RenameField::Find, PickedValue::Text(text)) => step.find = text.clone(),
        (RenameField::Replace, PickedValue::Text(text)) => step.replace = text.clone(),
        (RenameField::Characters(kind), PickedValue::Flag(on)) => toggled(&mut step.characters, kind, *on),
        (RenameField::Part(side), PickedValue::Flag(on)) => toggled(&mut step.part, side, *on),
        (RenameField::FindsByExpression, PickedValue::Flag(on)) => step.regex_find = *on,
        (RenameField::ReplacesByExpression, PickedValue::Flag(on)) => step.regex_replace = *on,
        (RenameField::MatchCase, PickedValue::Flag(on)) => step.match_case = *on,
        _ => return false,
    }

    true
}

fn closing_button(answer: BatchRenameAnswer, label: &str) -> FormButton {
    FormButton {
        key: answer.control_id().to_owned(),
        label: label.to_owned(),
        enabled: true,
        default: answer == BatchRenameAnswer::Confirm,
        closes: true,
        disabled_while: None,
    }
}

fn step_button(index: usize, field: RenameField, label: &str) -> FormButton {
    FormButton {
        key: field.control_id(index),
        label: label.to_owned(),
        enabled: true,
        default: false,
        closes: false,
        disabled_while: None,
    }
}

fn options_of<'title>(titles: impl IntoIterator<Item = &'title str>) -> Vec<FormOption> {
    titles
        .into_iter()
        .map(|title| FormOption { identifier: title.to_owned(), label: title.to_owned(), enabled: true })
        .collect()
}

fn segments<'title>(
    key: String,
    label: Option<&str>,
    titles: impl IntoIterator<Item = &'title str>,
    current: &str,
) -> FormRow {
    FormRow::Choice {
        key,
        label: label.map(str::to_owned),
        options: options_of(titles),
        current: current.to_owned(),
        segmented: true,
        enabled: true,
    }
}

fn text_field(index: usize, field: RenameField, label: &str, text: &str) -> FormRow {
    FormRow::TextField {
        key: field.control_id(index),
        label: Some(label.to_owned()),
        text: text.to_owned(),
        placeholder: None,
        enabled: true,
        focused: false,
        submits: None,
    }
}

fn toggle(index: usize, field: RenameField, label: &str, on: bool, enabled: bool) -> FormRow {
    FormRow::Toggle { key: field.control_id(index), label: label.to_owned(), on, enabled, arrives: None }
}

fn step_rows(
    index: usize,
    step: &RenameStepDraft,
    refusal: Option<String>,
    words: &BatchRenameFormWords,
) -> Vec<FormRow> {
    let mut rows = vec![FormRow::Choice {
        key: RenameField::Operation.control_id(index),
        label: Some(words.step_type.clone()),
        options: options_of(RenameOperation::ALL.map(RenameOperation::title)),
        current: step.operation.title().to_owned(),
        segmented: false,
        enabled: true,
    }];

    match step.operation {
        RenameOperation::Set => {
            rows.push(segments(
                RenameField::Method.control_id(index),
                Some(&words.method),
                SetMethod::ALL.map(method_title),
                method_title(step.set_method),
            ));
            rows.push(text_field(index, RenameField::Name, &words.name, &step.name));
        }
        RenameOperation::Strip => {
            rows.push(FormRow::Text { text: words.characters.clone(), secondary: true });
            rows.extend(StripCharacters::ALL.map(|kind| {
                toggle(index, RenameField::Characters(kind), kind.title(), step.characters.contains(&kind), true)
            }));
            rows.push(FormRow::Text { text: words.strip_from.clone(), secondary: true });
            rows.extend(
                StripPart::ALL.map(|side| {
                    toggle(index, RenameField::Part(side), part_title(side), step.part.contains(&side), true)
                }),
            );
        }
        RenameOperation::Replace => rows.extend(replace_rows(index, step, words)),
        RenameOperation::ChangeCase => rows.push(segments(
            RenameField::CaseMethod.control_id(index),
            Some(&words.convert_to),
            CaseMethod::ALL.map(CaseMethod::title),
            step.case_method.title(),
        )),
    }

    rows.extend(refusal.map(|text| FormRow::Text { text, secondary: false }));
    rows.push(FormRow::Buttons {
        buttons: vec![
            step_button(index, RenameField::Remove, &words.remove),
            step_button(index, RenameField::Add, &words.add),
        ],
    });

    rows
}

fn replace_rows(index: usize, step: &RenameStepDraft, words: &BatchRenameFormWords) -> Vec<FormRow> {
    vec![
        text_field(index, RenameField::Find, &words.find, &step.find),
        toggle(index, RenameField::FindsByExpression, &words.regular_expression_find, step.regex_find, true),
        text_field(index, RenameField::Replace, &words.replace, &step.replace),
        toggle(
            index,
            RenameField::ReplacesByExpression,
            &words.regular_expression_replace,
            step.regex_replace,
            step.regex_find,
        ),
        toggle(index, RenameField::MatchCase, &words.case_sensitive, step.match_case, true),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn keys(draft: &BatchRenameDraft) -> Vec<String> {
        draft.form(0, &[]).rows.iter().filter_map(|row| row.key().map(str::to_owned)).collect()
    }

    #[test]
    fn every_field_reads_back_from_its_control() {
        for field in RenameField::ALL {
            assert_eq!(RenameField::of_control(&field.control_id(3)), Some((3, field)));
        }

        assert_eq!(RenameField::of_control(CONFIRM_KEY), None);
    }

    #[test]
    fn a_step_shows_only_the_fields_of_its_kind() {
        let mut draft = BatchRenameDraft::of(RenameDataType::Object);
        let kind = PickedValue::Choice("Set Name".to_owned());

        assert!(draft.adopted(&RenameField::Operation.control_id(0), &kind));

        let shown = keys(&draft);

        assert!(shown.contains(&RenameField::Name.control_id(0)));
        assert!(!shown.contains(&RenameField::Find.control_id(0)));
    }

    #[test]
    fn the_last_step_cannot_be_removed() {
        let mut draft = BatchRenameDraft::of(RenameDataType::Object);

        assert!(!draft.adopted(&RenameField::Remove.control_id(0), &PickedValue::Pressed));
        assert!(draft.adopted(&RenameField::Add.control_id(0), &PickedValue::Pressed));
        assert_eq!(draft.steps.len(), 2);
        assert!(draft.adopted(&RenameField::Remove.control_id(0), &PickedValue::Pressed));
        assert_eq!(draft.steps.len(), 1);
    }

    #[test]
    fn a_kind_the_engine_cannot_rename_cannot_be_chosen() {
        let mut draft = BatchRenameDraft::of(RenameDataType::Object);

        assert!(!draft.adopted(DATA_TYPE_KEY, &PickedValue::Choice("BONE".to_owned())));
        assert!(draft.adopted(DATA_TYPE_KEY, &PickedValue::Choice("MESH".to_owned())));
        assert_eq!(draft.data_type, RenameDataType::Mesh);
    }

    #[test]
    fn an_expression_that_cannot_be_read_says_so_under_its_step() {
        let mut draft = BatchRenameDraft::of(RenameDataType::Object);

        draft.adopted(&RenameField::Add.control_id(0), &PickedValue::Pressed);

        let accepted = draft.form(1, &[None, None]).rows;
        let refused = draft.form(1, &[Some("missing )".to_owned()), None]).rows;
        let said = refused.iter().position(|row| matches!(row, FormRow::Text { text, .. } if text == "missing )"));
        let second_step = RenameField::Operation.control_id(1);
        let second_step = refused.iter().position(|row| row.key() == Some(second_step.as_str()));

        assert_eq!(refused.len(), accepted.len() + 1);
        assert!(said.is_some() && said < second_step, "the reason stands before the next step");
    }
}
