use crate::tree::blast_radius::BlastRadius;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::region_instance_buffer::RegionInstanceBuffer;
use crate::tree::widget_content::WidgetContent;

pub const CONTAINER_PADDING: f32 = 4.0;

const CENTRED_SPAN_FILLS: u32 = 2;

fn shared_fill_widths(widths: &[(u32, f32, bool)], fill_count: u32, free: f32) -> Vec<f32> {
    let free = free.max(0.0);

    if fill_count != CENTRED_SPAN_FILLS {
        let each = if fill_count == 0 { 0.0 } else { free / fill_count as f32 };

        return vec![each; fill_count as usize];
    }

    let first_fill = widths.iter().position(|(_, _, fills)| *fills).unwrap_or(0);
    let second_fill = widths.iter().rposition(|(_, _, fills)| *fills).unwrap_or(0);
    let before: f32 = widths[..first_fill].iter().map(|(_, width, _)| width).sum();
    let between: f32 = widths[first_fill + 1..second_fill].iter().map(|(_, width, _)| width).sum();
    let after: f32 = widths[second_fill + 1..].iter().map(|(_, width, _)| width).sum();
    let row_width = before + between + after + free;
    let leading = ((row_width - between) / 2.0 - before).clamp(0.0, free);

    vec![leading, free - leading]
}

impl<Content: WidgetContent> InterfaceTree<Content> {
    pub fn set_region_rect(
        &mut self,
        region: InterfaceNodeId,
        rect: TreeNodeRect,
        context: &mut Content::PaintContext<'_>,
    ) -> Result<BlastRadius, InterfaceTreeError> {
        let node = *self.node(region)?;
        if node.kind != InterfaceNodeKind::Region {
            return Err(InterfaceTreeError::NotARegion(region));
        }

        self.nodes[region.index as usize].rect = rect;

        let radius = self.lay_out_region(node.region_slot, true, context);

        Ok(radius)
    }

    pub fn scroll_region(&mut self, region: InterfaceNodeId, offset_y: f32) -> Result<BlastRadius, InterfaceTreeError> {
        let node = *self.node(region)?;
        if node.kind != InterfaceNodeKind::Region {
            return Err(InterfaceTreeError::NotARegion(region));
        }

        let buffer = &mut self.region_buffers[node.region_slot as usize];

        buffer.scroll_offset_y = offset_y;
        buffer.mark_damaged(node.rect);

        Ok(BlastRadius { damage_rects: 1, ..BlastRadius::default() })
    }

    pub fn lay_out_pending_regions(&mut self, context: &mut Content::PaintContext<'_>) -> BlastRadius {
        let mut radius = BlastRadius::default();

        while let Some(slot) = self.regions_to_lay_out.pop() {
            radius.add(self.lay_out_region(slot, false, context));
        }

        radius
    }

    pub fn rebuild_region_whole(
        &mut self,
        region: InterfaceNodeId,
        context: &mut Content::PaintContext<'_>,
    ) -> Result<BlastRadius, InterfaceTreeError> {
        let node = *self.node(region)?;
        if node.kind != InterfaceNodeKind::Region {
            return Err(InterfaceTreeError::NotARegion(region));
        }

        self.region_buffers[node.region_slot as usize] = RegionInstanceBuffer::new(region.index);
        for widget in &mut self.nodes {
            if widget.region_slot == node.region_slot && widget.kind == InterfaceNodeKind::Widget {
                widget.instance_count = 0;
            }
        }

        let radius = self.lay_out_region(node.region_slot, true, context);

        Ok(radius)
    }

    fn lay_out_region(&mut self, slot: u32, everything: bool, context: &mut Content::PaintContext<'_>) -> BlastRadius {
        let region_index = self.region_buffers[slot as usize].region_index;
        let region = self.nodes[region_index as usize];
        let inner = region.rect.inset_by(CONTAINER_PADDING);
        let mut radius = BlastRadius::default();

        let mut y = inner.y;
        let mut reached_change = everything || region.needs_layout;
        let mut child = region.first_child;

        while child != NO_NODE_INDEX {
            let current = self.nodes[child as usize];

            reached_change |= current.needs_layout;

            let unchanged = !current.needs_layout && current.rect.y == y && !everything;

            if current.kind == InterfaceNodeKind::Row {
                let row_rect =
                    TreeNodeRect { x: inner.x, y: region.rect.y, width: inner.width, height: region.rect.height };

                y += self.lay_out_row(child, row_rect, everything, &mut radius, context);
            } else if reached_change && !unchanged {
                y += self.lay_out_node(
                    child,
                    TreeNodeRect { x: inner.x, y, width: inner.width, height: 0.0 },
                    everything,
                    &mut radius,
                    context,
                );
            } else {
                y += current.rect.height;
            }

            child = current.next_sibling;
        }

        self.nodes[region_index as usize].needs_layout = false;
        if everything {
            self.region_buffers[slot as usize].instances.shrink_to_fit();
        }

        radius
    }

