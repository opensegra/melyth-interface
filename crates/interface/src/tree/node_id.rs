#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct InterfaceNodeId {
    pub index: u32,
    pub generation: u32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TreePartId(u32);

impl TreePartId {
    pub const TEST: TreePartId = TreePartId(1);
    pub const REGION: TreePartId = TreePartId(2);
    pub const PLACED: TreePartId = TreePartId(3);
    pub const AREA: TreePartId = TreePartId(4);
    pub const PROPERTIES: TreePartId = TreePartId(5);
    pub const WINDOW: TreePartId = TreePartId(6);
    pub const VIEWPORT: TreePartId = TreePartId(7);
    pub const MEDIA: TreePartId = TreePartId(8);
    pub const PREFERENCES: TreePartId = TreePartId(15);
    pub const TEXT: TreePartId = TreePartId(16);
    pub const CONSOLE: TreePartId = TreePartId(17);
    pub const INFO: TreePartId = TreePartId(18);
    pub const FILE_BROWSER: TreePartId = TreePartId(19);
    pub const SPREADSHEET: TreePartId = TreePartId(20);
    pub const NODE: TreePartId = TreePartId(21);
    pub const DOPE_SHEET: TreePartId = TreePartId(22);
    pub const GRAPH: TreePartId = TreePartId(23);
    pub const DRIVERS: TreePartId = TreePartId(24);
    pub const NLA: TreePartId = TreePartId(25);
    pub const STATUS_BAR: TreePartId = TreePartId(27);
    pub const WORKSPACE_SIDEBAR: TreePartId = TreePartId(28);
    pub const TOP_BAR: TreePartId = TreePartId(29);
    pub const OUTLINER: TreePartId = TreePartId(100);
    pub const IMAGE: TreePartId = TreePartId(101);
    pub const TIMELINE: TreePartId = TreePartId(102);
}

const ALL_TREE_PARTS: [TreePartId; 25] = [
    TreePartId::TEST,
    TreePartId::REGION,
    TreePartId::PLACED,
    TreePartId::AREA,
    TreePartId::PROPERTIES,
    TreePartId::WINDOW,
    TreePartId::VIEWPORT,
    TreePartId::MEDIA,
    TreePartId::PREFERENCES,
    TreePartId::TEXT,
    TreePartId::CONSOLE,
    TreePartId::INFO,
    TreePartId::FILE_BROWSER,
    TreePartId::SPREADSHEET,
    TreePartId::NODE,
    TreePartId::DOPE_SHEET,
    TreePartId::GRAPH,
    TreePartId::DRIVERS,
    TreePartId::NLA,
    TreePartId::STATUS_BAR,
    TreePartId::WORKSPACE_SIDEBAR,
    TreePartId::TOP_BAR,
    TreePartId::OUTLINER,
    TreePartId::IMAGE,
    TreePartId::TIMELINE,
];

const _: () = {
    let mut left_index = 0;

    while left_index < ALL_TREE_PARTS.len() {
        let mut right_index = left_index + 1;

        while right_index < ALL_TREE_PARTS.len() {
            assert!(ALL_TREE_PARTS[left_index].0 != ALL_TREE_PARTS[right_index].0, "duplicate TreePartId");
            right_index += 1;
        }

        left_index += 1;
    }
};

pub const NO_NODE_INDEX: u32 = u32::MAX;
