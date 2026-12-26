use std::collections::{BTreeSet, HashMap};
use std::sync::LazyLock;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::raster::DisplayChannels;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::fields::panel_field::PanelField;
use crate::node_editor::node_area_options::NodeAreaOptions;
use crate::node_editor::node_editor_snapshot::{NodeEditorKind, NodeEditorSnapshot};
use crate::node_editor::node_sidebar_tab::SidebarTab;
use crate::node_editor::node_value_path::{NodeValuePath, ViewOption};
use crate::node_editor::sidebar_template_rows::TemplateRows;
use crate::operations::row_operation::PanelTemplate;
use crate::panels::panel_definition::PanelDefinition;
use crate::panels::panel_row::{PanelLayout, PanelRow, RegionLayout};
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::properties_content::PropertiesContent;
use crate::region::live_property::LiveProperty;
use crate::region::tab_layout::{panels_of_tabs, region_layout_of};

pub const NODE_TAB: &str = "sidebar.node.node";
pub const TOOL_TAB: &str = "sidebar.node.tool";
pub const VIEW_TAB: &str = "sidebar.node.view";
pub const OPTIONS_TAB: &str = "sidebar.node.options";
pub const GROUP_TAB: &str = "sidebar.node.group";
pub const GENERIC_PANEL: &str = "NODE_PT_active_node_generic";
pub const PROPERTIES_PANEL: &str = "NODE_PT_active_node_properties";
pub const TEXTURE_MAPPING_PANEL: &str = "NODE_PT_texture_mapping";
pub const CUSTOM_PROPERTIES_PANEL: &str = "NODE_PT_active_node_custom_properties";
pub const QUALITY_PANEL: &str = "NODE_PT_quality";
pub const GROUP_PANEL: &str = "NODE_PT_node_tree_properties";
pub const ANNOTATION_PANEL: &str = "NODE_PT_annotation";
pub const COMPOSITOR_DEVICE_PATH: &str = "scene.render.compositor_device";
pub const COMPOSITOR_PRECISION_PATH: &str = "scene.render.compositor_precision";

const OWNER_ROOTS: [(&str, &str); 11] = [
    ("SpaceNodeEditor", "view"),
    ("SpaceClipEditor", "view"),
    ("Node", "node"),
    ("TexMapping", "node.texture_mapping"),
    ("RenderSettings", "scene.render"),
    ("ToolSettings", "scene.tool_settings"),
    ("ID", "group"),
    ("AssetMetaData", "group"),
    ("NodeTree", "group"),
    ("GeometryNodeTree", "group"),
    ("CompositorNodeTree", "group"),
];
const ACTIVE_NODE_READ: &str = "context.active_node";
const SPACE_READ: &str = "context.space_data";
const SPACE_TYPE_READ: &str = "Space.type";
pub const NODE_SPACE: &str = "NODE_EDITOR";
const TREE_TYPE_READ: &str = "SpaceNodeEditor.tree_type";
const NODE_TREE_READ: &str = "SpaceNodeEditor.node_tree";
const EDIT_TREE_READ: &str = "SpaceNodeEditor.edit_tree";
const EMBEDDED_READ: &str = "ID.is_embedded_data";
const ENGINE_READ: &str = "render.engine";
const TEXTURE_MAPPING_READ: &str = "Node.texture_mapping";
const TEXTURE_MAPPED_NODES: [&str; 11] = [
    "ShaderNodeTexBrick",
    "ShaderNodeTexChecker",
    "ShaderNodeTexEnvironment",
    "ShaderNodeTexGabor",
    "ShaderNodeTexGradient",
    "ShaderNodeTexImage",
    "ShaderNodeTexMagic",
    "ShaderNodeTexNoise",
    "ShaderNodeTexSky",
    "ShaderNodeTexVoronoi",
    "ShaderNodeTexWave",
];
const ALL_TABS: [&str; 5] = [NODE_TAB, TOOL_TAB, VIEW_TAB, OPTIONS_TAB, GROUP_TAB];
const NODE_WIDTH_MINIMUM: f64 = 40.0;
const NODE_WIDTH_MAXIMUM: f64 = 700.0;
const LARGEST_MAGNITUDE: f64 = 1.0e9;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SidebarField {
    NodeName,
    NodeLabel,
    NodeUsesCustomColour,
    NodeCustomColour,
    NodeShowsOptions,
    NodeMuted,
    NodeWarningPropagation,
    CompositorDevice,
    CompositorPrecision,
    GroupName,
    GroupDescription,
    GroupColourTag,
    GroupNodeWidth,
    GroupShowsManagePanel,
    GroupIsModifier,
    GroupIsTool,
    GroupIsStripModifier,
    View(ViewOption),
}