    fn lay_out_row(
        &mut self,
        index: u32,
        row_rect: TreeNodeRect,
        everything: bool,
        radius: &mut BlastRadius,
        context: &mut Content::PaintContext<'_>,
    ) -> f32 {
        let mut widths = Vec::new();
        let mut fill_count = 0_u32;
        let mut child = self.nodes[index as usize].first_child;

        radius.nodes_laid_out += 1;

        while child != NO_NODE_INDEX {
            let (width, fills) = self.contents[child as usize]
                .as_ref()
                .map_or((0.0, false), |content| (content.measure_width(row_rect.height, context), content.fills_row()));

            fill_count += u32::from(fills);
            widths.push((child, width, fills));
            child = self.nodes[child as usize].next_sibling;
        }

        let fixed: f32 = widths.iter().filter(|(_, _, fills)| !fills).map(|(_, width, _)| width).sum();
        let mut fill_widths = shared_fill_widths(&widths, fill_count, row_rect.width - fixed).into_iter();
        let mut x = row_rect.x;

        for (widget, measured, fills) in widths {
            let width = match fills {
                true => fill_widths.next().unwrap_or(0.0),
                false => measured,
            };
            let height = self.contents[widget as usize]
                .as_ref()
                .map_or(0.0, |content| content.measure_height(width, context))
                .min(row_rect.height);
            let rect = TreeNodeRect { x, y: row_rect.y + (row_rect.height - height) / 2.0, width, height };

            self.place_widget(widget, rect, everything, radius, context);
            x += width;
        }

        self.nodes[index as usize].rect = row_rect;
        self.nodes[index as usize].needs_layout = false;

        row_rect.height
    }

    fn place_widget(
        &mut self,
        index: u32,
        rect: TreeNodeRect,
        everything: bool,
        radius: &mut BlastRadius,
        context: &mut Content::PaintContext<'_>,
    ) {
        let node = self.nodes[index as usize];
        let moved = rect != node.rect;
        let placed = &mut self.nodes[index as usize];

        radius.nodes_laid_out += 1;
        placed.rect = rect;
        placed.needs_layout = false;
        if moved {
            placed.revisions.layout += 1;
        }

        if moved || everything || node.needs_layout {
            if moved && !everything {
                self.region_buffers[node.region_slot as usize].mark_damaged(node.rect);
                radius.damage_rects += 1;
            }

            radius.add(self.paint_widget(index, context));
        }
    }

    fn lay_out_node(
        &mut self,
        index: u32,
        origin: TreeNodeRect,
        everything: bool,
        radius: &mut BlastRadius,
        context: &mut Content::PaintContext<'_>,
    ) -> f32 {
        let TreeNodeRect { x, y, width, .. } = origin;
        let node = self.nodes[index as usize];

        radius.nodes_laid_out += 1;

        let height = if node.kind == InterfaceNodeKind::Widget {
            self.contents[index as usize].as_ref().map_or(0.0, |content| content.measure_height(width, context))
        } else {
            let mut child_y = y + CONTAINER_PADDING;
            let mut child = node.first_child;

            while child != NO_NODE_INDEX {
                let child_origin = TreeNodeRect {
                    x: x + CONTAINER_PADDING,
                    y: child_y,
                    width: width - 2.0 * CONTAINER_PADDING,
                    height: 0.0,
                };

                child_y += self.lay_out_node(child, child_origin, everything, radius, context);
                child = self.nodes[child as usize].next_sibling;
            }

            child_y - y + CONTAINER_PADDING
        };
        let rect = TreeNodeRect { x, y, width, height };
        let moved = rect != node.rect;
        let laid_out = &mut self.nodes[index as usize];

        laid_out.rect = rect;
        laid_out.needs_layout = false;
        if moved {
            laid_out.revisions.layout += 1;
        }

        if node.kind == InterfaceNodeKind::Widget && (moved || everything || node.needs_layout) {
            if moved && !everything {
                self.region_buffers[node.region_slot as usize].mark_damaged(node.rect);
                radius.damage_rects += 1;
            }

            radius.add(self.paint_widget(index, context));
        }

        height
    }
}
