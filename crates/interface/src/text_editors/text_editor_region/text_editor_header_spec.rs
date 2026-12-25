use std::collections::HashMap;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::panels::header_bars::BarOperation;
use crate::panels::row_look::RowLook;
use crate::text_editors::editor_header::HeaderSpec;
use crate::text_editors::syntax_support::supports_syntax_highlight;
use crate::text_editors::text_editor_region::TextEditorRegion;
use crate::text_editors::text_operator_ids::TextOperator;
use crate::text_editors::view_flag::ViewFlag;

const TEXT_SPACE: &str = "text_editor";
const TEXT_EDITOR_ICON: &str = "TEXT";
const INTERNAL_CAPTION: &str = "Text: Internal";
const TEXT_TEMPLATE: &str = "template.ID.text";
const UPDATE_SHADER: &str = "text.update_shader";
const RUN_SCRIPT: &str = "text.run_script";
const SHOWN_TEXT_PATHS: [&str; 2] = ["SpaceTextEditor.text", "Space.text"];
const TEXT_NAME_PATH: &str = "ID.name";
const MODIFIED_PATH: &str = "Text.is_modified";
const HIGHLIGHT_SUPPORTED_PATH: &str = "SpaceTextEditor.is_syntax_highlight_supported";
const VIEW_TOGGLES: [(&str, ViewFlag, &str, &str); 3] = [
    ("SpaceTextEditor.show_line_numbers", ViewFlag::LineNumbers, "LINENUMBERS_ON", "Line Numbers"),
    ("SpaceTextEditor.show_word_wrap", ViewFlag::WordWrap, "WORDWRAP_ON", "Word Wrap"),
    ("SpaceTextEditor.show_syntax_highlight", ViewFlag::SyntaxHighlight, "SYNTAX_ON", "Syntax Highlight"),
];

fn control_tooltip(title: &str, reason: Option<&str>) -> String {
    match reason {
        Some(said) => format!("{title}: {said}"),
        None => title.to_owned(),
    }
}

fn pressed(operation: PressedOperation, label: Option<String>, icon: &str, tooltip: String) -> BarOperation {
    BarOperation::Pressed { operation, label, icon: Some(icon.to_owned()), tooltip, look: None, enabled: true }
}

impl TextEditorRegion {
    pub(super) fn footer_caption(&self) -> Option<String> {
        let text = self.snapshot.text.as_ref()?;

        Some(match &text.file_path {
            Some(path) => format!("File: {path}"),
            None => INTERNAL_CAPTION.to_owned(),
        })
    }

    pub(super) fn browsed_texts(&self) -> Vec<OperationChoice> {
        self.snapshot
            .texts
            .iter()
            .map(|name| OperationChoice {
                option: ChoiceOption {
                    identifier: name.clone(),
                    label: name.clone(),
                    icon: Some("TEXT".to_owned()),
                    tooltip: None,
                    arrives: None,
                },
                operation: PressedOperation::Text(TextOperator::Show { name: name.clone() }),
            })
            .collect()
    }

    fn header_read(&self) -> HashMap<String, ShownValue> {
        let text = self.snapshot.text.as_ref();
        let mut read: HashMap<String, ShownValue> =
            SHOWN_TEXT_PATHS.iter().map(|path| ((*path).to_owned(), ShownValue::Flag(text.is_some()))).collect();

        read.insert(MODIFIED_PATH.to_owned(), ShownValue::Flag(false));
        read.insert(
            HIGHLIGHT_SUPPORTED_PATH.to_owned(),
            ShownValue::Flag(text.is_none_or(|shown| supports_syntax_highlight(&shown.name))),
        );

        if let Some(shown) = text {
            read.insert(TEXT_NAME_PATH.to_owned(), ShownValue::Text(shown.name.clone()));
        }

        read
    }

    fn header_operations(&self) -> HashMap<String, BarOperation> {
        let snapshot = &self.snapshot;
        let template = match &snapshot.text {
            Some(text) => BarOperation::Pressed {
                operation: PressedOperation::Text(TextOperator::Browse),
                label: Some(text.name.clone()),
                icon: Some(TEXT_EDITOR_ICON.to_owned()),
                tooltip: "Text data-block shown in this editor".to_owned(),
                look: Some(RowLook::PLAIN.menu().embossed()),
                enabled: true,
            },
            None => BarOperation::Each {
                operations: vec![
                    pressed(PressedOperation::Text(TextOperator::New), Some("New".to_owned()), "ADD", "New".to_owned()),
                    pressed(
                        PressedOperation::Text(TextOperator::Open),
                        Some("Open".to_owned()),
                        "FILEBROWSER",
                        "Open".to_owned(),
                    ),
                ],
            },
        };
        let run_tooltip = control_tooltip("Run Script", snapshot.needs_python.as_deref());
        let run = BarOperation::Pressed {
            operation: PressedOperation::Text(TextOperator::RunScript),
            label: None,
            icon: Some("PLAY".to_owned()),
            tooltip: run_tooltip,
            look: None,
            enabled: snapshot.runs_scripts,
        };
        let update = pressed(
            PressedOperation::Text(TextOperator::UpdateShader),
            None,
            "FILE_REFRESH",
            "Update Shader".to_owned(),
        );
        let mut operations = HashMap::from([
            (TEXT_TEMPLATE.to_owned(), template),
            (RUN_SCRIPT.to_owned(), run),
            (UPDATE_SHADER.to_owned(), update),
        ]);

        for (path, flag, icon, title) in VIEW_TOGGLES {
            let on = match flag {
                ViewFlag::LineNumbers => self.settings.shows_line_numbers,
                ViewFlag::WordWrap => self.settings.wraps_words,
                ViewFlag::SyntaxHighlight => self.settings.highlights_syntax,
            };
            let toggle = BarOperation::Pressed {
                operation: PressedOperation::TextView(flag),
                label: None,
                icon: Some(icon.to_owned()),
                tooltip: title.to_owned(),
                look: Some(RowLook::PLAIN.pressed(on)),
                enabled: true,
            };

            operations.insert(path.to_owned(), toggle);
        }

        operations
    }

    pub(super) fn header_spec(&self) -> HeaderSpec {
        HeaderSpec {
            read: self.header_read(),
            operations: self.header_operations(),
            ..HeaderSpec::plain(SpaceKind::Text, TEXT_SPACE, TEXT_EDITOR_ICON, self.shows_menus)
        }
    }
}
