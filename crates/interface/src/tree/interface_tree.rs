use std::collections::HashMap;

use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::{InterfaceNode, InterfaceNodeKind};
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::region_instance_buffer::RegionInstanceBuffer;
use crate::tree::widget_content::WidgetContent;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::field_member::FieldMember;

pub const NO_READ_KEYS: &[FieldKey] = &[];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyReader {
    pub member_index: u32,
    pub node: InterfaceNodeId,
}

pub struct InterfaceTree<Content: WidgetContent> {
    pub nodes: Vec<InterfaceNode>,
    pub contents: Vec<Option<Content>>,
    pub region_buffers: Vec<RegionInstanceBuffer<Content::Item>>,
    pub painted_scratch: Vec<Content::Item>,
    pub readers_of_key: HashMap<DataKey, Vec<KeyReader>>,
    pub regions_to_lay_out: Vec<u32>,
    free_indices: Vec<u32>,
    free_region_slots: Vec<u32>,
    read_members: Vec<FieldMember>,
    read_member_indices: HashMap<FieldMember, u32>,
}

impl<Content: WidgetContent> Default for InterfaceTree<Content> {
    fn default() -> Self {
        InterfaceTree {
            nodes: Vec::new(),
            contents: Vec::new(),
            region_buffers: Vec::new(),
            painted_scratch: Vec::new(),
            readers_of_key: HashMap::new(),
            regions_to_lay_out: Vec::new(),
            free_indices: Vec::new(),
            free_region_slots: Vec::new(),
            read_members: vec![FieldMember::WHOLE],
            read_member_indices: HashMap::from([(FieldMember::WHOLE, 0)]),
        }
    }
}

impl<Content: WidgetContent + Clone> Clone for InterfaceTree<Content>
where
    Content::Item: Clone,
{
    fn clone(&self) -> Self {
        InterfaceTree {
            nodes: self.nodes.clone(),
            contents: self.contents.clone(),
            region_buffers: self.region_buffers.clone(),
            painted_scratch: Vec::new(),
            readers_of_key: self.readers_of_key.clone(),
            regions_to_lay_out: self.regions_to_lay_out.clone(),
            free_indices: self.free_indices.clone(),
            free_region_slots: self.free_region_slots.clone(),
            read_members: self.read_members.clone(),
            read_member_indices: self.read_member_indices.clone(),
        }
    }
}

impl<Content: WidgetContent> InterfaceTree<Content> {
    pub fn with_capacity(nodes: usize) -> Self {
        InterfaceTree { nodes: Vec::with_capacity(nodes), contents: Vec::with_capacity(nodes), ..Self::default() }
    }

    pub fn add_window(&mut self, part: TreePartId) -> InterfaceNodeId {
        self.allocate_node(InterfaceNodeKind::Window, NO_NODE_INDEX, part, None)
    }

    pub fn add_container(
        &mut self,
        parent: InterfaceNodeId,
        kind: InterfaceNodeKind,
        part: TreePartId,
    ) -> Result<InterfaceNodeId, InterfaceTreeError> {
        let parent_kind = self.node(parent)?.kind;
        if kind == InterfaceNodeKind::Widget || !parent_kind.accepts_child(kind) {
            return Err(InterfaceTreeError::ChildNotAllowed { parent: parent_kind, child: kind });
        }

        let added = self.allocate_node(kind, parent.index, part, None);

        self.link_last_child(parent.index, added.index);
        self.assign_region_slot(added.index, parent.index);

        Ok(added)
    }

    pub fn add_widget(
        &mut self,
        parent: InterfaceNodeId,
        part: TreePartId,
        content: Content,
        read_keys: &[impl Into<FieldKey> + Copy],
    ) -> Result<InterfaceNodeId, InterfaceTreeError> {
        let parent_kind = self.node(parent)?.kind;
        if !parent_kind.accepts_child(InterfaceNodeKind::Widget) {
            return Err(InterfaceTreeError::ChildNotAllowed { parent: parent_kind, child: InterfaceNodeKind::Widget });
        }

        let added = self.allocate_node(InterfaceNodeKind::Widget, parent.index, part, Some(content));

        self.link_last_child(parent.index, added.index);
        self.assign_region_slot(added.index, parent.index);
        for read in read_keys.iter().map(|key| (*key).into()) {
            let member_index = self.interned_read_member(read.member);

            self.readers_of_key.entry(read.key).or_default().push(KeyReader { member_index, node: added });
        }

        Ok(added)
    }

    pub fn remove_subtree(&mut self, removed: InterfaceNodeId) -> Result<BlastRadius, InterfaceTreeError> {
        self.node(removed)?;

        let parent = self.nodes[removed.index as usize].parent;

        if parent != NO_NODE_INDEX {
            self.unlink_child(parent, removed.index);
            self.mark_needs_layout(parent);
        }

        let mut radius = BlastRadius::default();
        let mut pending = vec![removed.index];
        let mut parents_first = Vec::new();

        while let Some(index) = pending.pop() {
            let mut child = self.nodes[index as usize].first_child;

            while child != NO_NODE_INDEX {
                pending.push(child);
                child = self.nodes[child as usize].next_sibling;
            }

            parents_first.push(index);
        }

        for index in parents_first.into_iter().rev() {
            radius.add(self.free_node(index));
        }

        Ok(radius)
    }

