use melyth_interface_draw::area_drag::AreaDrag;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::spreadsheet_commands::SpreadsheetCommand;
use crate::hit_path::list_row_drop::ListRowDrop;
use crate::hit_path::shortcut_edit::ShortcutEdit;
use crate::image_editor::engine_request::ImageEditorCommand;
use crate::image_editor::image_editor_controls::ImageEditorPress;
use crate::layout::region_frame::RegionType;
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::media_editors::sequencer_preview_view::SequencerViewNavigation;
use crate::operations::cache_operator_site::CacheOperatorSite;
use crate::operations::editor_switch::EditorSwitch;
use crate::operations::menu_setting::MenuSetting;
use crate::operations::node_editor_operator::{NodeEditorOperator, NodeEditorViewOperation};
use crate::operations::node_group_modifier::NodeGroupModifier;
use crate::operations::node_tool_run::NodeToolRun;
use crate::operations::pose_asset_press::PoseAssetPress;
use crate::operations::properties_tab_id::tab_control_id;
use crate::operations::property_animation::PropertyAnimation;
use crate::operations::property_button_ids::{file_open_id, keyframe_decorator_id, unkey_decorator_id};
use crate::operations::row_operation::{
    ARRIVING_PREFIX, AppWindowOperation, CONTENTS_PREFIX, KeyframeEdit, MENU_PREFIX, POPOVER_PREFIX, PanelTemplate,
    RAMP_ADD_SUFFIX, RAMP_REMOVE_SUFFIX, RampEdit, TEMPLATE_PREFIX,
};
use crate::operations::shelf_pick::ShelfPick;
use crate::outliner::outliner_geometry::HeaderControl as OutlinerHeaderControl;
use crate::outliner::outliner_operator::OutlinerOperator;
use crate::panels::header_menu::HeaderMenu;
use crate::panels::list_site::{LIST_PREFIX, ListSite};
use crate::panels::modifier_command::ModifierCommand;
use crate::panels::properties_content::{ListRowOperator, StackKind};
use crate::panels::stack_operator::StackOperator;
use crate::reference_editor::reference_command::ReferenceCommand;
use crate::reference_editor::reference_header_press::ReferenceHeaderPress;
use crate::reference_editor::reference_sidebar_control::ReferenceSidebarControl;
use crate::region::property_field_menu::{copy_data_path_operator_id, unset_operator_id};
use crate::screen::region_control_ids::{region_flip_control_id, region_toggle_control_id, visible_tab_control_id};
use crate::text_editors::text_editors_operators::{ConsoleOperator, InfoOperator};
use crate::text_editors::text_operator_ids::TextOperator;
use crate::text_editors::view_flag::ViewFlag;
use crate::timeline::timeline_operators::TimelineOperation;
use crate::top_bar::top_bar_operation::TopBarOperation;
use crate::viewport_chrome::chrome_command::{ChromeCommand, ChromeMenu};
use crate::viewport_chrome::setting_path::SettingChange;
use crate::window_bars::status_bar_display::StatusBarDisplay;
use crate::window_bars::window_bar_operators::cancel_job_operator;
use crate::window_bars::workspace_operation::WorkspaceOperation;
use melyth_action_values::document::running_work_ids::JobId;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_screen_values::screen_layout::editor_kind::EditorKind;

pub const BUTTON_CONTEXT_MENU_ID: &str = "UI_MT_button_context_menu";

const EDITOR_TYPE_CONTROL: &str = "menu.editor_type";
pub const SHELF_OPERATOR_PREFIX: &str = "asset_shelf.";

const SHOW_EDITOR_PREFIX: &str = "show_editor.";

