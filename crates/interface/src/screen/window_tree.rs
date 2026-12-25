use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;

use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX, TreePartId};
use crate::tree::read_keys::reads_reaching;
use crate::tree::region_tree::RegionPiece;

pub struct WindowTree {
    tree: InterfaceTree<RegionPiece>,
    window: InterfaceNodeId,
    workspace: InterfaceNodeId,
    areas: HashMap<i64, InterfaceNodeId>,
    area_ids: HashMap<u32, i64>,
}

impl Default for WindowTree {
    fn default() -> Self {
        WindowTree::new()
    }
}

impl WindowTree {
    pub fn new() -> WindowTree {
        let mut tree = InterfaceTree::with_capacity(1024);
        let window = tree.add_window(TreePartId::WINDOW);
        let workspace = tree.add_container(window, InterfaceNodeKind::Workspace, TreePartId::WINDOW).unwrap_or(window);

        WindowTree { tree, window, workspace, areas: HashMap::new(), area_ids: HashMap::new() }
    }

    pub fn tree(&self) -> &InterfaceTree<RegionPiece> {
        &self.tree
    }

    pub(crate) fn tree_mut(&mut self) -> &mut InterfaceTree<RegionPiece> {
        &mut self.tree
    }

    pub fn window_node(&self) -> InterfaceNodeId {
        self.window
    }

    pub fn workspace_node(&self) -> InterfaceNodeId {
        self.workspace
    }

    pub fn area_node(&self, area_id: i64) -> Option<InterfaceNodeId> {
        self.areas.get(&area_id).copied().filter(|node| self.tree.node(*node).is_ok())
    }

    pub fn area_ids(&self) -> impl Iterator<Item = i64> + '_ {
        self.areas.keys().copied()
    }

    pub fn replace_area(&mut self, area_id: i64, part: TreePartId) -> Result<InterfaceNodeId, InterfaceTreeError> {
        self.remove_area(area_id);

        let area = self.tree.add_container(self.workspace, InterfaceNodeKind::Area, part)?;

        self.areas.insert(area_id, area);
        self.area_ids.insert(area.index, area_id);

        Ok(area)
    }

    pub fn remove_area(&mut self, area_id: i64) -> BlastRadius {
        let Some(radius) = self.removed_area_nodes(area_id) else { return BlastRadius::default() };

        self.forget_dead_readers();

        radius
    }

    pub fn keep_areas(&mut self, shown: &BTreeSet<i64>) -> BlastRadius {
        let gone: Vec<i64> = self.areas.keys().copied().filter(|area_id| !shown.contains(area_id)).collect();
        let mut radius = BlastRadius::default();

        for area_id in &gone {
            radius.add(self.removed_area_nodes(*area_id).unwrap_or_default());
        }

        if !gone.is_empty() {
            self.forget_dead_readers();
        }

        radius
    }

    fn removed_area_nodes(&mut self, area_id: i64) -> Option<BlastRadius> {
        let area = self.areas.remove(&area_id)?;

        self.area_ids.remove(&area.index);

        let radius = self.tree.remove_subtree(area).unwrap_or_default();

        self.tree.regions_to_lay_out.clear();

        Some(radius)
    }

    pub fn area_of(&self, node: InterfaceNodeId) -> Option<i64> {
        let mut current = self.tree.node(node).ok().map(|_| node.index)?;

        while current != NO_NODE_INDEX {
            let held = &self.tree.nodes[current as usize];

            if held.kind == InterfaceNodeKind::Area {
                let area_id = self.area_ids.get(&current).copied()?;
                let current_node = InterfaceNodeId { index: current, generation: held.generation };

                return (self.areas.get(&area_id) == Some(&current_node)).then_some(area_id);
            }

            current = held.parent;
        }

        None
    }

    pub fn widgets_reading(&self, changed: FieldKey) -> Vec<InterfaceNodeId> {
        let mut reached = Vec::new();

        for read in reads_reaching(changed.key) {
            let Some(readers) = self.tree.readers_of_key.get(&read) else { continue };

            reached.extend(
                readers
                    .iter()
                    .filter(|reader| self.tree.node(reader.node).is_ok())
                    .filter(|reader| self.tree.read_member(**reader).overlaps(changed.member))
                    .map(|reader| reader.node),
            );
        }

        reached.sort_unstable_by_key(|node| (node.index, node.generation));
        reached.dedup();

        reached
    }

    pub fn areas_reading(&self, changed: &[DataKey]) -> BTreeSet<i64> {
        changed
            .iter()
            .flat_map(|key| self.widgets_reading(FieldKey::whole(*key)))
            .filter_map(|widget| self.area_of(widget))
            .collect()
    }

    fn forget_dead_readers(&mut self) {
        let nodes = &self.tree.nodes;

        self.tree.readers_of_key.retain(|_, readers| {
            readers.retain(|reader| {
                nodes.get(reader.node.index as usize).is_some_and(|node| node.generation == reader.node.generation)
            });

            !readers.is_empty()
        });
    }
}