const NODE_FIELDS: [(&str, SidebarField); 7] = [
    ("name", SidebarField::NodeName),
    ("label", SidebarField::NodeLabel),
    ("use_custom_color", SidebarField::NodeUsesCustomColour),
    ("color", SidebarField::NodeCustomColour),
    ("show_options", SidebarField::NodeShowsOptions),
    ("mute", SidebarField::NodeMuted),
    ("warning_propagation", SidebarField::NodeWarningPropagation),
];
const QUALITY_FIELDS: [(&str, SidebarField); 2] = [
    ("compositor_device", SidebarField::CompositorDevice),
    ("compositor_precision", SidebarField::CompositorPrecision),
];
const GROUP_FIELDS: [(&str, SidebarField); 8] = [
    ("name", SidebarField::GroupName),
    ("description", SidebarField::GroupDescription),
    ("color_tag", SidebarField::GroupColourTag),
    ("default_group_node_width", SidebarField::GroupNodeWidth),
    ("show_modifier_manage_panel", SidebarField::GroupShowsManagePanel),
    ("is_modifier", SidebarField::GroupIsModifier),
    ("is_tool", SidebarField::GroupIsTool),
    ("is_strip_modifier", SidebarField::GroupIsStripModifier),
];
const PROPAGATION_CHOICES: [(&str, &str); 4] =
    [("ALL", "All Messages"), ("ERRORS_AND_WARNINGS", "Errors and Warnings"), ("ERRORS", "Errors"), ("NONE", "None")];
const DEVICE_CHOICES: [(&str, &str); 2] = [("CPU", "CPU"), ("GPU", "GPU")];
const PRECISION_CHOICES: [(&str, &str); 2] = [("AUTO", "Auto"), ("FULL", "Full")];

static NODE_SIDEBAR_TABLES: LazyLock<NodeSidebarTables> = LazyLock::new(NodeSidebarTables::read);

pub struct SidebarContent {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
}

struct TabledPanel {
    definition: PanelDefinition,
    fields: HashMap<String, SidebarField>,
}

struct NodeSidebarTables {
    panels: Vec<TabledPanel>,
}

enum ResolvedRow {
    Shown(String, LiveProperty),
    Dropped,
}

struct SidebarFacts<'facts> {
    snapshot: &'facts NodeEditorSnapshot,
    options: &'facts NodeAreaOptions,
}

fn tab_key(tab: SidebarTab) -> &'static str {
    match tab {
        SidebarTab::Node => NODE_TAB,
        SidebarTab::Tool => TOOL_TAB,
        SidebarTab::View => VIEW_TAB,
        SidebarTab::Options => OPTIONS_TAB,
        SidebarTab::Group => GROUP_TAB,
    }
}

