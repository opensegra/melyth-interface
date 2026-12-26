use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::outliner::outliner_operator::{COLUMN_COUNT, OutlinerColumn, OutlinerOperator};
use crate::outliner::outliner_row_value::{RowValue, ValueColumn};
use melyth_action_values::data_keys::DataKey;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum OutlinerRowKind {
    Scene,
    StoredRow,
    ViewLayer,
    SceneCollection,
    Collection,
    Object,
    ObjectData,
    Pose,
    Bone,
    BoneCollection,
    Constraint,
    Reference,
    Skeleton,
    FileRoot,
    DataBlockGroup,
    DataBlock,
    Library,
    OverrideBase,
    OverrideProperty,
    PathLabel,
    RnaStruct,
    RnaProperty,
    RnaArrayElement,
    #[default]
    Other,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CollapsedIcon {
    pub icon: String,
    pub count: usize,
    pub holds_active: bool,
    pub is_data: bool,
    pub member: String,
    pub tooltip: String,
    pub members: Vec<ChoiceOption>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowUsers {
    pub shown_users: usize,
    pub fake_user: Option<bool>,
    pub orphan: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ShownOutlinerRow {
    pub id: String,
    pub name: String,
    pub icon: String,
    pub depth: u32,
    pub has_children: bool,
    pub expanded: bool,
    pub selected: bool,
    pub active: bool,
    pub kind: OutlinerRowKind,
    pub restrictions: [Option<bool>; COLUMN_COUNT],
    pub editing_mode: Option<bool>,
    pub highlighted: bool,
    pub faded: bool,
    pub collapsed_icons: Vec<CollapsedIcon>,
    pub users: Option<RowUsers>,
    pub locked: Option<bool>,
    pub renamable: bool,
    pub tooltip: Option<String>,
    pub value: Option<RowValue>,
    pub warning: Option<String>,
    pub reads: Vec<DataKey>,
}

impl ShownOutlinerRow {
    pub fn restriction(&self, column: OutlinerColumn) -> Option<bool> {
        self.restrictions[column.index()]
    }

    pub fn set_restriction(&mut self, column: OutlinerColumn, restricted: Option<bool>) {
        self.restrictions[column.index()] = restricted;
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RestrictionColumns {
    pub shown: [bool; COLUMN_COUNT],
    pub shows_mode: bool,
    pub shows_users: bool,
    pub value_column: ValueColumn,
    pub shows_warning: bool,
}

impl RestrictionColumns {
    pub fn shows(&self, column: OutlinerColumn) -> bool {
        self.shown[column.index()]
    }

    pub fn none() -> Self {
        Self {
            shown: [false; COLUMN_COUNT],
            shows_mode: false,
            shows_users: false,
            value_column: ValueColumn::Absent,
            shows_warning: false,
        }
    }

    pub fn valued(value_column: ValueColumn, shows_warning: bool) -> Self {
        Self { value_column, shows_warning, ..Self::none() }
    }
}

impl Default for RestrictionColumns {
    fn default() -> Self {
        let mut shown = [false; COLUMN_COUNT];

        for column in [OutlinerColumn::Exclude, OutlinerColumn::Hide, OutlinerColumn::DisableInRenders] {
            shown[column.index()] = true;
        }

        Self { shown, ..Self::none() }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct OutlinerDisplayShown {
    pub id: String,
    pub title: String,
    pub icon: String,
    pub arrives: Option<String>,
}

impl Default for OutlinerDisplayShown {
    fn default() -> Self {
        Self {
            id: "viewLayer".to_owned(),
            title: "View Layer".to_owned(),
            icon: "RENDER_RESULT".to_owned(),
            arrives: None,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlinerHeaderShown {
    pub shows_search: bool,
    pub search_arrives: Option<String>,
    pub shows_filter_popover: bool,
    pub filter_arrives: Option<String>,
    pub is_filtered: bool,
    pub shows_type_filter: bool,
    pub type_filter_on: bool,
    pub type_kind: Option<ChoiceOption>,
    pub type_choices: Vec<ChoiceOption>,
    pub shows_new_collection: bool,
    pub shows_purge: bool,
    pub shows_edit_menu: bool,
    pub override_form: Option<String>,
    pub active_keying_set: Option<String>,
    pub keying_sets: Vec<ChoiceOption>,
}

pub const OVERRIDE_FORM_PROPERTIES: &str = "PROPERTIES";
pub const OVERRIDE_FORM_HIERARCHIES: &str = "HIERARCHIES";

pub fn override_form_choices() -> Vec<ChoiceOption> {
    [(OVERRIDE_FORM_PROPERTIES, "Properties"), (OVERRIDE_FORM_HIERARCHIES, "Hierarchies")]
        .into_iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: identifier.to_owned(),
            label: label.to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

#[derive(Clone, Debug, PartialEq)]
pub enum FilterEntryControl {
    Heading,
    Toggle { on: bool },
    Choice { chosen: String, options: Vec<ChoiceOption> },
    Arrives { id: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct FilterEntry {
    pub key: String,
    pub label: String,
    pub control: FilterEntryControl,
    pub enabled: bool,
    pub tooltip: Option<String>,
    pub operator: Option<OutlinerOperator>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlinerMessage {
    pub title: String,
    pub detail: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpenChange {
    pub path: String,
    pub open: Option<bool>,
}

impl StoredBlock for ShownOutlinerRow {
    type Key = String;

    fn store_key(&self) -> String {
        self.id.clone()
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OutlinerSnapshot {
    pub display: OutlinerDisplayShown,
    pub displays: Vec<OutlinerDisplayShown>,
    pub header: OutlinerHeaderShown,
    pub filter_entries: Vec<FilterEntry>,
    pub rows: Store<ShownOutlinerRow>,
    pub columns: RestrictionColumns,
    pub message: Option<OutlinerMessage>,
    pub footnote: Option<String>,
    pub rename_target: Option<String>,
    pub locks_arrows: bool,
    pub open_changes: Vec<OpenChange>,
    pub scroll_to: Option<String>,
    pub tree_selection_unsynced: bool,
}
