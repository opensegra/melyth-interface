use melyth_engine_session::part_lists::{BoneCollectionTree, StrokeLayerLists};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, CurvePoints, PropertyControl, RampStop};
use std::collections::BTreeMap;

use crate::panels::custom_property_content::CustomPropertiesContent;
use crate::panels::keymap_rows::KeymapContent;
use crate::panels::matrix_rows::ShownMatrix;
use crate::panels::palette_rows::PaletteContent;
use crate::panels::panel_row::PanelLayout;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::studio_light_rows::InstalledLight;
use melyth_action_values::document::preferences::mapping_edits::{ColorRampOwner, CurveMappingOwner};
use melyth_action_values::document::preferences::profile_edits::ProfileOwner;
use melyth_action_values::rigging::line_style::data::LineStyleModifierStack;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::names::name_words::words_after;

pub const LIST_ROW_FAMILY: &str = "properties_list";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackKind {
    Modifier,
    ObjectConstraint,
    BoneConstraint,
    StripModifier,
    ShaderEffect,
    LineStyle(LineStyleModifierStack),
    StyleModule,
}

impl StackKind {
    pub fn id(self) -> &'static str {
        match self {
            StackKind::Modifier => "modifier",
            StackKind::ObjectConstraint => "constraint",
            StackKind::BoneConstraint => "bone_constraint",
            StackKind::StripModifier => "strip_modifier",
            StackKind::ShaderEffect => "shader_effect",
            StackKind::LineStyle(LineStyleModifierStack::Color) => "line_style_color",
            StackKind::LineStyle(LineStyleModifierStack::Alpha) => "line_style_alpha",
            StackKind::LineStyle(LineStyleModifierStack::Thickness) => "line_style_thickness",
            StackKind::LineStyle(LineStyleModifierStack::Geometry) => "line_style_geometry",
            StackKind::StyleModule => "style_module",
        }
    }

    pub fn of_id(id: &str) -> Option<Self> {
        [
            StackKind::Modifier,
            StackKind::ObjectConstraint,
            StackKind::BoneConstraint,
            StackKind::StripModifier,
            StackKind::ShaderEffect,
            StackKind::StyleModule,
        ]
        .into_iter()
        .chain(LineStyleModifierStack::ALL.map(StackKind::LineStyle))
        .find(|kind| kind.id() == id)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StackEntry {
    pub name: String,
    pub type_identifier: String,
    pub struct_name: String,
    pub path: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicsCard {
    pub kind: String,
    pub tab: String,
    pub struct_name: String,
    pub path: String,
    pub object_path: String,
    pub cache_slot: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PhysicsEnableButton {
    pub kind: String,
    pub holder_path: Option<String>,
    pub modifier_index: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ListContent {
    pub rows: Vec<String>,
    pub active: Option<usize>,
    pub arrival: Option<String>,
    pub checks: Vec<String>,
    pub icons: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum CurveWidgetOwner {
    #[default]
    Shown,
    Ramp(ColorRampOwner),
    Mapping(CurveMappingOwner),
    Profile(ProfileOwner),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct RampContent {
    pub control_id: String,
    pub owner: CurveWidgetOwner,
    pub stops: Vec<RampStop>,
    pub active: Option<usize>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurveContent {
    pub control_id: String,
    pub owner: CurveWidgetOwner,
    pub curves: Vec<CurvePoints>,
    pub active_curve: usize,
    pub view: [f32; 4],
}

#[derive(Clone, Debug, PartialEq)]
pub struct NodeInputContent {
    pub identifier: String,
    pub name: String,
    pub description: String,
    pub depth: usize,
    pub is_panel: bool,
    pub control: PropertyControl,
    pub shown: ShownValue,
    pub settable: bool,
    pub takes_attribute: bool,
    pub uses_attribute: bool,
    pub attribute_name: String,
    pub is_unused: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NodeWarningContent {
    pub icon: String,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeModifierContent {
    pub node_group: Option<String>,
    pub group_choices: Vec<String>,
    pub inputs: Vec<NodeInputContent>,
    pub outputs: Vec<(String, String, String)>,
    pub warnings_title: String,
    pub warnings: Vec<NodeWarningContent>,
    pub named_attributes: Vec<(String, String)>,
    pub attribute_names: Vec<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyframeDecorator {
    #[default]
    Plain,
    Animated,
    Keyed,
    Driven,
    Overridden,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SurfaceSocketContent {
    pub identifier: String,
    pub name: String,
    pub control: PropertyControl,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct NodeViewContent {
    pub owner: String,
    pub input: String,
    pub options: Vec<ChoiceOption>,
    pub sockets: Vec<SurfaceSocketContent>,
}

pub type ElementRoots = Vec<(String, String)>;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PropertiesContent {
    pub states: PanelStateContext,
    pub tables: Store<(String, String)>,
    pub owner_roots: Vec<(String, String)>,
    pub row_roots: Vec<(String, String)>,
    pub bare_paths: Vec<(String, String)>,
    pub data_block_names: Vec<(String, String)>,
    pub pointers: Vec<(String, String)>,
    pub repeated_rows: Vec<(String, Vec<ElementRoots>)>,
    pub animated_owners: Vec<(String, String)>,
    pub modifiers: Vec<StackEntry>,
    pub physics: Vec<PhysicsCard>,
    pub physics_buttons: Vec<PhysicsEnableButton>,
    pub object_constraints: Vec<StackEntry>,
    pub bone_constraints: Vec<StackEntry>,
    pub strip_modifiers: Vec<StackEntry>,
    pub shader_effects: Vec<StackEntry>,
    pub line_style_modifiers: Vec<(LineStyleModifierStack, Vec<StackEntry>)>,
    pub style_modules: Vec<StackEntry>,
    pub lists: BTreeMap<String, ListContent>,
    pub panel_roots: Vec<(String, String)>,
    pub hidden_rows: Vec<String>,
    pub pictures: Vec<(String, u64)>,
    pub ramps: Vec<(String, RampContent)>,
    pub curves: Vec<(String, CurveContent)>,
    pub texture_users: Vec<(String, String)>,
    pub chosen_texture_user: Option<String>,
    pub local_values: Vec<(String, ShownValue)>,
    pub computed_texts: Vec<(String, String)>,
    pub node_modifiers: Vec<(usize, NodeModifierContent)>,
    pub node_views: Vec<NodeViewContent>,
    pub decorators: Vec<(String, KeyframeDecorator)>,
    pub data_block_choices: Vec<(String, Vec<ChoiceOption>)>,
    pub custom_properties: Vec<CustomPropertiesContent>,
    pub picture_metadata: Vec<(String, String)>,
    pub palette: Option<PaletteContent>,
    pub keymap: Option<KeymapContent>,
    pub studio_lights: Vec<InstalledLight>,
    pub exporter_panels: Vec<PanelLayout>,
    pub importer_panels: Vec<PanelLayout>,
    pub parent_inverse: Option<ShownMatrix>,
    pub stroke_layers: Option<StrokeLayerLists>,
    pub bone_collections: Option<BoneCollectionTree>,
}

impl PropertiesContent {
    pub fn table_of<'tab>(&'tab self, tab: &'tab str) -> &'tab str {
        self.tables.by_id(tab.to_owned()).map_or(tab, |(_, table)| table.as_str())
    }

    pub fn root_of(&self, family: &str, owner: &str) -> Option<&str> {
        let qualified = format!("{family}:{owner}");

        self.owner_roots
            .iter()
            .find(|(key, _)| *key == qualified)
            .or_else(|| self.owner_roots.iter().find(|(key, _)| key == owner))
            .map(|(_, root)| root.as_str())
    }

    pub fn row_root_of(&self, path: &str) -> Option<&str> {
        self.row_roots.iter().find(|(row, _)| row == path).map(|(_, root)| root.as_str())
    }

    pub fn bare_path_of(&self, family: &str, identifier: &str) -> Option<&str> {
        let qualified = format!("{family}:{identifier}");

        self.bare_paths.iter().find(|(key, _)| *key == qualified).map(|(_, path)| path.as_str())
    }

    pub fn data_block_name_of(&self, family: &str) -> Option<&str> {
        self.data_block_names.iter().find(|(key, _)| key == family).map(|(_, path)| path.as_str())
    }

    pub fn pointer_of(&self, family: &str) -> Option<&str> {
        self.pointers.iter().find(|(key, _)| key == family).map(|(_, path)| path.as_str())
    }

    pub fn elements_of(&self, panel_id: &str) -> &[ElementRoots] {
        self.repeated_rows.iter().find(|(key, _)| key == panel_id).map_or(&[], |(_, elements)| elements.as_slice())
    }

    pub fn of_element(&self, roots: &ElementRoots) -> PropertiesContent {
        PropertiesContent {
            states: self.states.clone(),
            tables: self.tables.clone(),
            owner_roots: roots.iter().chain(&self.owner_roots).cloned().collect(),
            data_block_names: self.data_block_names.clone(),
            data_block_choices: self.data_block_choices.clone(),
            hidden_rows: self.hidden_rows.clone(),
            decorators: self.decorators.clone(),
            ..PropertiesContent::default()
        }
    }

    pub fn animated_owner_of(&self, subject: &str) -> Option<&str> {
        self.animated_owners.iter().find(|(key, _)| key == subject).map(|(_, owner)| owner.as_str())
    }

    pub fn panel_root_of(&self, panel_id: &str) -> Option<&str> {
        self.panel_roots.iter().find(|(key, _)| key == panel_id).map(|(_, root)| root.as_str())
    }

    pub fn picture_of(&self, family: &str) -> Option<u64> {
        self.pictures.iter().find(|(key, _)| key == family).map(|(_, picture)| *picture)
    }

    pub fn ramp_of(&self, key: &str) -> Option<&RampContent> {
        self.ramps.iter().find(|(found, _)| found == key).map(|(_, ramp)| ramp)
    }

    pub fn curve_of(&self, key: &str) -> Option<&CurveContent> {
        self.curves.iter().find(|(found, _)| found == key).map(|(_, curve)| curve)
    }

    pub fn computed_text_of(&self, key: &str) -> Option<&str> {
        self.computed_texts.iter().find(|(found, _)| found == key).map(|(_, text)| text.as_str())
    }

    pub fn node_modifier_of(&self, index: usize) -> Option<&NodeModifierContent> {
        self.node_modifiers.iter().find(|(found, _)| *found == index).map(|(_, listed)| listed)
    }

    pub fn data_block_choices_of(&self, family: &str) -> Option<&[ChoiceOption]> {
        self.data_block_choices.iter().find(|(found, _)| found == family).map(|(_, options)| options.as_slice())
    }

    pub fn node_view_of(&self, owner: &str, input: &str) -> Option<&NodeViewContent> {
        self.node_views.iter().find(|view| view.owner == owner && view.input == input)
    }

    pub fn decorator_of(&self, path: &str) -> KeyframeDecorator {
        self.decorators.iter().find(|(found, _)| found == path).map_or(KeyframeDecorator::Plain, |(_, state)| *state)
    }

    pub fn list(&self, id: &str) -> Option<&ListContent> {
        self.lists.get(id)
    }

    pub fn add_list(&mut self, (key, list): (String, ListContent)) {
        self.lists.entry(key).or_insert(list);
    }

    pub fn add_lists(&mut self, lists: impl IntoIterator<Item = (String, ListContent)>) {
        for added in lists {
            self.add_list(added);
        }
    }

    pub fn stack(&self, kind: StackKind) -> &[StackEntry] {
        match kind {
            StackKind::Modifier => &self.modifiers,
            StackKind::ObjectConstraint => &self.object_constraints,
            StackKind::BoneConstraint => &self.bone_constraints,
            StackKind::StripModifier => &self.strip_modifiers,
            StackKind::ShaderEffect => &self.shader_effects,
            StackKind::LineStyle(stack) => self
                .line_style_modifiers
                .iter()
                .find(|(listed, _)| *listed == stack)
                .map_or(&[], |(_, entries)| entries.as_slice()),
            StackKind::StyleModule => &self.style_modules,
        }
    }
}

pub const LIST_ROW_PREFIX: &str = "properties_list.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListRowOperator {
    pub list: String,
    pub index: usize,
}

impl ListRowOperator {
    pub fn id(&self) -> String {
        format!("{LIST_ROW_PREFIX}{}.{}", self.list, self.index)
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::of_rest(words_after(id, &[LIST_ROW_FAMILY], '.')?)
    }

    pub fn of_rest(rest: &str) -> Option<Self> {
        let (list, index) = rest.rsplit_once('.')?;

        Some(Self { list: list.to_owned(), index: index.parse().ok()? })
    }
}
