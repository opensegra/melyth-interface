use melyth_action_values::operator_connection::OperatorId;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use crate::data_browsers::file_browser_commands::parse_operator as parse_file_browser_operator;
use crate::data_browsers::spreadsheet_commands::parse_operator as parse_spreadsheet_operator;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::sequencer_preview_view::SequencerViewNavigation;
use crate::operations::cache_operator_site::{CACHE_FAMILY, CacheOperatorSite};
use crate::operations::editor_switch::EditorSwitch;
use crate::operations::node_editor_operator::{NodeEditorOperator, NodeEditorViewOperation};
use crate::operations::properties_tab_id::parse_properties_tab;
use crate::operations::property_button_ids::{
    DECORATOR_FAMILY, FILE_OPEN_FAMILY, decorated_path_of, file_open_of_rest, keyframe_verb, unkey_verb,
};
use crate::operations::row_operation::{
    ARRIVING_FAMILY, AppWindowOperation, CONTENTS_FAMILY, FAMILY_SEPARATOR, KeyframeEdit, MENU_FAMILY, POPOVER_FAMILY,
    PanelTemplate, RAMP_ADD_WORD, RAMP_REMOVE_WORD, RampEdit, TEMPLATE_FAMILY,
};
use crate::outliner::outliner_operator::OutlinerOperator;
use crate::panels::list_site::{LIST_FAMILY, ListSite};
use crate::panels::modifier_command::{MODIFIER_FAMILY, ModifierCommand};
use crate::panels::properties_content::{LIST_ROW_FAMILY, ListRowOperator};
use crate::panels::stack_operator::{STACK_FAMILY, StackOperator};
use crate::reference_editor::reference_command::ReferenceCommand;
use crate::reference_editor::reference_sidebar_control::{ReferenceSidebarControl, SIDEBAR_PREFIX};
use crate::text_editors::text_editors_operators::{ConsoleOperator, InfoOperator};
use crate::text_editors::text_operator_ids::TextOperator;
use crate::timeline::timeline_operators::TimelineOperation;
use melyth_action_values::operator_connection::choice::OperatorChoice;

impl PressedOperation {
    pub fn parsed(control_id: &str) -> Option<PressedOperation> {
        let (family, rest) = control_id.split_once(FAMILY_SEPARATOR).unwrap_or((control_id, ""));
        let by_family = match family {
            LIST_FAMILY => ListSite::of_rest(rest)
                .map(PressedOperation::List)
                .or_else(|| Some(PressedOperation::ListPlaceholder { list: rest.to_owned() })),
            LIST_ROW_FAMILY => ListRowOperator::of_rest(rest).map(PressedOperation::ListRow),
            MODIFIER_FAMILY => ModifierCommand::of_rest(rest).map(PressedOperation::Modifier),
            STACK_FAMILY => StackOperator::of_rest(rest).map(PressedOperation::Stack),
            CACHE_FAMILY => CacheOperatorSite::of_rest(rest).map(PressedOperation::Cache),
            TEMPLATE_FAMILY => template_of(rest),
            ARRIVING_FAMILY => arriving_of(rest),
            MENU_FAMILY => Some(PressedOperation::Menu { menu: rest.to_owned() }),
            POPOVER_FAMILY => Some(PressedOperation::Popover { panel: rest.to_owned() }),
            CONTENTS_FAMILY => Some(PressedOperation::MenuContents { menu: rest.to_owned() }),
            FILE_OPEN_FAMILY => file_open_of_rest(rest).map(|(kind, stack, index)| PressedOperation::FileOpen {
                kind: kind.to_owned(),
                stack,
                index,
            }),
            DECORATOR_FAMILY => decorated_path_of(rest, keyframe_verb())
                .map(|path| PressedOperation::Keyframe { path: path.to_owned(), edit: KeyframeEdit::Insert })
                .or_else(|| {
                    decorated_path_of(rest, unkey_verb())
                        .map(|path| PressedOperation::Keyframe { path: path.to_owned(), edit: KeyframeEdit::Delete })
                }),
            _ => None,
        };
        let candidates = [
            by_family,
            parse_ramp_stop(control_id),
            AnimationEditorCommand::from_operator_id(control_id).ok().map(PressedOperation::Animation),
            AnimationSidebarTab::parse(control_id).map(PressedOperation::AnimationSidebarTab),
            control_id
                .strip_prefix(SIDEBAR_PREFIX)
                .and_then(ReferenceSidebarControl::parsed)
                .map(PressedOperation::ReferenceSidebar),
            NodeEditorOperator::parse(control_id).map(PressedOperation::NodeEditor),
            NodeEditorViewOperation::parse(control_id).map(PressedOperation::NodeEditorView),
            TextOperator::parse(control_id).map(PressedOperation::Text),
            ConsoleOperator::parse(control_id).map(PressedOperation::Console),
            InfoOperator::parse(control_id).map(PressedOperation::Info),
            ReferenceCommand::parse(control_id).map(PressedOperation::ReferenceEditor),
            TimelineOperation::parse(control_id).map(PressedOperation::Timeline),
            parse_operator_operation(control_id),
            AppWindowOperation::named(control_id).map(PressedOperation::AppWindow),
            parse_file_browser_operator(control_id).map(PressedOperation::FileBrowser),
            parse_spreadsheet_operator(control_id).map(PressedOperation::Spreadsheet),
            MediaEditorOperator::parse(control_id).map(PressedOperation::MediaEditor),
            SequencerViewNavigation::parse(control_id).map(PressedOperation::SequencerView),
            OutlinerOperator::parse(control_id).map(PressedOperation::Outliner),
            EditorSwitch::parse(control_id).map(PressedOperation::SwitchEditor),
            parse_properties_tab(control_id).map(|tab| PressedOperation::PropertiesTab { tab }),
        ];

        candidates.into_iter().flatten().find(|operation| operation.control_id() == control_id)
    }
}

fn template_of(named: &str) -> Option<PressedOperation> {
    let mut end = named.len();

    loop {
        let candidate = &named[..end];

        if let Some(template) = PanelTemplate::named(candidate) {
            let rest = named[end..].strip_prefix('.').unwrap_or_default();

            return Some(PressedOperation::Template { template, choice: OperatorChoice::parse_choice(rest) });
        }

        end = candidate.rfind('.')?;
    }
}

fn parse_ramp_stop(control_id: &str) -> Option<PressedOperation> {
    let (ramp, word) = control_id.rsplit_once(FAMILY_SEPARATOR)?;
    let edit = match word {
        RAMP_ADD_WORD => RampEdit::AddStop,
        RAMP_REMOVE_WORD => RampEdit::RemoveStop,
        _ => return None,
    };

    Some(PressedOperation::RampStop { ramp: ramp.to_owned(), edit })
}

fn arriving_of(rest: &str) -> Option<PressedOperation> {
    let (issue, label) = rest.split_once('.')?;

    Some(PressedOperation::Arriving { issue: issue.to_owned(), label: label.to_owned() })
}

fn parse_operator_operation(control_id: &str) -> Option<PressedOperation> {
    let mut end = control_id.len();

    loop {
        let candidate = &control_id[..end];

        if let Some(operator) = OperatorId::from_idname(candidate) {
            let rest = control_id[end..].strip_prefix('.').unwrap_or_default();

            return Some(PressedOperation::of_choice(operator, OperatorChoice::parse_choice(rest)));
        }

        end = candidate.rfind('.')?;
    }
}