    pub fn node(&self, id: InterfaceNodeId) -> Result<&InterfaceNode, InterfaceTreeError> {
        match self.nodes.get(id.index as usize) {
            Some(node) if node.generation == id.generation => Ok(node),
            _ => Err(InterfaceTreeError::StaleNode(id)),
        }
    }

    pub fn content(&self, id: InterfaceNodeId) -> Result<Option<&Content>, InterfaceTreeError> {
        self.node(id)?;

        Ok(self.contents[id.index as usize].as_ref())
    }

    pub fn region_buffer(
        &self,
        region: InterfaceNodeId,
    ) -> Result<&RegionInstanceBuffer<Content::Item>, InterfaceTreeError> {
        let node = self.node(region)?;
        if node.kind != InterfaceNodeKind::Region {
            return Err(InterfaceTreeError::NotARegion(region));
        }

        Ok(&self.region_buffers[node.region_slot as usize])
    }

    pub fn clear_frame_changes(&mut self) {
        for buffer in &mut self.region_buffers {
            buffer.clear_frame_changes();
        }
    }

    pub fn widget_count(&self) -> usize {
        self.contents.iter().filter(|content| content.is_some()).count()
    }

    pub fn tree_and_instance_bytes(&self) -> usize {
        let nodes = self.nodes.capacity() * std::mem::size_of::<InterfaceNode>();
        let buffers: usize = self.region_buffers.iter().map(RegionInstanceBuffer::memory_bytes).sum();

        nodes + buffers
    }

    pub fn key_index_bytes(&self) -> usize {
        let readers: usize =
            self.readers_of_key.values().map(|readers| readers.capacity() * std::mem::size_of::<KeyReader>()).sum();
        let index_slots = self.readers_of_key.capacity()
            * (std::mem::size_of::<DataKey>() + std::mem::size_of::<Vec<KeyReader>>() + 1);
        let members = self.read_members.capacity() * std::mem::size_of::<FieldMember>()
            + self.read_member_indices.capacity()
                * (std::mem::size_of::<FieldMember>() + std::mem::size_of::<u32>() + 1);

        readers + index_slots + members
    }

    pub fn read_member(&self, reader: KeyReader) -> FieldMember {
        self.read_members.get(reader.member_index as usize).copied().unwrap_or(FieldMember::WHOLE)
    }

    fn interned_read_member(&mut self, member: FieldMember) -> u32 {
        if let Some(index) = self.read_member_indices.get(&member) {
            return *index;
        }

        let index = self.read_members.len() as u32;

        self.read_members.push(member);
        self.read_member_indices.insert(member, index);

        index
    }

