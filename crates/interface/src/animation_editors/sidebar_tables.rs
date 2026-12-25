use std::collections::{BTreeSet, HashMap};

use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::PanelLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tabs, property_paths_of, region_layout_of};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_editor_paths::{ACTION_RANGE_ROOT, EDITOR_PATH_WORD, SLOT_ROOT};
use crate::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use crate::animation_editors::editor_property::{ActionRangeField, EditorProperty};

pub const GRAPH_VIEW_TAB: &str = "sidebar.graph.view";
pub const DOPE_SHEET_ACTION_TAB: &str = "sidebar.dopesheet.action";
pub const VIEW_PANEL: &str = "GRAPH_PT_view";
pub const ACTION_PANEL: &str = "DOPESHEET_PT_action";
pub const ACTION_PROPERTIES_PANEL: &str = "DOPESHEET_PT_custom_props_action";
pub const SLOT_PANEL: &str = "DOPESHEET_PT_action_slot";

const ACTIVE_ACTION_READ: &str = "context.active_action";
const ACTIVE_SLOT_READ: &str = "ActionSlots.active";
const OWNER_ROOTS: [(&str, &str); 3] =
    [("SpaceGraphEditor", EDITOR_PATH_WORD), ("Action", ACTION_RANGE_ROOT), ("ActionSlot", SLOT_ROOT)];

fn tabs_of(editor: AnimationEditorKind) -> &'static [&'static str] {
    match editor {
        AnimationEditorKind::Graph => &[GRAPH_VIEW_TAB],
        AnimationEditorKind::DopeSheet => &[DOPE_SHEET_ACTION_TAB],
        AnimationEditorKind::Drivers | AnimationEditorKind::NonlinearAnimation => &[],
    }
}

fn editor_property_value(snapshot: &AnimationEditorsSnapshot, property: EditorProperty) -> Option<ShownValue> {
    let action = snapshot.sidebar.action_range.as_ref();

    match property {
        EditorProperty::ShowCursor => Some(ShownValue::Flag(snapshot.display.show_cursor)),
        EditorProperty::CursorFrame => Some(ShownValue::Whole(snapshot.current_frame.round() as i64)),
        EditorProperty::CursorValue => Some(ShownValue::Real(f64::from(snapshot.cursor_value))),
        EditorProperty::ActionRange(ActionRangeField::Manual) => action.map(|range| ShownValue::Flag(range.manual)),
        EditorProperty::ActionRange(ActionRangeField::Start) => {
            action.map(|range| ShownValue::Real(f64::from(range.start)))
        }
        EditorProperty::ActionRange(ActionRangeField::End) => {
            action.map(|range| ShownValue::Real(f64::from(range.end)))
        }
        EditorProperty::ActionRange(ActionRangeField::Cyclic) => action.map(|range| ShownValue::Flag(range.cyclic)),
        EditorProperty::SlotName => snapshot.sidebar.slot.as_ref().map(|slot| ShownValue::Text(slot.name.clone())),
        _ => None,
    }
}

#[derive(Clone, Debug, Default)]
pub struct SidebarTables {
    definitions: Vec<PanelDefinition>,
    properties: Vec<(String, EditorProperty)>,
}

pub struct TabledPanels {
    pub panels: Vec<PanelLayout>,
    pub values: HashMap<String, ShownValue>,
}

impl SidebarTables {
    pub fn of_editor(editor: AnimationEditorKind) -> Self {
        let content = PropertiesContent {
            owner_roots: OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())).collect(),
            ..PropertiesContent::default()
        };
        let definitions = panels_of_tabs(tabs_of(editor), &content);
        let properties = property_paths_of(&definitions)
            .into_iter()
            .filter_map(|path| EditorProperty::of_path(&path).map(|property| (path, property)))
            .collect();

        Self { definitions, properties }
    }

    pub fn tabled_panels(&self, snapshot: &AnimationEditorsSnapshot, toggled: &BTreeSet<String>) -> TabledPanels {
        let owned = &snapshot.sidebar.action_properties;
        let mut live: HashMap<String, LiveProperty> = self
            .properties
            .iter()
            .filter_map(|(path, property)| {
                let shown = editor_property_value(snapshot, *property)?;

                Some((path.clone(), LiveProperty { value: shown, control: None, settable: true, arrives: None }))
            })
            .collect();

        live.extend(owned.live.iter().map(|(path, property)| (path.clone(), property.clone())));

        let mut values: HashMap<String, ShownValue> =
            live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();

        values.insert(ACTIVE_ACTION_READ.to_owned(), ShownValue::Flag(snapshot.sidebar.action_range.is_some()));
        values.insert(ACTIVE_SLOT_READ.to_owned(), ShownValue::Flag(snapshot.sidebar.slot.is_some()));

        let opened: HashMap<String, bool> = self
            .definitions
            .iter()
            .map(|definition| (definition.id.clone(), definition.closed_at_first == toggled.contains(&definition.id)))
            .collect();
        let definitions: Vec<PanelDefinition> = self
            .definitions
            .iter()
            .map(|panel| if panel.id == ACTION_PROPERTIES_PANEL { owned.filled_panel(panel) } else { panel.clone() })
            .collect();
        let layout = region_layout_of(&definitions, &opened, &live, &values, &PanelStateContext::default());

        TabledPanels { panels: layout.panels.into_vec(), values }
    }
}