#[derive(Clone, Debug, PartialEq)]
pub enum PressedOperation {
    EditorTypeMenu,
    Chrome(ChromeCommand),
    OpenChoices { menu: ChromeMenu, choices: Vec<OperationChoice> },
    Setting(SettingChange),
    Animation(AnimationEditorCommand),
    AnimationPopover(AnimationPopover),
    AnimationSidebarTab(AnimationSidebarTab),
    Console(ConsoleOperator),
    Info(InfoOperator),
    Text(TextOperator),
    TextView(ViewFlag),
    NodeEditor(NodeEditorOperator),
    ReferenceEditor(ReferenceCommand),
    ReferenceHeader(ReferenceHeaderPress),
    ImageEditor(ImageEditorCommand),
    ImagePress(ImageEditorPress),
    Timeline(TimelineOperation),
    MediaEditor(MediaEditorOperator),
    MediaWidget(MediaWidgetPress),
    SequencerView(SequencerViewNavigation),
    Outliner(OutlinerOperator),
    OutlinerHeader(OutlinerHeaderControl),
    AreaDrag(AreaDrag),
    TopBar(TopBarOperation),
    Workspace(WorkspaceOperation),
    CancelJob { job: JobId },
    FileBrowser(FileBrowserCommand),
    Spreadsheet(SpreadsheetCommand),
    Operator { operator: OperatorId, choice: OperatorChoice },
    Template { template: PanelTemplate, choice: OperatorChoice },
    List(ListSite),
    ListPlaceholder { list: String },
    ListRow(ListRowOperator),
    ListRowDrop(ListRowDrop),
    Modifier(ModifierCommand),
    Stack(StackOperator),
    Cache(CacheOperatorSite),
    NodeEditorView(NodeEditorViewOperation),
    ReferenceSidebar(ReferenceSidebarControl),
    AppWindow(AppWindowOperation),
    Arriving { issue: String, label: String },
    Menu { menu: String },
    CollapsedMenus { editor_menus: String, menus: Vec<HeaderMenu> },
    Popover { panel: String },
    MenuContents { menu: String },
    RampStop { ramp: String, edit: RampEdit },
    FileOpen { kind: String, stack: StackKind, index: usize },
    Keyframe { path: String, edit: KeyframeEdit },
    PropertyAnimation { path: String, edit: PropertyAnimation },
    AssetShelf(ShelfPick),
    PoseAsset(PoseAssetPress),
    StatusBarDisplay(StatusBarDisplay),
    PropertyManual { path: String },
    UnsetProperty { path: String },
    CopyDataPath { path: String, with_root: bool },
    Shortcut(ShortcutEdit),
    PropertiesTab { tab: PropertiesTab },
    ShowEditor { area: i64, editor: EditorKind },
    SwitchEditor(EditorSwitch),
    RegionContextMenu { region: RegionType, at: RegionPoint },
    ButtonContextMenu { region: RegionType, at: RegionPoint, choices: Vec<OperationChoice> },
    ToggleAreaRegion { region: RegionType },
    FlipRegion { region: RegionType },
    ToggleVisibleTab { tab: PropertiesTab },
    MenuSetting(MenuSetting),
    NodeTool(NodeToolRun),
    NodeGroupModifier(NodeGroupModifier),
    InArea { area: i64, operation: Box<PressedOperation> },
}

impl PressedOperation {
    pub fn of_operator(operator: OperatorId) -> PressedOperation {
        PressedOperation::Operator { operator, choice: OperatorChoice::default() }
    }

    pub fn of_template(template: PanelTemplate) -> PressedOperation {
        PressedOperation::Template { template, choice: OperatorChoice::default() }
    }

    pub fn of_choice(operator: OperatorId, choice: OperatorChoice) -> PressedOperation {
        PressedOperation::Operator { operator, choice }
    }

    pub fn operator(&self) -> Option<OperatorId> {
        match self {
            PressedOperation::Operator { operator, .. } => Some(*operator),
            _ => None,
        }
    }

    pub fn template(&self) -> Option<PanelTemplate> {
        match self {
            PressedOperation::Template { template, .. } => Some(*template),
            _ => None,
        }
    }

    pub fn opens_editor_type_menu(&self) -> bool {
        matches!(self, PressedOperation::EditorTypeMenu)
    }