fn panel_reads(snapshot: &NodeEditorSnapshot) -> [(&'static str, ShownValue); 9] {
    let active = snapshot.active_node();
    let texture_mapped = active.is_some_and(|node| TEXTURE_MAPPED_NODES.contains(&node.idname.as_str()));

    [
        (ACTIVE_NODE_READ, ShownValue::Flag(active.is_some())),
        (ENGINE_READ, ShownValue::Choice(snapshot.render_engine.identifier().to_owned())),
        (TEXTURE_MAPPING_READ, if texture_mapped { ShownValue::Flag(true) } else { ShownValue::Missing }),
        (SPACE_READ, ShownValue::Flag(true)),
        (TREE_TYPE_READ, ShownValue::Choice(snapshot.kind.tree_type().to_owned())),
        (NODE_TREE_READ, ShownValue::Flag(snapshot.tree.is_some())),
        (EDIT_TREE_READ, ShownValue::Flag(snapshot.group.is_some())),
        (EMBEDDED_READ, ShownValue::Flag(false)),
        (SPACE_TYPE_READ, ShownValue::Choice(NODE_SPACE.to_owned())),
    ]
}

fn field_of(panel_id: &str, path: &str) -> Option<SidebarField> {
    let fields: &[(&str, SidebarField)] = match panel_id {
        GENERIC_PANEL => &NODE_FIELDS,
        QUALITY_PANEL => &QUALITY_FIELDS,
        GROUP_PANEL => &GROUP_FIELDS,
        _ => {
            return match NodeValuePath::parse(path) {
                Some(NodeValuePath::View(option)) => Some(SidebarField::View(option)),
                _ => None,
            };
        }
    };

    let identifier = path.rsplit('.').next().unwrap_or(path);

    fields.iter().find(|(name, _)| *name == identifier).map(|(_, field)| *field)
}

fn collect_fields(panel_id: &str, rows: &[PanelRow], fields: &mut HashMap<String, SidebarField>) {
    for row in rows {
        match row {
            PanelRow::Property { field, .. } => {
                if let Some(found) = field_of(panel_id, field.path()) {
                    fields.insert(field.path().to_owned(), found);
                }
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. } => collect_fields(panel_id, children, fields),
            _ => {}
        }
    }
}

fn choices_of(entries: &[(&str, &str)]) -> Vec<ChoiceOption> {
    entries
        .iter()
        .map(|(identifier, label)| ChoiceOption {
            identifier: (*identifier).to_owned(),
            label: (*label).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}

fn shown_property(shown: ShownValue, control: Option<PropertyControl>, settable: bool) -> LiveProperty {
    LiveProperty { value: shown, control, settable, arrives: None }
}

fn unvalued_property() -> LiveProperty {
    LiveProperty { value: ShownValue::Missing, control: None, settable: false, arrives: None }
}

fn group_path(kind: &str, property: &str) -> String {
    NodeValuePath::Group { kind: kind.to_owned(), property: property.to_owned() }.to_path()
}

fn node_property_path(node: i32, kind: &str, name: &str) -> String {
    NodeValuePath::Property { node, kind: kind.to_owned(), name: name.to_owned() }.to_path()
}

fn shown(path: String, read: ShownValue, control: Option<PropertyControl>, settable: bool) -> Option<ResolvedRow> {
    Some(ResolvedRow::Shown(path, shown_property(read, control, settable)))
}

fn view_row(table_path: &str, option: ViewOption, options: &NodeAreaOptions) -> Option<ResolvedRow> {
    let path = table_path.to_owned();
    let backdrop_shown = options.shows_backdrop;

    match option {
        ViewOption::Backdrop => shown(path, ShownValue::Flag(backdrop_shown), None, true),
        ViewOption::BackdropChannels => {
            let channels = DisplayChannels::ALL
                .iter()
                .map(|channel| ChoiceOption {
                    identifier: channel.word().to_owned(),
                    label: channel.title().to_owned(),
                    icon: None,
                    tooltip: None,
                    arrives: None,
                })
                .collect();

            shown(
                path,
                ShownValue::Choice(options.backdrop_channels.word().to_owned()),
                Some(PropertyControl::Choice { options: channels, expanded: false }),
                backdrop_shown,
            )
        }
        ViewOption::BackdropZoom => shown(
            path,
            ShownValue::Real(f64::from(options.backdrop_zoom)),
            Some(PropertyControl::Number {
                minimum: 0.01,
                maximum: 100.0,
                step: 1.0,
                precision: 2,
                unit: None,
                soft_range: None,
            }),
            backdrop_shown,
        ),
        ViewOption::BackdropOffset => shown(
            path,
            ShownValue::Reals(options.backdrop_offset.iter().map(|part| f64::from(*part)).collect()),
            Some(PropertyControl::Vector {
                length: 2,
                minimum: -LARGEST_MAGNITUDE,
                maximum: LARGEST_MAGNITUDE,
                precision: 3,
                unit: None,
            }),
            backdrop_shown,
        ),
        _ => Some(ResolvedRow::Shown(path, unvalued_property())),
    }
}

fn resolved_row(table_path: &str, field: SidebarField, facts: &SidebarFacts) -> Option<ResolvedRow> {
    let snapshot = facts.snapshot;
    let node = snapshot.active_node();
    let group = snapshot.group.as_ref();
    let settings = snapshot.compositor_settings.as_ref();

    match field {
        SidebarField::NodeName => {
            let node = node?;

            shown(
                NodeValuePath::Name { node: node.identifier }.to_path(),
                ShownValue::Text(node.name.clone()),
                None,
                true,
            )
        }
        SidebarField::NodeLabel => {
            let node = node?;

            shown(
                NodeValuePath::Label { node: node.identifier }.to_path(),
                ShownValue::Text(node.label.clone()),
                None,
                true,
            )
        }
        SidebarField::NodeUsesCustomColour => {
            let node = node?;

            shown(
                NodeValuePath::UseCustomColour { node: node.identifier }.to_path(),
                ShownValue::Flag(node.custom_colour.is_some()),
                Some(PropertyControl::Toggle),
                true,
            )
        }
        SidebarField::NodeCustomColour => {
            let node = node?;
            let colour = node.custom_colour.unwrap_or_else(|| node.drawn_header_colour());

            shown(
                NodeValuePath::CustomColour { node: node.identifier }.to_path(),
                ShownValue::Reals(vec![f64::from(colour.red), f64::from(colour.green), f64::from(colour.blue)]),
                Some(PropertyControl::Colour { has_alpha: false }),
                node.custom_colour.is_some(),
            )
        }
        SidebarField::NodeShowsOptions => {
            let node = node?;

            shown(
                node_property_path(node.identifier, "boolean", "show_options"),
                ShownValue::Flag(node.show_options),
                Some(PropertyControl::Toggle),
                true,
            )
        }
        SidebarField::NodeMuted => {
            let node = node?;

            shown(
                node_property_path(node.identifier, "boolean", "mute"),
                ShownValue::Flag(node.muted),
                Some(PropertyControl::Toggle),
                true,
            )
        }
        SidebarField::NodeWarningPropagation => {
            let node = node?;
            let Some(propagation) =
                node.warning_propagation.as_ref().filter(|_| snapshot.kind != NodeEditorKind::Shader)
            else {
                return Some(ResolvedRow::Dropped);
            };

            shown(
                node_property_path(node.identifier, "menu", "warning_propagation"),
                ShownValue::Choice(propagation.clone()),
                Some(PropertyControl::Choice { options: choices_of(&PROPAGATION_CHOICES), expanded: false }),
                true,
            )
        }
        SidebarField::CompositorDevice => {
            let settings = settings?;

            shown(
                COMPOSITOR_DEVICE_PATH.to_owned(),
                ShownValue::Choice(settings.device.clone()),
                Some(PropertyControl::Choice { options: choices_of(&DEVICE_CHOICES), expanded: false }),
                true,
            )
        }
        SidebarField::CompositorPrecision => {
            let settings = settings?;
            if settings.device != "GPU" {
                return Some(ResolvedRow::Dropped);
            }

            shown(
                COMPOSITOR_PRECISION_PATH.to_owned(),
                ShownValue::Choice(settings.precision.clone()),
                Some(PropertyControl::Choice { options: choices_of(&PRECISION_CHOICES), expanded: false }),
                true,
            )
        }
        SidebarField::GroupName => {
            shown(group_path("text", "name"), ShownValue::Text(group?.name.clone()), Some(PropertyControl::Text), true)
        }
        SidebarField::GroupDescription => shown(
            group_path("text", "description"),
            ShownValue::Text(group?.description.clone()),
            Some(PropertyControl::Text),
            true,
        ),
        SidebarField::GroupColourTag => {
            let group = group?;
            let tags = group
                .color_tag_choices
                .iter()
                .map(|choice| ChoiceOption {
                    identifier: choice.identifier.clone(),
                    label: choice.name.clone(),
                    icon: None,
                    tooltip: None,
                    arrives: None,
                })
                .collect();

            shown(
                group_path("choice", "color_tag"),
                ShownValue::Choice(group.color_tag.clone()),
                Some(PropertyControl::Choice { options: tags, expanded: false }),
                true,
            )
        }
        SidebarField::GroupNodeWidth => shown(
            group_path("float", "default_group_node_width"),
            ShownValue::Real(group?.default_node_width),
            Some(PropertyControl::Number {
                minimum: NODE_WIDTH_MINIMUM,
                maximum: NODE_WIDTH_MAXIMUM,
                step: 1.0,
                precision: 0,
                unit: None,
                soft_range: None,
            }),
            true,
        ),
        SidebarField::GroupShowsManagePanel | SidebarField::GroupIsModifier | SidebarField::GroupIsTool => {
            let group = group?;
            if !group.is_geometry {
                return Some(ResolvedRow::Dropped);
            }

            let (property, flag, settable) = match field {
                SidebarField::GroupShowsManagePanel => {
                    ("show_modifier_manage_panel", group.shows_manage_panel, group.is_modifier)
                }
                SidebarField::GroupIsModifier => ("is_modifier", group.is_modifier, true),
                _ => ("is_tool", group.is_tool, true),
            };

            shown(group_path("boolean", property), ShownValue::Flag(flag), Some(PropertyControl::Toggle), settable)
        }
        SidebarField::GroupIsStripModifier => {
            let group = group?;
            if !group.is_compositor {
                return Some(ResolvedRow::Dropped);
            }

            let path = group_path("boolean", "is_strip_modifier");

            shown(path, ShownValue::Flag(group.is_strip_modifier), Some(PropertyControl::Toggle), true)
        }
        SidebarField::View(option) => view_row(table_path, option, facts.options),
    }
}

fn template_of(rows: &[PanelRow]) -> Option<PanelTemplate> {
    match rows {
        [PanelRow::Operator { operation, .. }] => operation.template(),
        [PanelRow::Tooltip { children, .. }] => template_of(children),
        _ => None,
    }
}

fn annotation_definition(
    panel: &TabledPanel,
    facts: &SidebarFacts,
    live: &mut HashMap<String, LiveProperty>,
) -> PanelDefinition {
    let annotation = &facts.snapshot.annotation;

    live.extend(annotation.live.iter().map(|(path, property)| (path.clone(), property.clone())));

    panels_of_tabs(&[panel.definition.tab.as_str()], &annotation.content)
        .into_iter()
        .find(|found| found.id == panel.definition.id)
        .unwrap_or_else(|| panel.definition.clone())
}

impl NodeSidebarTables {
    fn read() -> Self {
        let content = PropertiesContent {
            owner_roots: OWNER_ROOTS.iter().map(|(owner, root)| ((*owner).to_owned(), (*root).to_owned())).collect(),
            ..PropertiesContent::default()
        };
        let panels = panels_of_tabs(&ALL_TABS, &content)
            .into_iter()
            .map(|definition| {
                let mut fields = HashMap::new();

                collect_fields(&definition.id, &definition.header, &mut fields);
                collect_fields(&definition.id, &definition.body, &mut fields);

                TabledPanel { definition, fields }
            })
            .collect();

        Self { panels }
    }

    fn closed_at_first(&self) -> BTreeSet<String> {
        self.panels
            .iter()
            .filter(|panel| panel.definition.closed_at_first)
            .map(|panel| panel.definition.id.clone())
            .collect()
    }

    fn shown_definitions(
        &self,
        tab: SidebarTab,
        facts: &SidebarFacts,
        live: &mut HashMap<String, LiveProperty>,
    ) -> Vec<PanelDefinition> {
        let key = tab_key(tab);

        self.panels
            .iter()
            .filter(|panel| panel.definition.tab == key)
            .map(|panel| {
                if panel.definition.id == ANNOTATION_PANEL {
                    return annotation_definition(panel, facts, live);
                }
                if panel.definition.id == CUSTOM_PROPERTIES_PANEL {
                    let shown = &facts.snapshot.active_node_properties;

                    live.extend(shown.live.iter().map(|(path, property)| (path.clone(), property.clone())));

                    return shown.filled_panel(&panel.definition);
                }

                PanelDefinition {
                    header: resolved_rows(&panel.definition.header, panel, facts, live),
                    body: resolved_rows(&panel.definition.body, panel, facts, live),
                    ..panel.definition.clone()
                }
            })
            .collect()
    }
}

fn resolved_rows(
    rows: &[PanelRow],
    panel: &TabledPanel,
    facts: &SidebarFacts,
    live: &mut HashMap<String, LiveProperty>,
) -> Vec<PanelRow> {
    for row in rows {
        collect_resolved(row, panel, facts, live);
    }

    let mut resolved = rows.to_vec();

    resolve_fields(&mut resolved, panel, facts);

    resolved
}

fn resolve_fields(rows: &mut Vec<PanelRow>, panel: &TabledPanel, facts: &SidebarFacts) {
    rows.retain_mut(|row| match row {
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Split { children, .. }
        | PanelRow::Shown { children, .. } => {
            resolve_fields(children, panel, facts);
            true
        }
        PanelRow::Property { field, .. } => match panel.fields.get(field.path()) {
            None => true,
            Some(found) => match resolved_row(field.path(), *found, facts) {
                None | Some(ResolvedRow::Dropped) => false,
                Some(ResolvedRow::Shown(path, _)) => {
                    *field = PanelField::of(path);
                    true
                }
            },
        },
        _ => true,
    });
}

fn collect_resolved(
    row: &PanelRow,
    panel: &TabledPanel,
    facts: &SidebarFacts,
    resolved: &mut HashMap<String, LiveProperty>,
) {
    match row {
        PanelRow::Property { field, .. } => match panel.fields.get(field.path()) {
            Some(found) => {
                if let Some(ResolvedRow::Shown(path, property)) = resolved_row(field.path(), *found, facts) {
                    resolved.insert(path, property);
                }
            }
            None => {
                resolved.insert(field.path().to_owned(), unvalued_property());
            }
        },
        PanelRow::Row { children, .. }
        | PanelRow::Column { children, .. }
        | PanelRow::Split { children, .. }
        | PanelRow::Boxed { children }
        | PanelRow::Shown { children, .. } => {
            for child in children {
                collect_resolved(child, panel, facts, resolved);
            }
        }
        _ => {}
    }
}

fn with_template_rows(panels: &mut [PanelLayout], facts: &SidebarFacts, values: &mut HashMap<String, ShownValue>) {
    let mut rows = TemplateRows { values };

    for panel in panels.iter_mut() {
        let expanded = match template_of(&panel.body) {
            Some(PanelTemplate::NodeInputs) => {
                facts.snapshot.active_node().map(|node| rows.node_input_rows(node, &facts.snapshot.references))
            }
            Some(PanelTemplate::Icon) => Some(rows.tool_rows(facts.options)),
            _ => None,
        };

        if let Some(expanded) = expanded {
            panel.body = expanded;
        }
    }
}

pub fn panels_closed_at_first() -> BTreeSet<String> {
    NODE_SIDEBAR_TABLES.closed_at_first()
}

pub fn tab_is_shown(tab: SidebarTab, snapshot: &NodeEditorSnapshot) -> bool {
    match tab {
        SidebarTab::Node | SidebarTab::Tool | SidebarTab::View => true,
        SidebarTab::Group => snapshot.group.is_some(),
        SidebarTab::Options => snapshot.kind == NodeEditorKind::Compositor,
    }
}

pub fn sidebar_content(
    snapshot: &NodeEditorSnapshot,
    tab: SidebarTab,
    options: &NodeAreaOptions,
    closed: &BTreeSet<String>,
) -> SidebarContent {
    let facts = SidebarFacts { snapshot, options };
    let mut live = HashMap::new();
    let definitions = NODE_SIDEBAR_TABLES.shown_definitions(tab, &facts, &mut live);
    let mut values: HashMap<String, ShownValue> =
        live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();

    values.extend(panel_reads(snapshot).map(|(path, shown)| (path.to_owned(), shown)));

    let opened: HashMap<String, bool> =
        definitions.iter().map(|definition| (definition.id.clone(), !closed.contains(&definition.id))).collect();
    let mut layout = region_layout_of(&definitions, &opened, &live, &values, &PanelStateContext::default());

    with_template_rows(&mut layout.panels, &facts, &mut values);

    if let (SidebarTab::Group, Some(group)) = (tab, snapshot.group.as_ref()) {
        let mut rows = TemplateRows { values: &mut values };
        let after_group = layout.panels.position_of_name(GROUP_PANEL).map_or(layout.panels.len(), |at| at + 1);

        if let Some(sockets) = rows.group_sockets_panel(group, &snapshot.references, closed) {
            layout.panels.insert(after_group, sockets);
        }
    }

    SidebarContent { layout, values }
}
