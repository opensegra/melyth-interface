use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::part_selection::SelectAllAction;
use melyth_actions::operator_ids::Action;
use melyth_connection_values::node_select_mode::SelectMode;
use melyth_foundation::names::name_words::words_after;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::node_editor::node_sidebar_tab::SidebarTab;
use crate::node_editor::node_value_path::ViewOption;
use crate::operations::new_node::NewNode;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PathTool {
    CutLinks,
    MuteLinks,
    AddReroute,
}

impl PathTool {
    pub fn word(self) -> &'static str {
        match self {
            Self::CutLinks => OperatorId::NODE_LINKS_CUT.idname(),
            Self::MuteLinks => OperatorId::NODE_LINKS_MUTE.idname(),
            Self::AddReroute => OperatorId::NODE_ADD_REROUTE.idname(),
        }
    }

    fn of_word(word: &str) -> Option<Self> {
        [Self::CutLinks, Self::MuteLinks, Self::AddReroute].into_iter().find(|tool| tool.word() == word)
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OwnedSocketEnd {
    pub node: i32,
    pub socket: String,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InsertRequest {
    pub view: [f32; 4],
    pub attaches: bool,
    pub rightwards: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NodeItemEdit {
    Add,
    Remove { index: Option<usize> },
    MoveUp,
    MoveDown,
    Activate { index: usize },
    Rename { index: usize, name: String },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum InterfaceEdit {
    AddSocket { is_input: bool, panel: Option<i32> },
    AddPanel,
    Remove { identifier: String },
    Duplicate { identifier: String },
    SetActive { identifier: String },
    MakePanelToggle { identifier: String },
    NewPanelToggle { identifier: String },
    UnlinkPanelToggle { identifier: String },
}

#[derive(Clone, Debug, PartialEq)]
pub struct GizmoDrag {
    pub node: i32,
    pub handle: String,
    pub start: [f32; 2],
    pub end: [f32; 2],
    pub shift_held: bool,
    pub backdrop_zoom: f32,
    pub backdrop_offset: [f32; 2],
    pub gesture: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DroppedDataBlock {
    Object(u64),
    Collection(u64),
    Material(u64),
}

impl DroppedDataBlock {
    fn words(self) -> (OperatorId, u64) {
        match self {
            DroppedDataBlock::Object(object) => (OperatorId::NODE_ADD_OBJECT, object),
            DroppedDataBlock::Collection(collection) => (OperatorId::NODE_ADD_COLLECTION, collection),
            DroppedDataBlock::Material(material) => (OperatorId::NODE_ADD_MATERIAL, material),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum NodeEditorOperator {
    Annotate { action: Box<Action> },
    SelectClick { node: Option<i32>, extend: bool, deselect_all: bool },
    SelectBox { corners: [[f32; 2]; 2], mode: SelectMode },
    SelectLasso { points: Vec<[f32; 2]>, mode: SelectMode },
    SelectCircle { center: [f32; 2], radius: f32, mode: SelectMode },
    SelectAll { action: SelectAllAction },
    SelectLinked { to: bool },
    SelectGrouped { by: String, extend: bool },
    SelectSameType { next: bool },
    FindNode { node: i32 },
    ClearViewer,
    Translate { offset: [f32; 2], snap: bool, detach_links: bool, insert: Option<InsertRequest> },
    TransformLocations { center: [f32; 2], angle_radians: f32, scale: f32 },
    Resize { node: i32, width: f32 },
    Link { from: OwnedSocketEnd, to: OwnedSocketEnd, picked_up: Option<OwnedSocketEnd> },
    Unlink { to: OwnedSocketEnd },
    PathEdit { tool: PathTool, points: Vec<[f32; 2]> },
    MakeLinks { replace: bool },
    DetachLinks,
    Delete,
    DeleteReconnect,
    CutNodes,
    CopyNodes,
    Paste { location: [f32; 2] },
    Duplicate { linked: bool, keep_inputs: bool },
    Join,
    JoinNamed,
    Detach,
    ParentSet,
    AttachToFrame { frame: i32 },
    CopyNodeColor,
    SetViewerRegion { region: [f32; 4] },
    ClearViewerRegion,
    AddCryptomatteLayer,
    RemoveCryptomatteLayer,
    JoinGroupInputs,
    MakeGroup,
    InsertIntoGroup,
    Ungroup,
    SeparateFromGroup { copy: bool },
    MuteToggle,
    CollapseSelected,
    OptionsToggle,
    HideSocketToggle,
    CollapseHideUnused,
    PreviewToggle,
    PreviewToggleOf { node: i32 },
    CollapseToggle { node: i32 },
    ToggleViewer { node: i32 },
    ActivateViewer { node: i32 },
    SetViewerShortcut { index: i32 },
    UseViewerShortcut { index: i32 },
    DeactivateViewer,
    SocketsSync { node: i32 },
    LinkViewer { node: i32 },
    PinGizmo { socket: OwnedSocketEnd, is_input: bool, pinned: bool },
    SetPanelOpen { node: i32, panel: String, open: bool },
    EditItems { node: i32, list: String, edit: NodeItemEdit },
    EditInterface { edit: InterfaceEdit },
    UpdateScript { node: i32 },
    DefaultGroupWidthSet,
    ReadViewLayers,
    RenderChanged,
    AddNew { node: NewNode, location: Option<[f32; 2]> },
    SwapFor { node: NewNode },
    AddGroupAsset { asset: String, location: [f32; 2] },
    AddDataBlock { block: DroppedDataBlock, location: [f32; 2] },
    AddImageFiles { paths: Vec<String>, location: [f32; 2] },
    AddImportNodes { paths: Vec<String>, location: [f32; 2] },
    AddGroupInputNode { location: [f32; 2], shown_sockets: Vec<String> },
    DragGizmo(GizmoDrag),
    SampleBackdrop { pixel: [i64; 2] },
    EnterGroup { group: u64, node: i32 },
    ExitGroup,
    OpenMenu { menu: String },
    TogglePin,
    NewDataBlock,
    NewModifierNodeGroup,
    WrangleNodes { row: String },
    LazyConnect { from: i32, to: i32 },
    LazyMix { from: i32, to: i32 },
    ChangeMixFactor { factor: f32 },
    NewToolNodeGroup,
    CopyDataBlock,
    UnlinkDataBlock,
    InlineShaderNodes,
}

const SEPARATOR: char = '|';
const MENU_PREFIX: &str = "menu.";

const NAMED: [(&str, NodeEditorOperator); 37] = [
    ("node.test_inlining_shader_nodes", NodeEditorOperator::InlineShaderNodes),
    ("node.new_geometry_node_group_assign", NodeEditorOperator::NewModifierNodeGroup),
    ("node.new_geometry_node_group_tool", NodeEditorOperator::NewToolNodeGroup),
    ("node.node_copy_color", NodeEditorOperator::CopyNodeColor),
    ("node.clear_viewer_border", NodeEditorOperator::ClearViewerRegion),
    ("node.cryptomatte_layer_add", NodeEditorOperator::AddCryptomatteLayer),
    ("node.cryptomatte_layer_remove", NodeEditorOperator::RemoveCryptomatteLayer),
    ("node.deactivate_viewer", NodeEditorOperator::DeactivateViewer),
    ("node.clear_viewer", NodeEditorOperator::ClearViewer),
    ("node.links_detach", NodeEditorOperator::DetachLinks),
    ("node.delete", NodeEditorOperator::Delete),
    ("node.delete_reconnect", NodeEditorOperator::DeleteReconnect),
    ("node.delete_copy_reconnect", NodeEditorOperator::CutNodes),
    ("node.clipboard_copy", NodeEditorOperator::CopyNodes),
    ("node.join", NodeEditorOperator::Join),
    ("node.join_named", NodeEditorOperator::JoinNamed),
    ("node.detach", NodeEditorOperator::Detach),
    ("node.parent_set", NodeEditorOperator::ParentSet),
    ("node.join_nodes", NodeEditorOperator::JoinGroupInputs),
    ("node.group_make", NodeEditorOperator::MakeGroup),
    ("node.group_insert", NodeEditorOperator::InsertIntoGroup),
    ("node.group_ungroup", NodeEditorOperator::Ungroup),
    ("node.mute_toggle", NodeEditorOperator::MuteToggle),
    ("node.hide_toggle", NodeEditorOperator::CollapseSelected),
    ("node.options_toggle", NodeEditorOperator::OptionsToggle),
    ("node.hide_socket_toggle", NodeEditorOperator::HideSocketToggle),
    ("node.collapse_hide_unused_toggle", NodeEditorOperator::CollapseHideUnused),
    ("node.preview_toggle", NodeEditorOperator::PreviewToggle),
    ("node.default_group_width_set", NodeEditorOperator::DefaultGroupWidthSet),
    ("node.read_viewlayers", NodeEditorOperator::ReadViewLayers),
    ("node.render_changed", NodeEditorOperator::RenderChanged),
    ("node.tree_path_parent", NodeEditorOperator::ExitGroup),
    ("node.tree_pin", NodeEditorOperator::TogglePin),
    ("node.new_data_block", NodeEditorOperator::NewDataBlock),
    ("node.copy_data_block", NodeEditorOperator::CopyDataBlock),
    ("node.unlink_data_block", NodeEditorOperator::UnlinkDataBlock),
    ("node.link_make", NodeEditorOperator::MakeLinks { replace: false }),
];

fn flag_word(flag: bool) -> &'static str {
    if flag { "1" } else { "0" }
}

fn points_word(points: &[[f32; 2]]) -> String {
    points.iter().map(|point| format!("{},{}", point[0], point[1])).collect::<Vec<_>>().join(";")
}

fn parse_points(word: &str) -> Option<Vec<[f32; 2]>> {
    if word.is_empty() {
        return Some(Vec::new());
    }

    word.split(';')
        .map(|pair| {
            let (x, y) = pair.split_once(',')?;

            Some([x.parse().ok()?, y.parse().ok()?])
        })
        .collect()
}

struct OperatorWords<'id> {
    words: Vec<&'id str>,
}

impl<'id> OperatorWords<'id> {
    fn word(&self, index: usize) -> Option<&'id str> {
        self.words.get(index).copied()
    }

    fn number<T: std::str::FromStr>(&self, index: usize) -> Option<T> {
        self.word(index)?.parse().ok()
    }

    fn flag(&self, index: usize) -> Option<bool> {
        match self.word(index)? {
            "1" => Some(true),
            "0" => Some(false),
            _ => None,
        }
    }

    fn end(&self, index: usize) -> Option<OwnedSocketEnd> {
        let socket = self.word(index + 1)?;
        if socket.is_empty() {
            return None;
        }

        Some(OwnedSocketEnd { node: self.number(index)?, socket: socket.to_owned() })
    }

    fn rest(&self, index: usize) -> Option<String> {
        (index < self.words.len()).then(|| self.words[index..].join("|"))
    }

    fn pair(&self, index: usize) -> Option<[f32; 2]> {
        Some([self.number(index)?, self.number(index + 1)?])
    }
}

fn joined(words: &[String]) -> String {
    words.join("|")
}

fn item_edit_words(edit: &NodeItemEdit) -> Vec<String> {
    match edit {
        NodeItemEdit::Add => vec!["add".to_owned()],
        NodeItemEdit::Remove { index } => {
            vec!["remove".to_owned(), index.map_or_else(|| "-".to_owned(), |index| index.to_string())]
        }
        NodeItemEdit::MoveUp => vec!["move_up".to_owned()],
        NodeItemEdit::MoveDown => vec!["move_down".to_owned()],
        NodeItemEdit::Activate { index } => vec!["activate".to_owned(), index.to_string()],
        NodeItemEdit::Rename { index, name } => vec!["rename".to_owned(), index.to_string(), name.clone()],
    }
}

fn parse_item_edit(words: &OperatorWords<'_>, at: usize) -> Option<NodeItemEdit> {
    match words.word(at)? {
        "add" => Some(NodeItemEdit::Add),
        "remove" => {
            let index = if words.word(at + 1)? == "-" { None } else { Some(words.number(at + 1)?) };

            Some(NodeItemEdit::Remove { index })
        }
        "move_up" => Some(NodeItemEdit::MoveUp),
        "move_down" => Some(NodeItemEdit::MoveDown),
        "activate" => Some(NodeItemEdit::Activate { index: words.number(at + 1)? }),
        "rename" => Some(NodeItemEdit::Rename { index: words.number(at + 1)?, name: words.rest(at + 2)? }),
        _ => None,
    }
}

fn interface_edit_words(edit: &InterfaceEdit) -> Vec<String> {
    match edit {
        InterfaceEdit::AddSocket { is_input, panel } => vec![
            "add_socket".to_owned(),
            flag_word(*is_input).to_owned(),
            panel.map_or_else(|| "-".to_owned(), |panel| panel.to_string()),
        ],
        InterfaceEdit::AddPanel => vec!["add_panel".to_owned()],
        InterfaceEdit::Remove { identifier } => vec!["remove".to_owned(), identifier.clone()],
        InterfaceEdit::Duplicate { identifier } => vec!["duplicate".to_owned(), identifier.clone()],
        InterfaceEdit::SetActive { identifier } => vec!["set_active".to_owned(), identifier.clone()],
        InterfaceEdit::MakePanelToggle { identifier } => {
            vec!["make_panel_toggle".to_owned(), identifier.clone()]
        }
        InterfaceEdit::NewPanelToggle { identifier } => vec!["new_panel_toggle".to_owned(), identifier.clone()],
        InterfaceEdit::UnlinkPanelToggle { identifier } => {
            vec!["unlink_panel_toggle".to_owned(), identifier.clone()]
        }
    }
}

fn parse_interface_edit(words: &OperatorWords<'_>) -> Option<InterfaceEdit> {
    match words.word(1)? {
        "add_socket" => {
            let panel = if words.word(3)? == "-" { None } else { Some(words.number(3)?) };

            Some(InterfaceEdit::AddSocket { is_input: words.flag(2)?, panel })
        }
        "add_panel" => Some(InterfaceEdit::AddPanel),
        "remove" => Some(InterfaceEdit::Remove { identifier: words.rest(2)? }),
        "duplicate" => Some(InterfaceEdit::Duplicate { identifier: words.rest(2)? }),
        "set_active" => Some(InterfaceEdit::SetActive { identifier: words.rest(2)? }),
        "make_panel_toggle" => Some(InterfaceEdit::MakePanelToggle { identifier: words.rest(2)? }),
        "new_panel_toggle" => Some(InterfaceEdit::NewPanelToggle { identifier: words.rest(2)? }),
        "unlink_panel_toggle" => Some(InterfaceEdit::UnlinkPanelToggle { identifier: words.rest(2)? }),
        _ => None,
    }
}

fn node_word(node: i32) -> String {
    node.to_string()
}

impl NodeEditorOperator {
    pub fn operator_id(&self) -> String {
        if let Some((name, _)) = NAMED.iter().find(|(_, operator)| operator == self) {
            return (*name).to_owned();
        }

        let words: Vec<String> = match self {
            Self::SelectClick { node, extend, deselect_all } => vec![
                OperatorId::NODE_SELECT.idname().to_owned(),
                node.map_or_else(|| "-".to_owned(), node_word),
                flag_word(*extend).to_owned(),
                flag_word(*deselect_all).to_owned(),
            ],
            Self::SelectBox { corners, mode } => vec![
                OperatorId::NODE_SELECT_BOX.idname().to_owned(),
                mode.word().to_owned(),
                corners[0][0].to_string(),
                corners[0][1].to_string(),
                corners[1][0].to_string(),
                corners[1][1].to_string(),
            ],
            Self::SelectLasso { points, mode } => {
                vec![OperatorId::NODE_SELECT_LASSO.idname().to_owned(), mode.word().to_owned(), points_word(points)]
            }
            Self::SelectCircle { center, radius, mode } => vec![
                OperatorId::NODE_SELECT_CIRCLE.idname().to_owned(),
                mode.word().to_owned(),
                center[0].to_string(),
                center[1].to_string(),
                radius.to_string(),
            ],
            Self::SelectAll { action } => {
                vec![OperatorId::NODE_SELECT_ALL.idname().to_owned(), action.word().to_owned()]
            }
            Self::SelectLinked { to } => {
                vec![
                    if *to {
                        OperatorId::NODE_SELECT_LINKED_TO.idname()
                    } else {
                        OperatorId::NODE_SELECT_LINKED_FROM.idname()
                    }
                    .to_owned(),
                ]
            }
            Self::SelectGrouped { by, extend } => {
                vec![OperatorId::NODE_SELECT_GROUPED.idname().to_owned(), by.clone(), flag_word(*extend).to_owned()]
            }
            Self::SelectSameType { next } => {
                vec![OperatorId::NODE_SELECT_SAME_TYPE_STEP.idname().to_owned(), flag_word(*next).to_owned()]
            }
            Self::Annotate { .. } => vec![OperatorId::GPENCIL_ANNOTATE.idname().to_owned()],
            Self::FindNode { node } => vec![OperatorId::NODE_FIND_NODE.idname().to_owned(), node_word(*node)],
            Self::Translate { offset, snap, detach_links, insert } => {
                let mut words = vec![
                    OperatorId::NODE_TRANSLATE_ATTACH.idname().to_owned(),
                    offset[0].to_string(),
                    offset[1].to_string(),
                    flag_word(*snap).to_owned(),
                    flag_word(*detach_links).to_owned(),
                ];

                if let Some(insert) = insert {
                    words.extend(insert.view.iter().map(f32::to_string));
                    words.push(flag_word(insert.attaches).to_owned());
                    words.push(flag_word(insert.rightwards).to_owned());
                }

                words
            }
            Self::TransformLocations { center, angle_radians, scale } => vec![
                "transform.node_locations".to_owned(),
                center[0].to_string(),
                center[1].to_string(),
                angle_radians.to_string(),
                scale.to_string(),
            ],
            Self::Resize { node, width } => {
                vec![OperatorId::NODE_RESIZE.idname().to_owned(), node_word(*node), width.to_string()]
            }
            Self::Link { from, to, picked_up } => {
                let mut words = vec![
                    OperatorId::NODE_LINK.idname().to_owned(),
                    node_word(from.node),
                    from.socket.clone(),
                    node_word(to.node),
                    to.socket.clone(),
                ];

                if let Some(picked) = picked_up {
                    words.push(node_word(picked.node));
                    words.push(picked.socket.clone());
                }

                words
            }
            Self::Unlink { to } => vec!["node.unlink".to_owned(), node_word(to.node), to.socket.clone()],
            Self::PathEdit { tool, points } => vec![tool.word().to_owned(), points_word(points)],
            Self::MakeLinks { replace } => {
                vec![OperatorId::NODE_LINK_MAKE.idname().to_owned(), flag_word(*replace).to_owned()]
            }
            Self::Paste { location } => {
                vec![
                    OperatorId::NODE_CLIPBOARD_PASTE.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                ]
            }
            Self::Duplicate { linked, keep_inputs } => vec![
                OperatorId::NODE_DUPLICATE_MOVE.idname().to_owned(),
                flag_word(*linked).to_owned(),
                flag_word(*keep_inputs).to_owned(),
            ],
            Self::SeparateFromGroup { copy } => {
                vec![OperatorId::NODE_GROUP_SEPARATE.idname().to_owned(), flag_word(*copy).to_owned()]
            }
            Self::PreviewToggleOf { node } => {
                vec![OperatorId::NODE_PREVIEW_TOGGLE.idname().to_owned(), node_word(*node)]
            }
            Self::CollapseToggle { node } => vec![OperatorId::NODE_HIDE_TOGGLE.idname().to_owned(), node_word(*node)],
            Self::ToggleViewer { node } => vec![OperatorId::NODE_TOGGLE_VIEWER.idname().to_owned(), node_word(*node)],
            Self::ActivateViewer { node } => {
                vec![OperatorId::NODE_ACTIVATE_VIEWER.idname().to_owned(), node_word(*node)]
            }
            Self::WrangleNodes { row } => vec!["node.wrangle".to_owned(), row.clone()],
            Self::LazyConnect { from, to } => {
                vec![OperatorId::NODE_NW_LAZY_CONNECT.idname().to_owned(), node_word(*from), node_word(*to)]
            }
            Self::LazyMix { from, to } => {
                vec![OperatorId::NODE_NW_LAZY_MIX.idname().to_owned(), node_word(*from), node_word(*to)]
            }
            Self::ChangeMixFactor { factor } => {
                vec![OperatorId::NODE_NW_FACTOR.idname().to_owned(), factor.to_string()]
            }
            Self::SetViewerShortcut { index } => {
                vec![OperatorId::NODE_VIEWER_SHORTCUT_SET.idname().to_owned(), index.to_string()]
            }
            Self::UseViewerShortcut { index } => {
                vec![OperatorId::NODE_VIEWER_SHORTCUT_GET.idname().to_owned(), index.to_string()]
            }
            Self::AttachToFrame { frame } => vec![OperatorId::NODE_ATTACH.idname().to_owned(), node_word(*frame)],
            Self::SetViewerRegion { region } => vec![
                OperatorId::NODE_VIEWER_BORDER.idname().to_owned(),
                region[0].to_string(),
                region[1].to_string(),
                region[2].to_string(),
                region[3].to_string(),
            ],
            Self::SocketsSync { node } => vec![OperatorId::NODE_SOCKETS_SYNC.idname().to_owned(), node_word(*node)],
            Self::LinkViewer { node } => vec![OperatorId::NODE_LINK_VIEWER.idname().to_owned(), node_word(*node)],
            Self::PinGizmo { socket, is_input, pinned } => vec![
                "node.pin_gizmo".to_owned(),
                flag_word(*is_input).to_owned(),
                flag_word(*pinned).to_owned(),
                node_word(socket.node),
                socket.socket.clone(),
            ],
            Self::SetPanelOpen { node, panel, open } => {
                vec!["node.panel_toggle".to_owned(), flag_word(*open).to_owned(), node_word(*node), panel.clone()]
            }
            Self::EditItems { node, list, edit } => {
                let mut words = vec!["node.edit_items".to_owned(), node_word(*node), list.clone()];

                words.extend(item_edit_words(edit));

                words
            }
            Self::EditInterface { edit } => {
                let mut words = vec!["node.edit_interface".to_owned()];

                words.extend(interface_edit_words(edit));

                words
            }
            Self::UpdateScript { node } => vec!["node.script_update".to_owned(), node_word(*node)],
            Self::AddNew { node, location } => {
                let mut words = vec![node.add_operator().idname().to_owned()];

                words.extend(node.words());
                words.extend(location.iter().flatten().map(f32::to_string));

                words
            }
            Self::SwapFor { node } => {
                let mut words = vec![node.swap_operator().idname().to_owned()];

                words.extend(node.words());

                words
            }
            Self::AddGroupAsset { asset, location } => {
                vec![
                    OperatorId::NODE_ADD_GROUP_ASSET.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                    asset.clone(),
                ]
            }
            Self::AddDataBlock { block, location } => {
                let (operator, data_block) = block.words();

                vec![
                    operator.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                    data_block.to_string(),
                ]
            }
            Self::AddImageFiles { paths, location } => {
                let mut words = vec![
                    OperatorId::NODE_ADD_IMAGE.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                ];

                words.extend(paths.iter().cloned());

                words
            }
            Self::AddImportNodes { paths, location } => {
                let mut words = vec![
                    OperatorId::NODE_ADD_IMPORT_NODE.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                ];

                words.extend(paths.iter().cloned());

                words
            }
            Self::AddGroupInputNode { location, shown_sockets } => {
                let mut words = vec![
                    OperatorId::NODE_ADD_GROUP_INPUT_NODE.idname().to_owned(),
                    location[0].to_string(),
                    location[1].to_string(),
                ];

                words.extend(shown_sockets.iter().cloned());

                words
            }
            Self::DragGizmo(drag) => vec![
                "node.gizmo_drag".to_owned(),
                node_word(drag.node),
                drag.handle.clone(),
                drag.start[0].to_string(),
                drag.start[1].to_string(),
                drag.end[0].to_string(),
                drag.end[1].to_string(),
                flag_word(drag.shift_held).to_owned(),
                drag.backdrop_zoom.to_string(),
                drag.backdrop_offset[0].to_string(),
                drag.backdrop_offset[1].to_string(),
                drag.gesture.to_string(),
            ],
            Self::SampleBackdrop { pixel } => {
                vec![OperatorId::NODE_BACKIMAGE_SAMPLE.idname().to_owned(), pixel[0].to_string(), pixel[1].to_string()]
            }
            Self::EnterGroup { group, node } => {
                vec!["node.group_enter".to_owned(), group.to_string(), node_word(*node)]
            }
            Self::OpenMenu { menu } => return format!("{MENU_PREFIX}{menu}"),
            _ => Vec::new(),
        };

        joined(&words)
    }

    pub fn parse(operator_id: &str) -> Option<Self> {
        static NAMED_BY_ID: LazyLock<HashMap<&'static str, NodeEditorOperator>> =
            LazyLock::new(|| NAMED.iter().map(|(name, operator)| (*name, operator.clone())).collect());

        if let Some(menu) = words_after(operator_id, &["menu"], '.') {
            return (!menu.is_empty()).then(|| Self::OpenMenu { menu: menu.to_owned() });
        }
        if let Some(operator) = NAMED_BY_ID.get(operator_id) {
            return Some(operator.clone());
        }

        let words = OperatorWords { words: operator_id.split(SEPARATOR).collect() };
        let count = words.words.len();
        if let Some(tool) = words.word(0).and_then(PathTool::of_word) {
            return Some(Self::PathEdit { tool, points: parse_points(words.word(1)?)? });
        }

        match (words.word(0)?, count) {
            ("node.select", 4) => {
                let node = if words.word(1)? == "-" { None } else { Some(words.number(1)?) };

                Some(Self::SelectClick { node, extend: words.flag(2)?, deselect_all: words.flag(3)? })
            }
            ("node.select_box", 6) => Some(Self::SelectBox {
                mode: SelectMode::of_word(words.word(1)?)?,
                corners: [words.pair(2)?, words.pair(4)?],
            }),
            ("node.select_lasso", 3) => Some(Self::SelectLasso {
                mode: SelectMode::of_word(words.word(1)?)?,
                points: parse_points(words.word(2)?)?,
            }),
            ("node.select_circle", 5) => Some(Self::SelectCircle {
                mode: SelectMode::of_word(words.word(1)?)?,
                center: words.pair(2)?,
                radius: words.number(4)?,
            }),
            ("node.select_all", 2) => Some(Self::SelectAll { action: SelectAllAction::of_word(words.word(1)?)? }),
            ("node.select_linked_to", 1) => Some(Self::SelectLinked { to: true }),
            ("node.select_linked_from", 1) => Some(Self::SelectLinked { to: false }),
            ("node.select_grouped", 3) => {
                Some(Self::SelectGrouped { by: words.word(1)?.to_owned(), extend: words.flag(2)? })
            }
            ("node.select_same_type_step", 2) => Some(Self::SelectSameType { next: words.flag(1)? }),
            ("node.find_node", 2) => Some(Self::FindNode { node: words.number(1)? }),
            ("node.translate_attach", 5 | 11) => Some(Self::Translate {
                offset: words.pair(1)?,
                snap: words.flag(3)?,
                detach_links: words.flag(4)?,
                insert: if count == 11 {
                    Some(InsertRequest {
                        view: [words.number(5)?, words.number(6)?, words.number(7)?, words.number(8)?],
                        attaches: words.flag(9)?,
                        rightwards: words.flag(10)?,
                    })
                } else {
                    None
                },
            }),
            ("transform.node_locations", 5) => Some(Self::TransformLocations {
                center: words.pair(1)?,
                angle_radians: words.number(3)?,
                scale: words.number(4)?,
            }),
            ("node.resize", 3) => Some(Self::Resize { node: words.number(1)?, width: words.number(2)? }),
            ("node.link", 5 | 7) => Some(Self::Link {
                from: words.end(1)?,
                to: words.end(3)?,
                picked_up: if count == 7 { Some(words.end(5)?) } else { None },
            }),
            ("node.unlink", 3) => Some(Self::Unlink { to: words.end(1)? }),
            ("node.link_make", 2) => Some(Self::MakeLinks { replace: words.flag(1)? }),
            ("node.clipboard_paste", 3) => Some(Self::Paste { location: words.pair(1)? }),
            ("node.duplicate_move", 3) => Some(Self::Duplicate { linked: words.flag(1)?, keep_inputs: words.flag(2)? }),
            ("node.group_separate", 2) => Some(Self::SeparateFromGroup { copy: words.flag(1)? }),
            ("node.preview_toggle", 2) => Some(Self::PreviewToggleOf { node: words.number(1)? }),
            ("node.hide_toggle", 2) => Some(Self::CollapseToggle { node: words.number(1)? }),
            ("node.toggle_viewer", 2) => Some(Self::ToggleViewer { node: words.number(1)? }),
            ("node.activate_viewer", 2) => Some(Self::ActivateViewer { node: words.number(1)? }),
            ("node.wrangle", 2) => Some(Self::WrangleNodes { row: words.word(1)?.to_owned() }),
            ("node.nw_lazy_connect", 3) => Some(Self::LazyConnect { from: words.number(1)?, to: words.number(2)? }),
            ("node.nw_lazy_mix", 3) => Some(Self::LazyMix { from: words.number(1)?, to: words.number(2)? }),
            ("node.nw_factor", 2) => Some(Self::ChangeMixFactor { factor: words.number(1)? }),
            ("node.viewer_shortcut_set", 2) => Some(Self::SetViewerShortcut { index: words.number(1)? }),
            ("node.viewer_shortcut_get", 2) => Some(Self::UseViewerShortcut { index: words.number(1)? }),
            ("node.attach", 2) => Some(Self::AttachToFrame { frame: words.number(1)? }),
            ("node.viewer_border", 5) => Some(Self::SetViewerRegion {
                region: [words.number(1)?, words.number(2)?, words.number(3)?, words.number(4)?],
            }),
            ("node.sockets_sync", 2) => Some(Self::SocketsSync { node: words.number(1)? }),
            ("node.link_viewer", 2) => Some(Self::LinkViewer { node: words.number(1)? }),
            ("node.pin_gizmo", 5) => {
                Some(Self::PinGizmo { is_input: words.flag(1)?, pinned: words.flag(2)?, socket: words.end(3)? })
            }
            ("node.panel_toggle", 4) => Some(Self::SetPanelOpen {
                open: words.flag(1)?,
                node: words.number(2)?,
                panel: words.word(3)?.to_owned(),
            }),
            ("node.edit_items", _) if count >= 4 => Some(Self::EditItems {
                node: words.number(1)?,
                list: words.word(2)?.to_owned(),
                edit: parse_item_edit(&words, 3)?,
            }),
            ("node.edit_interface", _) if count >= 2 => {
                Some(Self::EditInterface { edit: parse_interface_edit(&words)? })
            }
            ("node.script_update", 2) => Some(Self::UpdateScript { node: words.number(1)? }),
            ("node.add_group_asset", _) if count >= 4 => {
                Some(Self::AddGroupAsset { location: words.pair(1)?, asset: words.rest(3)? })
            }
            ("node.add_object", 4) => {
                Some(Self::AddDataBlock { location: words.pair(1)?, block: DroppedDataBlock::Object(words.number(3)?) })
            }
            ("node.add_collection", 4) => Some(Self::AddDataBlock {
                location: words.pair(1)?,
                block: DroppedDataBlock::Collection(words.number(3)?),
            }),
            ("node.add_material", 4) => Some(Self::AddDataBlock {
                location: words.pair(1)?,
                block: DroppedDataBlock::Material(words.number(3)?),
            }),
            ("node.add_import_node", _) if count >= 4 => Some(Self::AddImportNodes {
                location: words.pair(1)?,
                paths: words.rest(3)?.split('|').map(str::to_owned).collect(),
            }),
            ("node.add_group_input_node", _) if count >= 3 => Some(Self::AddGroupInputNode {
                location: words.pair(1)?,
                shown_sockets: match words.rest(3) {
                    Some(sockets) if !sockets.is_empty() => sockets.split('|').map(str::to_owned).collect(),
                    _ => Vec::new(),
                },
            }),
            ("node.add_image", _) if count >= 4 => Some(Self::AddImageFiles {
                location: words.pair(1)?,
                paths: words.rest(3)?.split('|').map(str::to_owned).collect(),
            }),
            ("node.gizmo_drag", 12) => Some(Self::DragGizmo(GizmoDrag {
                node: words.number(1)?,
                handle: words.word(2)?.to_owned(),
                start: words.pair(3)?,
                end: words.pair(5)?,
                shift_held: words.flag(7)?,
                backdrop_zoom: words.number(8)?,
                backdrop_offset: words.pair(9)?,
                gesture: words.number(11)?,
            })),
            ("node.backimage_sample", 3) => Some(Self::SampleBackdrop { pixel: [words.number(1)?, words.number(2)?] }),
            ("node.group_enter", 3) => Some(Self::EnterGroup { group: words.number(1)?, node: words.number(2)? }),
            _ => None,
        }
    }
}

const VIEW_OPERATIONS: [(&str, NodeEditorViewOperation); 2] = [
    ("node.nw_bg_reset", NodeEditorViewOperation::ResetBackdrop),
    ("property.show_region_ui", NodeEditorViewOperation::ToggleSidebar),
];
const SIDEBAR_TAB_PREFIX: &str = "view.sidebar_tab|";
const VIEW_OPTIONS_SEPARATOR: char = '.';
const PREVIEW_FLAT_WORD: &str = "preview_flat";
const PREVIEW_SCENE_WORD: &str = "preview_scene";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewOptionsMenu {
    Overlays,
    Gizmos,
}

impl ViewOptionsMenu {
    pub fn control_id(self) -> &'static str {
        match self {
            ViewOptionsMenu::Overlays => OVERLAY_OPTIONS_CONTROL,
            ViewOptionsMenu::Gizmos => GIZMO_OPTIONS_CONTROL,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewOptionsEntry {
    Toggle(ViewOption),
    PreviewShape { flat: bool },
}

impl ViewOptionsEntry {
    fn word(self) -> &'static str {
        match self {
            ViewOptionsEntry::Toggle(option) => option.word(),
            ViewOptionsEntry::PreviewShape { flat: true } => PREVIEW_FLAT_WORD,
            ViewOptionsEntry::PreviewShape { flat: false } => PREVIEW_SCENE_WORD,
        }
    }

    fn parse_word(word: &str) -> Option<ViewOptionsEntry> {
        match word {
            PREVIEW_FLAT_WORD => Some(ViewOptionsEntry::PreviewShape { flat: true }),
            PREVIEW_SCENE_WORD => Some(ViewOptionsEntry::PreviewShape { flat: false }),
            _ => ViewOption::ALL.into_iter().find(|option| option.word() == word).map(ViewOptionsEntry::Toggle),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NodeEditorViewOperation {
    ResetBackdrop,
    ToggleSidebar,
    ShowSidebarTab(SidebarTab),
    ChooseViewOption { menu: ViewOptionsMenu, entry: ViewOptionsEntry },
}

impl NodeEditorViewOperation {
    pub fn operator_id(self) -> String {
        if let Self::ShowSidebarTab(tab) = self {
            return format!("{SIDEBAR_TAB_PREFIX}{}", tab.title());
        }
        if let Self::ChooseViewOption { menu, entry } = self {
            return format!("{}{VIEW_OPTIONS_SEPARATOR}{}", menu.control_id(), entry.word());
        }

        VIEW_OPERATIONS.iter().find(|(_, operation)| *operation == self).map_or("", |(name, _)| name).to_owned()
    }

    pub fn parse(operator_id: &str) -> Option<NodeEditorViewOperation> {
        if let Some(title) = operator_id.strip_prefix(SIDEBAR_TAB_PREFIX) {
            return SidebarTab::of_title(title).map(Self::ShowSidebarTab);
        }

        let option_menu = operator_id.rsplit_once(VIEW_OPTIONS_SEPARATOR).and_then(|(menu, word)| {
            let menu = [ViewOptionsMenu::Overlays, ViewOptionsMenu::Gizmos]
                .into_iter()
                .find(|candidate| candidate.control_id() == menu)?;

            Some((menu, word))
        });
        if let Some((menu, word)) = option_menu {
            return ViewOptionsEntry::parse_word(word).map(|entry| Self::ChooseViewOption { menu, entry });
        }

        VIEW_OPERATIONS.iter().find(|(name, _)| *name == operator_id).map(|(_, operation)| *operation)
    }
}

pub const OVERLAY_OPTIONS_CONTROL: &str = "view.overlay_options";

pub const GIZMO_OPTIONS_CONTROL: &str = "view.gizmo_options";