    pub fn control_id(&self) -> String {
        match self {
            PressedOperation::EditorTypeMenu => EDITOR_TYPE_CONTROL.to_owned(),
            PressedOperation::Chrome(command) => command.operator_id(),
            PressedOperation::OpenChoices { menu, .. } => menu.id(),
            PressedOperation::Setting(change) => change.operator_id(),
            PressedOperation::Animation(command) => command.operator_id(),
            PressedOperation::AnimationPopover(popover) => popover.control_id().to_owned(),
            PressedOperation::AnimationSidebarTab(tab) => tab.control_id(),
            PressedOperation::Console(operator) => operator.operator_id(),
            PressedOperation::Info(operator) => operator.operator_id(),
            PressedOperation::Text(operator) => operator.operator_id(),
            PressedOperation::TextView(flag) => flag.control_id().to_owned(),
            PressedOperation::NodeEditor(operator) => operator.operator_id(),
            PressedOperation::ReferenceEditor(command) => command.operator_id(),
            PressedOperation::ReferenceHeader(press) => press.control_id(),
            PressedOperation::ImageEditor(command) => command.operator_id(),
            PressedOperation::ImagePress(control) => control.operator_id(),
            PressedOperation::Timeline(operation) => operation.operator_id().to_owned(),
            PressedOperation::MediaEditor(operator) => operator.operator_id(),
            PressedOperation::MediaWidget(press) => press.control_id(),
            PressedOperation::SequencerView(navigation) => navigation.operator_id(),
            PressedOperation::Outliner(operator) => operator.operator_id(),
            PressedOperation::OutlinerHeader(control) => control.control_id().to_owned(),
            PressedOperation::AreaDrag(drag) => drag.operator_id(),
            PressedOperation::TopBar(operation) => operation.operator_id(),
            PressedOperation::Workspace(operation) => operation.operator_id(),
            PressedOperation::CancelJob { job } => cancel_job_operator(*job),
            PressedOperation::PropertiesTab { tab } => tab_control_id(tab.id()),
            PressedOperation::SwitchEditor(switch) => switch.control_id().to_owned(),
            PressedOperation::ShowEditor { area, editor } => format!("{SHOW_EDITOR_PREFIX}{editor:?}|{area}"),
            PressedOperation::FileBrowser(command) => command.operator_id(),
            PressedOperation::Spreadsheet(command) => command.operator_id(),
            PressedOperation::Operator { operator, choice } if choice.is_empty() => operator.idname().to_owned(),
            PressedOperation::Operator { operator, choice } => format!("{}.{}", operator.idname(), choice.text()),
            PressedOperation::Template { template, choice } if choice.is_empty() => {
                format!("{TEMPLATE_PREFIX}{}", template.name())
            }
            PressedOperation::Template { template, choice } => {
                format!("{TEMPLATE_PREFIX}{}.{}", template.name(), choice.text())
            }
            PressedOperation::List(site) => site.id(),
            PressedOperation::ListPlaceholder { list } => format!("{LIST_PREFIX}{list}"),
            PressedOperation::ListRow(row) => row.id(),
            PressedOperation::ListRowDrop(dropped) => dropped.id(),
            PressedOperation::Modifier(command) => command.id(),
            PressedOperation::Stack(operator) => operator.id(),
            PressedOperation::Cache(site) => site.id(),
            PressedOperation::NodeEditorView(operation) => operation.operator_id(),
            PressedOperation::ReferenceSidebar(control) => control.control_id(),
            PressedOperation::AppWindow(operation) => match operation.argument() {
                Some(argument) => format!("{}.{argument}", operation.name()),
                None => operation.name().to_owned(),
            },
            PressedOperation::Arriving { issue, label } => format!("{ARRIVING_PREFIX}{issue}.{label}"),
            PressedOperation::Menu { menu } => format!("{MENU_PREFIX}{menu}"),
            PressedOperation::CollapsedMenus { editor_menus, .. } => format!("{MENU_PREFIX}{editor_menus}"),
            PressedOperation::Popover { panel } => format!("{POPOVER_PREFIX}{panel}"),
            PressedOperation::MenuContents { menu } => format!("{CONTENTS_PREFIX}{menu}"),
            PressedOperation::RampStop { ramp, edit: RampEdit::AddStop } => format!("{ramp}{RAMP_ADD_SUFFIX}"),
            PressedOperation::RampStop { ramp, edit: RampEdit::RemoveStop } => format!("{ramp}{RAMP_REMOVE_SUFFIX}"),
            PressedOperation::FileOpen { kind, stack, index } => file_open_id(kind, *stack, *index),
            PressedOperation::Keyframe { path, edit: KeyframeEdit::Insert } => keyframe_decorator_id(path),
            PressedOperation::Keyframe { path, edit: KeyframeEdit::Delete } => unkey_decorator_id(path),
            PressedOperation::PropertyAnimation { path, edit } => edit.control_id(path),
            PressedOperation::PropertyManual { path } => {
                format!("{}|{path}", OperatorId::WM_DOC_VIEW_MANUAL_UI_CONTEXT.idname())
            }
            PressedOperation::UnsetProperty { path } => unset_operator_id(path),
            PressedOperation::CopyDataPath { path, with_root } => copy_data_path_operator_id(path, *with_root),
            PressedOperation::Shortcut(edit) => edit.control_id(),
            PressedOperation::AssetShelf(pick) => format!("{SHELF_OPERATOR_PREFIX}{}", pick.key()),
            PressedOperation::PoseAsset(press) => press.control_id(),
            PressedOperation::StatusBarDisplay(display) => display.path().to_owned(),
            PressedOperation::RegionContextMenu { .. } => OperatorId::SCREEN_REGION_CONTEXT_MENU.idname().to_owned(),
            PressedOperation::ButtonContextMenu { .. } => BUTTON_CONTEXT_MENU_ID.to_owned(),
            PressedOperation::ToggleAreaRegion { region } => region_toggle_control_id(*region),
            PressedOperation::FlipRegion { region } => region_flip_control_id(*region),
            PressedOperation::ToggleVisibleTab { tab } => visible_tab_control_id(*tab),
            PressedOperation::MenuSetting(setting) => setting.key.clone(),
            PressedOperation::NodeTool(tool) => tool.identifier.clone(),
            PressedOperation::NodeGroupModifier(group) => group.control_id(),
            PressedOperation::InArea { operation, .. } => operation.control_id(),
        }
    }

