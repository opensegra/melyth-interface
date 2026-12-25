use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use crate::tree::widget_content::WidgetContent;
use melyth_action_values::data_keys::key_field::FieldKey;

impl<Content: WidgetContent> InterfaceTree<Content> {
    pub fn apply_change_set<Refresh>(
        &mut self,
        changed_keys: &[impl Into<FieldKey> + Copy],
        mut refresh: Refresh,
        context: &mut Content::PaintContext<'_>,
    ) -> BlastRadius
    where
        Refresh: FnMut(FieldKey, InterfaceNodeId, &mut Content),
    {
        let mut radius = BlastRadius::default();

        for changed in changed_keys.iter().map(|key| (*key).into()) {
            let Some(readers) = self.readers_of_key.get_mut(&changed.key) else { continue };

            let mut readers = std::mem::take(readers);

            readers.retain(|reader| {
                self.nodes.get(reader.node.index as usize).is_some_and(|node| node.generation == reader.node.generation)
            });
            for reader in readers.iter().copied() {
                if self.read_member(reader).overlaps(changed.member) {
                    radius.add(self.refresh_widget(changed, reader.node, &mut refresh, context));
                }
            }

            if let Some(slot) = self.readers_of_key.get_mut(&changed.key) {
                *slot = readers;
            }
        }

        radius.add(self.lay_out_pending_regions(context));

        radius
    }

    fn refresh_widget<Refresh>(
        &mut self,
        key: FieldKey,
        reader: InterfaceNodeId,
        refresh: &mut Refresh,
        context: &mut Content::PaintContext<'_>,
    ) -> BlastRadius
    where
        Refresh: FnMut(FieldKey, InterfaceNodeId, &mut Content),
    {
        let index = reader.index;
        let width = self.nodes[index as usize].rect.width;
        let Some(content) = self.contents[index as usize].as_mut() else {
            return BlastRadius::default();
        };

        let height_before = content.measure_height(width, context);

        refresh(key, reader, content);

        let keeps_its_height = content.measure_height(width, context) == height_before;

        self.nodes[index as usize].revisions.content += 1;

        let mut radius = BlastRadius { widgets_refreshed: 1, ..BlastRadius::default() };

        if keeps_its_height {
            radius.add(self.paint_widget(index, context));
        } else {
            self.mark_branch_for_layout(index);
        }

        radius
    }

    fn mark_branch_for_layout(&mut self, index: u32) {
        let mut current = index;
        while current != NO_NODE_INDEX && self.nodes[current as usize].kind != InterfaceNodeKind::Region {
            self.mark_needs_layout(current);
            current = self.nodes[current as usize].parent;
        }
    }
}
