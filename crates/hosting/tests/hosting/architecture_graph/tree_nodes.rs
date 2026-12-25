use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};

use melyth_action_values::data_keys::DataKey;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::screen::screen_area::ScreenArea;
use melyth_interface::screen::window_tree::WindowTree;
use melyth_interface::tree::interface_node::{InterfaceNodeKind, NodeRevisions};
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use melyth_interface::tree::widget_content::WidgetContent;

use crate::graph_rows::{GraphRows, UI_LAYER, read_nodes};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TreeParent {
    Area,
    Region(RegionType),
    Node(u32),
}

pub struct WalkedNode {
    pub parent: TreeParent,
    pub index: u32,
    pub generation: u32,
    pub kind: InterfaceNodeKind,
    pub revisions: NodeRevisions,
    pub reads: Vec<DataKey>,
}

pub struct WalkedTree {
    pub fingerprint: u64,
    pub shown_regions: Vec<RegionType>,
    pub nodes: Vec<WalkedNode>,
}

impl WalkedTree {
    pub fn has_same_graph(&self, other: &Self) -> bool {
        self.fingerprint == other.fingerprint
            && self.shown_regions == other.shown_regions
            && self.nodes.iter().map(|node| &node.reads).eq(other.nodes.iter().map(|node| &node.reads))
    }

    pub fn widgets(&self) -> impl Iterator<Item = &WalkedNode> {
        self.nodes.iter().filter(|node| node.kind == InterfaceNodeKind::Widget)
    }
}

#[derive(Default)]
pub struct TreeBuilds {
    seen: HashMap<String, (u64, u32)>,
}

impl TreeBuilds {
    fn build_of(&mut self, place: &str, fingerprint: u64) -> u32 {
        let seen = self.seen.entry(place.to_owned()).or_insert((fingerprint, 0));

        if seen.0 != fingerprint {
            *seen = (fingerprint, seen.1 + 1);
        }

        seen.1
    }
}

pub fn walked_area(window: &WindowTree, area: &ScreenArea) -> WalkedTree {
    let widget_tree = area.widget_tree();
    let tree = window.tree();
    let mut shown_regions: Vec<RegionType> = area
        .placed_regions()
        .iter()
        .filter(|placed| !placed.hidden && !placed.too_small && placed.rect.is_some())
        .map(|placed| placed.region)
        .collect();
    let mut nodes = Vec::new();
    let reads_of_node = reads_by_node(tree);
    let area_on_window = widget_tree.area_node().filter(|area_node| hangs_under_window(window, *area_node));
    let (regions_on_window, layers_on_window) = held_under_area(tree, area_on_window);

    for (region, node) in widget_tree.region_nodes() {
        if !shown_regions.contains(region) {
            shown_regions.push(*region);
        }

        let live = tree.node(*node).is_ok_and(|found| found.kind == InterfaceNodeKind::Region);

        if live && regions_on_window.contains(&node.index) {
            walk_children(tree, *node, TreeParent::Region(*region), &reads_of_node, &mut nodes);
        }
    }

    for layer in layers_on_window {
        nodes.push(walked_node(tree, TreeParent::Area, layer, &reads_of_node));
    }

    WalkedTree { fingerprint: fingerprint_of(tree, area_on_window), shown_regions, nodes }
}

pub fn add_walked_tree(rows: &mut GraphRows, builds: &mut TreeBuilds, place: &str, walked: &WalkedTree) -> u32 {
    let build = builds.build_of(place, walked.fingerprint);
    let area_node = format!("area:{place}");

    for region in &walked.shown_regions {
        rows.add_edge(UI_LAYER, area_node.as_str(), "contains", region_node(place, *region));
    }

    let by_index: HashMap<u32, &WalkedNode> = walked.nodes.iter().map(|node| (node.index, node)).collect();

    for node in &walked.nodes {
        let Some(named) = node_name(place, build, node) else { continue };

        let parent = match node.parent {
            TreeParent::Area => area_node.clone(),
            TreeParent::Region(region) => region_node(place, region),
            TreeParent::Node(index) => match by_index.get(&index).and_then(|found| node_name(place, build, found)) {
                Some(parent) => parent,
                None => continue,
            },
        };

        rows.add_edge(UI_LAYER, parent, "contains", named.as_str());

        for read in &node.reads {
            for key in read_nodes(*read) {
                rows.add_edge(UI_LAYER, named.as_str(), "reads", key);
            }
        }
    }

    build
}