    pub fn widget_name(&self) -> String {
        match self {
            PressedOperation::Setting(change) => change.widget_name(),
            PressedOperation::Chrome(ChromeCommand::ChangeSetting { change }) => change.widget_name(),
            _ => self.control_id(),
        }
    }

    pub fn chrome_command(&self) -> Option<ChromeCommand> {
        match self {
            PressedOperation::Chrome(command) => Some(command.clone()),
            PressedOperation::Setting(change) => Some(ChromeCommand::ChangeSetting { change: change.clone() }),
            PressedOperation::AreaDrag(drag) => {
                Some(ChromeCommand::EditProfile { drag: drag.clone(), adjusts_last_operation: false })
            }
            _ => None,
        }
    }
}

impl From<ChromeCommand> for PressedOperation {
    fn from(command: ChromeCommand) -> Self {
        match command {
            ChromeCommand::ChangeSetting { change } => PressedOperation::Setting(change),
            other => PressedOperation::Chrome(other),
        }
    }
}

impl From<SettingChange> for PressedOperation {
    fn from(change: SettingChange) -> Self {
        PressedOperation::Setting(change)
    }
}

impl From<AnimationEditorCommand> for PressedOperation {
    fn from(command: AnimationEditorCommand) -> Self {
        PressedOperation::Animation(command)
    }
}

impl From<ConsoleOperator> for PressedOperation {
    fn from(operator: ConsoleOperator) -> Self {
        PressedOperation::Console(operator)
    }
}

impl From<InfoOperator> for PressedOperation {
    fn from(operator: InfoOperator) -> Self {
        PressedOperation::Info(operator)
    }
}

impl From<TextOperator> for PressedOperation {
    fn from(operator: TextOperator) -> Self {
        PressedOperation::Text(operator)
    }
}

impl From<NodeEditorOperator> for PressedOperation {
    fn from(operator: NodeEditorOperator) -> Self {
        PressedOperation::NodeEditor(operator)
    }
}

impl From<ReferenceCommand> for PressedOperation {
    fn from(command: ReferenceCommand) -> Self {
        PressedOperation::ReferenceEditor(command)
    }
}

impl From<ImageEditorPress> for PressedOperation {
    fn from(press: ImageEditorPress) -> Self {
        PressedOperation::ImagePress(press)
    }
}

impl From<ImageEditorCommand> for PressedOperation {
    fn from(command: ImageEditorCommand) -> Self {
        PressedOperation::ImageEditor(command)
    }
}

impl From<MediaEditorOperator> for PressedOperation {
    fn from(operator: MediaEditorOperator) -> Self {
        PressedOperation::MediaEditor(operator)
    }
}

impl From<SequencerViewNavigation> for PressedOperation {
    fn from(navigation: SequencerViewNavigation) -> Self {
        PressedOperation::SequencerView(navigation)
    }
}

impl From<OutlinerOperator> for PressedOperation {
    fn from(operator: OutlinerOperator) -> Self {
        PressedOperation::Outliner(operator)
    }
}

impl From<AreaDrag> for PressedOperation {
    fn from(drag: AreaDrag) -> Self {
        PressedOperation::AreaDrag(drag)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OperationChoice {
    pub option: ChoiceOption,
    pub operation: PressedOperation,
}
