#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SocketSideWord {
    Input,
    Output,
}

impl SocketSideWord {
    fn word(self) -> &'static str {
        match self {
            Self::Input => "input",
            Self::Output => "output",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum HeaderField {
    NodeTree,
    DataBlockName,
    DataBlockFakeUser,
    MaterialSlot,
    ShaderKind,
    GeometryContext,
    LineStyleUseNodes,
    TextureKind,
    TextureUseNodes,
}

impl HeaderField {
    const ALL: [HeaderField; 9] = [
        Self::NodeTree,
        Self::DataBlockName,
        Self::DataBlockFakeUser,
        Self::MaterialSlot,
        Self::ShaderKind,
        Self::GeometryContext,
        Self::LineStyleUseNodes,
        Self::TextureKind,
        Self::TextureUseNodes,
    ];

    fn word(self) -> &'static str {
        match self {
            Self::NodeTree => "node_tree",
            Self::DataBlockName => "data_block.name",
            Self::DataBlockFakeUser => "data_block.use_fake_user",
            Self::MaterialSlot => "material_slot",
            Self::ShaderKind => "shader_type",
            Self::GeometryContext => "geometry_nodes_type",
            Self::LineStyleUseNodes => "use_nodes",
            Self::TextureKind => "texture_type",
            Self::TextureUseNodes => "texture.use_nodes",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ViewOption {
    Snap,
    Overlays,
    Annotations,
    WireColours,
    ContextPath,
    RerouteLabels,
    Timings,
    NamedAttributes,
    Previews,
    PreviewShape,
    Backdrop,
    BackdropChannels,
    BackdropZoom,
    BackdropOffset,
    Gizmo,
    ActiveNodeGizmo,
    Tool,
}

impl ViewOption {
    pub const ALL: [ViewOption; 17] = [
        Self::Snap,
        Self::Overlays,
        Self::Annotations,
        Self::WireColours,
        Self::ContextPath,
        Self::RerouteLabels,
        Self::Timings,
        Self::NamedAttributes,
        Self::Previews,
        Self::PreviewShape,
        Self::Backdrop,
        Self::BackdropChannels,
        Self::BackdropZoom,
        Self::BackdropOffset,
        Self::Gizmo,
        Self::ActiveNodeGizmo,
        Self::Tool,
    ];

    pub fn word(self) -> &'static str {
        match self {
            Self::Snap => "use_snap",
            Self::Overlays => "show_overlays",
            Self::Annotations => "show_annotation",
            Self::WireColours => "show_wire_colors",
            Self::ContextPath => "show_context_path",
            Self::RerouteLabels => "show_reroute_auto_labels",
            Self::Timings => "show_timing",
            Self::NamedAttributes => "show_named_attributes",
            Self::Previews => "show_previews",
            Self::PreviewShape => "preview_shape",
            Self::Backdrop => "show_backdrop",
            Self::BackdropChannels => "backdrop_channels",
            Self::BackdropZoom => "backdrop_zoom",
            Self::BackdropOffset => "backdrop_offset",
            Self::Gizmo => "show_gizmo",
            Self::ActiveNodeGizmo => "show_gizmo_active_node",
            Self::Tool => "tool",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum NodeValuePath {
    Socket { node: i32, side: SocketSideWord, kind: String, socket: String },
    Property { node: i32, kind: String, name: String },
    Name { node: i32 },
    Label { node: i32 },
    UseCustomColour { node: i32 },
    CustomColour { node: i32 },
    ItemSetting { node: i32, kind: String, list: String, property: String },
    Group { kind: String, property: String },
    Interface { is_panel: bool, kind: String, property: String, identifier: String },
    Scene { path: String },
    Header(HeaderField),
    View(ViewOption),
}

const NODE_PREFIX: &str = "node.";
const HEADER_PREFIX: &str = "header.";
const VIEW_PREFIX: &str = "view.";
const ITEMS_PREFIX: &str = "items.";
const GROUP_PREFIX: &str = "group.";
const INTERFACE_PREFIX: &str = "interface.";
const NODE_WORD: &str = "node";
const HEADER_WORD: &str = "header";
const VIEW_WORD: &str = "view";
const ITEMS_WORD: &str = "items";
const GROUP_WORD: &str = "group";
const INTERFACE_WORD: &str = "interface";
const SCENE_WORD: &str = "scene";

fn parse_node_path(rest: &str) -> Option<NodeValuePath> {
    let mut parts = rest.splitn(4, '.');
    let node: i32 = parts.next()?.parse().ok()?;
    let field = parts.next()?;

    match field {
        "name" => Some(NodeValuePath::Name { node }),
        "label" => Some(NodeValuePath::Label { node }),
        "use_custom_color" => Some(NodeValuePath::UseCustomColour { node }),
        "color" => Some(NodeValuePath::CustomColour { node }),
        "input" | "output" | "property" => {
            let kind = parts.next()?.to_owned();
            let named = parts.next()?.to_owned();
            if named.is_empty() {
                return None;
            }

            Some(match field {
                "property" => NodeValuePath::Property { node, kind, name: named },
                "input" => NodeValuePath::Socket { node, side: SocketSideWord::Input, kind, socket: named },
                _ => NodeValuePath::Socket { node, side: SocketSideWord::Output, kind, socket: named },
            })
        }
        _ => None,
    }
}

fn parse_items_path(rest: &str) -> Option<NodeValuePath> {
    let mut parts = rest.splitn(4, '.');
    let node: i32 = parts.next()?.parse().ok()?;
    let kind = parts.next()?.to_owned();
    let list = parts.next()?.to_owned();
    let property = parts.next()?.to_owned();

    Some(NodeValuePath::ItemSetting { node, kind, list, property })
}

fn parse_interface_path(rest: &str) -> Option<NodeValuePath> {
    let mut parts = rest.splitn(4, '.');
    let is_panel = match parts.next()? {
        "panel" => true,
        "socket" => false,
        _ => return None,
    };
    let kind = parts.next()?.to_owned();
    let property = parts.next()?.to_owned();
    let identifier = parts.next()?.to_owned();

    Some(NodeValuePath::Interface { is_panel, kind, property, identifier })
}

impl NodeValuePath {
    pub fn to_path(&self) -> String {
        match self {
            Self::Socket { node, side, kind, socket } => format!("{NODE_PREFIX}{node}.{}.{kind}.{socket}", side.word()),
            Self::Property { node, kind, name } => format!("{NODE_PREFIX}{node}.property.{kind}.{name}"),
            Self::Name { node } => format!("{NODE_PREFIX}{node}.name"),
            Self::Label { node } => format!("{NODE_PREFIX}{node}.label"),
            Self::UseCustomColour { node } => format!("{NODE_PREFIX}{node}.use_custom_color"),
            Self::CustomColour { node } => format!("{NODE_PREFIX}{node}.color"),
            Self::ItemSetting { node, kind, list, property } => {
                format!("{ITEMS_PREFIX}{node}.{kind}.{list}.{property}")
            }
            Self::Group { kind, property } => format!("{GROUP_PREFIX}{kind}.{property}"),
            Self::Interface { is_panel, kind, property, identifier } => {
                let family = if *is_panel { "panel" } else { "socket" };

                format!("{INTERFACE_PREFIX}{family}.{kind}.{property}.{identifier}")
            }
            Self::Scene { path } => path.clone(),
            Self::Header(field) => format!("{HEADER_PREFIX}{}", field.word()),
            Self::View(option) => format!("{VIEW_PREFIX}{}", option.word()),
        }
    }

    pub fn parse(path: &str) -> Option<Self> {
        let (family, rest) = path.split_once('.')?;

        match family {
            HEADER_WORD => HeaderField::ALL.into_iter().find(|field| field.word() == rest).map(Self::Header),
            VIEW_WORD => ViewOption::ALL.into_iter().find(|option| option.word() == rest).map(Self::View),
            ITEMS_WORD => parse_items_path(rest),
            GROUP_WORD => {
                let (kind, property) = rest.split_once('.')?;

                Some(Self::Group { kind: kind.to_owned(), property: property.to_owned() })
            }
            INTERFACE_WORD => parse_interface_path(rest),
            SCENE_WORD => Some(Self::Scene { path: path.to_owned() }),
            NODE_WORD => parse_node_path(rest),
            _ => None,
        }
    }
}
