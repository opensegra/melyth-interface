use melyth_interface_draw::layout_tree::ChoiceOption;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TypedValueKind {
    Text,
    Whole,
    Real,
    Reals,
}

#[derive(Clone, Debug, PartialEq)]
pub enum RowValueShown {
    Flag { path: String, on: bool },
    Typed { path: String, text: String, kind: TypedValueKind },
    Chosen { path: String, chosen: String, options: Vec<ChoiceOption> },
    Note { text: String, alerts: bool },
    OverrideEditable { system_override: bool },
}

#[derive(Clone, Debug, PartialEq)]
pub struct RowValue {
    pub shown: RowValueShown,
    pub settable: bool,
    pub tooltip: Option<String>,
}

impl RowValue {
    pub fn noted(text: &str, alerts: bool) -> Self {
        RowValue { shown: RowValueShown::Note { text: text.to_owned(), alerts }, settable: false, tooltip: None }
    }

    pub fn editable(system_override: bool) -> Self {
        RowValue { shown: RowValueShown::OverrideEditable { system_override }, settable: true, tooltip: None }
    }

    pub fn property_path(&self) -> Option<&str> {
        match &self.shown {
            RowValueShown::Flag { path, .. }
            | RowValueShown::Typed { path, .. }
            | RowValueShown::Chosen { path, .. } => Some(path),
            RowValueShown::Note { .. } | RowValueShown::OverrideEditable { .. } => None,
        }
    }

    pub fn shown_text(&self) -> &str {
        match &self.shown {
            RowValueShown::Typed { text, .. } | RowValueShown::Note { text, .. } => text,
            RowValueShown::Chosen { chosen, options, .. } => options
                .iter()
                .find(|option| option.identifier == *chosen)
                .map_or(chosen.as_str(), |option| option.label.as_str()),
            RowValueShown::Flag { .. } | RowValueShown::OverrideEditable { .. } => "",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ValueColumn {
    Absent,
    EditableToggle,
    PropertyCell,
}

impl ValueColumn {
    pub fn is_absent(self) -> bool {
        self == ValueColumn::Absent
    }
}