pub fn node_name(place: &str, build: u32, node: &WalkedNode) -> Option<String> {
    let kind = match node.kind {
        InterfaceNodeKind::Panel => "panel",
        InterfaceNodeKind::Layout | InterfaceNodeKind::Row => "layout",
        InterfaceNodeKind::Widget => "widget",
        InterfaceNodeKind::ViewportLayer => "layer",
        InterfaceNodeKind::Window
        | InterfaceNodeKind::Workspace
        | InterfaceNodeKind::Area
        | InterfaceNodeKind::Region => return None,
    };

    Some(format!("{kind}:{place}/b{build}n{}", node.index))
}

fn region_node(place: &str, region: RegionType) -> String {
    format!("region:{place}/{region:?}")
}

fn walk_children<Content: WidgetContent>(
    tree: &InterfaceTree<Content>,
    region: InterfaceNodeId,
    parent: TreeParent,
    reads_of_node: &HashMap<u32, Vec<DataKey>>,
    walked: &mut Vec<WalkedNode>,
) {
    let mut pending = vec![(region.index, parent)];

    while let Some((holder, parent)) = pending.pop() {
        let mut child = tree.nodes[holder as usize].first_child;

        while child != NO_NODE_INDEX {
            let node = &tree.nodes[child as usize];

            walked.push(walked_node(tree, parent, child, reads_of_node));
            pending.push((child, TreeParent::Node(child)));
            child = node.next_sibling;
        }
    }
}

fn walked_node<Content: WidgetContent>(
    tree: &InterfaceTree<Content>,
    parent: TreeParent,
    index: u32,
    reads_of_node: &HashMap<u32, Vec<DataKey>>,
) -> WalkedNode {
    let node = &tree.nodes[index as usize];

    WalkedNode {
        parent,
        index,
        generation: node.generation,
        kind: node.kind,
        revisions: node.revisions,
        reads: reads_of_node.get(&index).cloned().unwrap_or_default(),
    }
}

fn hangs_under_window(window: &WindowTree, area_node: InterfaceNodeId) -> bool {
    let tree = window.tree();
    let window_node = window.window_node();
    let Ok(area) = tree.node(area_node) else { return false };

    if area.kind != InterfaceNodeKind::Area || area.parent == NO_NODE_INDEX {
        return false;
    }

    let workspace = &tree.nodes[area.parent as usize];

    if workspace.kind != InterfaceNodeKind::Workspace || workspace.parent != window_node.index {
        return false;
    }

    tree.node(window_node).is_ok_and(|found| found.kind == InterfaceNodeKind::Window && found.parent == NO_NODE_INDEX)
}

fn held_under_area<Content: WidgetContent>(
    tree: &InterfaceTree<Content>,
    area_on_window: Option<InterfaceNodeId>,
) -> (HashSet<u32>, Vec<u32>) {
    let Some(area) = area_on_window else { return (HashSet::new(), Vec::new()) };

    let regions = children_of_kind(tree, area.index, InterfaceNodeKind::Region).into_iter().collect();
    let layers = children_of_kind(tree, area.index, InterfaceNodeKind::ViewportLayer);

    (regions, layers)
}

fn children_of_kind<Content: WidgetContent>(
    tree: &InterfaceTree<Content>,
    holder: u32,
    kind: InterfaceNodeKind,
) -> Vec<u32> {
    let mut found = Vec::new();
    let mut child = tree.nodes[holder as usize].first_child;

    while child != NO_NODE_INDEX {
        let node = &tree.nodes[child as usize];

        if node.kind == kind {
            found.push(child);
        }

        child = node.next_sibling;
    }

    found
}

fn reads_by_node<Content: WidgetContent>(tree: &InterfaceTree<Content>) -> HashMap<u32, Vec<DataKey>> {
    let mut reads: HashMap<u32, Vec<DataKey>> = HashMap::new();

    for (key, readers) in &tree.readers_of_key {
        for reader in readers {
            let live = tree
                .nodes
                .get(reader.node.index as usize)
                .is_some_and(|node| node.generation == reader.node.generation);

            if live {
                reads.entry(reader.node.index).or_default().push(*key);
            }
        }
    }

    for keys in reads.values_mut() {
        keys.sort_unstable();
        keys.dedup();
    }

    reads
}

fn fingerprint_of<Content: WidgetContent>(tree: &InterfaceTree<Content>, area: Option<InterfaceNodeId>) -> u64 {
    let mut hasher = DefaultHasher::new();
    let mut pending: Vec<u32> = area.map(|found| found.index).into_iter().collect();

    while let Some(index) = pending.pop() {
        let node = &tree.nodes[index as usize];

        (index, node.kind as u8, node.parent, node.generation, node.first_child, node.next_sibling).hash(&mut hasher);

        let mut child = node.first_child;

        while child != NO_NODE_INDEX {
            pending.push(child);
            child = tree.nodes[child as usize].next_sibling;
        }
    }

    hasher.finish()
}