    pub fn region_nodes(&self) -> impl Iterator<Item = InterfaceNodeId> + '_ {
        self.region_buffers.iter().filter(|buffer| buffer.region_index != NO_NODE_INDEX).map(|buffer| {
            let index = buffer.region_index;
            InterfaceNodeId { index, generation: self.nodes[index as usize].generation }
        })
    }

    pub fn paint_widget(&mut self, index: u32, context: &mut Content::PaintContext<'_>) -> BlastRadius {
        let node = self.nodes[index as usize];
        let Some(content) = self.contents[index as usize].as_ref() else {
            return BlastRadius::default();
        };

        self.painted_scratch.clear();
        content.paint_items(node.rect, context, &mut self.painted_scratch);

        self.write_painted_scratch(index)
    }

    pub fn seat_painted(
        &mut self,
        widget: InterfaceNodeId,
        rect: TreeNodeRect,
        painted: &[Content::Item],
    ) -> BlastRadius {
        let seated = &mut self.nodes[widget.index as usize];

        seated.rect = rect;
        seated.needs_layout = false;
        self.painted_scratch.clear();
        self.painted_scratch.extend_from_slice(painted);

        self.write_painted_scratch(widget.index)
    }

    pub fn seat_painted_with(
        &mut self,
        widget: InterfaceNodeId,
        rect: TreeNodeRect,
        count: usize,
        write: impl FnOnce(&mut [Content::Item]),
    ) -> BlastRadius {
        let seated = &mut self.nodes[widget.index as usize];

        seated.rect = rect;
        seated.needs_layout = false;

        self.write_painted(widget.index, count as u32, write)
    }

    fn write_painted_scratch(&mut self, index: u32) -> BlastRadius {
        let scratch = std::mem::take(&mut self.painted_scratch);
        let radius = self.write_painted(index, scratch.len() as u32, |slots| slots.clone_from_slice(&scratch));

        self.painted_scratch = scratch;

        radius
    }

    fn write_painted(&mut self, index: u32, count: u32, write: impl FnOnce(&mut [Content::Item])) -> BlastRadius {
        let node = self.nodes[index as usize];
        let buffer = &mut self.region_buffers[node.region_slot as usize];
        let start = if u32::from(node.instance_count) == count {
            node.instance_start
        } else {
            buffer.release_range(node.instance_start, u32::from(node.instance_count));
            buffer.reserve_range(count)
        };
        let range = start..start + count;

        write(&mut buffer.instances[range.start as usize..range.end as usize]);
        buffer.mark_uploaded(range);
        buffer.mark_damaged(node.rect);

        let painted = &mut self.nodes[index as usize];

        painted.instance_start = start;
        painted.instance_count = count as u16;
        painted.revisions.paint += 1;

        BlastRadius {
            widgets_repainted: 1,
            instances_rewritten: count,
            upload_bytes: u64::from(count) * std::mem::size_of::<Content::Item>() as u64,
            damage_rects: 1,
            ..BlastRadius::default()
        }
    }

    pub fn mark_needs_layout(&mut self, index: u32) {
        let node = &mut self.nodes[index as usize];

        node.needs_layout = true;

        let region_slot = node.region_slot;

        if region_slot != NO_NODE_INDEX && !self.regions_to_lay_out.contains(&region_slot) {
            self.regions_to_lay_out.push(region_slot);
        }
    }

    pub fn instances_of(&self, index: u32) -> &[Content::Item] {
        let node = &self.nodes[index as usize];
        let start = node.instance_start as usize;

        &self.region_buffers[node.region_slot as usize].instances[start..start + node.instance_count as usize]
    }

    fn allocate_node(
        &mut self,
        kind: InterfaceNodeKind,
        parent: u32,
        part: TreePartId,
        content: Option<Content>,
    ) -> InterfaceNodeId {
        if let Some(index) = self.free_indices.pop() {
            let generation = self.nodes[index as usize].generation + 1;

            self.nodes[index as usize] = InterfaceNode::new_child(kind, parent, part, generation);
            self.contents[index as usize] = content;

            return InterfaceNodeId { index, generation };
        }

        let index = self.nodes.len() as u32;

        self.nodes.push(InterfaceNode::new_child(kind, parent, part, 0));
        self.contents.push(content);

        InterfaceNodeId { index, generation: 0 }
    }

    fn link_last_child(&mut self, parent: u32, child: u32) {
        let previous_last = self.nodes[parent as usize].last_child;

        if previous_last == NO_NODE_INDEX {
            self.nodes[parent as usize].first_child = child;
        } else {
            self.nodes[previous_last as usize].next_sibling = child;
        }

        self.nodes[parent as usize].last_child = child;
    }

    fn unlink_child(&mut self, parent: u32, child: u32) {
        let mut previous = NO_NODE_INDEX;
        let mut current = self.nodes[parent as usize].first_child;

        while current != NO_NODE_INDEX && current != child {
            previous = current;
            current = self.nodes[current as usize].next_sibling;
        }

        let next = self.nodes[child as usize].next_sibling;

        if previous == NO_NODE_INDEX {
            self.nodes[parent as usize].first_child = next;
        } else {
            self.nodes[previous as usize].next_sibling = next;
        }

        if self.nodes[parent as usize].last_child == child {
            self.nodes[parent as usize].last_child = previous;
        }
    }

    fn assign_region_slot(&mut self, index: u32, parent: u32) {
        let slot = if self.nodes[index as usize].kind == InterfaceNodeKind::Region {
            match self.free_region_slots.pop() {
                Some(freed) => {
                    self.region_buffers[freed as usize] = RegionInstanceBuffer::new(index);
                    freed
                }
                None => {
                    self.region_buffers.push(RegionInstanceBuffer::new(index));
                    (self.region_buffers.len() - 1) as u32
                }
            }
        } else {
            self.nodes[parent as usize].region_slot
        };

        self.nodes[index as usize].region_slot = slot;
    }

    fn free_node(&mut self, index: u32) -> BlastRadius {
        let node = self.nodes[index as usize];
        let mut radius = BlastRadius::default();

        if node.region_slot != NO_NODE_INDEX && node.instance_count > 0 {
            let buffer = &mut self.region_buffers[node.region_slot as usize];

            buffer.release_range(node.instance_start, u32::from(node.instance_count));
            buffer.mark_damaged(node.rect);
            radius.instances_rewritten = u32::from(node.instance_count);
            radius.upload_bytes = u64::from(node.instance_count) * std::mem::size_of::<Content::Item>() as u64;
            radius.damage_rects = 1;
        }

        if node.kind == InterfaceNodeKind::Region {
            self.region_buffers[node.region_slot as usize] = RegionInstanceBuffer::new(NO_NODE_INDEX);
            self.regions_to_lay_out.retain(|slot| *slot != node.region_slot);
            self.free_region_slots.push(node.region_slot);
        }

        self.contents[index as usize] = None;

        let freed = &mut self.nodes[index as usize];

        freed.first_child = NO_NODE_INDEX;
        freed.last_child = NO_NODE_INDEX;
        freed.next_sibling = NO_NODE_INDEX;
        freed.instance_count = 0;
        freed.generation += 1;
        self.free_indices.push(index);

        radius
    }
}
