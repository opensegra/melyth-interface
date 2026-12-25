use std::collections::HashMap;

use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::components::widget_mark::WidgetMark;
use crate::hit_path::hit_list::HitTarget;
use crate::layout::region_frame::RegionType;
use crate::region::draw_translation::{moved_item, moved_rect, moved_target};
use crate::screen::area_widget_parts::{
    AreaWidgetInputs, ContainerStep, ShownRegion, SortedWidget, WidgetPlace, decoration_id_of, sorted_reads,
};
use crate::screen::draw_list_translation::filled_box;
use crate::screen::part_tree_view::{DrawnSubtree, PartTreeView};
use crate::tree::drawn_item_bounds::drawn_bounds;
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::node_id::{InterfaceNodeId, NO_NODE_INDEX};
use crate::tree::region_tree::RegionPiece;

const DOCK_CONTROL_ID: &str = "Dock.decoration";

struct GraftedRaw {
    widget: SortedWidget,
    rect: PointRect,
    draws: Vec<DrawItem>,
    hits: Vec<HitTarget>,
}

struct ClipWalk {
    stack: Vec<PointRect>,
}

struct GraftWalk<'walk> {
    tree: &'walk InterfaceTree<RegionPiece>,
    reads_by_node: &'walk HashMap<InterfaceNodeId, Vec<FieldKey>>,
    path: Vec<ContainerStep>,
    containers_seen: u32,
    raws: Vec<GraftedRaw>,
}

pub(crate) fn grafted_widgets(
    view: &PartTreeView<'_>,
    inputs: &AreaWidgetInputs<'_>,
    shown: &mut Vec<ShownRegion>,
) -> Vec<SortedWidget> {
    let origin = RegionPoint { x: inputs.content.x, y: inputs.content.y };
    let reads_by_node = reads_by_node(view.tree);
    let mut graft = GraftWalk {
        tree: view.tree,
        reads_by_node: &reads_by_node,
        path: Vec::new(),
        containers_seen: 0,
        raws: Vec::new(),
    };
    let mut walk = ClipWalk { stack: vec![inputs.content] };
    let mut seated = Vec::new();

    if let Some(colour) = view.background {
        let backdrop = decoration(RegionType::Window, vec![DrawItem::RoundBox(filled_box(inputs.content, colour))]);

        seated.push(walk.seated(backdrop));
    }

    for subtree in &view.drawn {
        include_region(shown, subtree.region, inputs);

        let base = walk.stack.len();

        if let Some(clip) = subtree.clip {
            walk.push(moved_rect(clip, origin));
        }

        for raw in graft.subtree_widgets(subtree, origin) {
            seated.push(walk.seated(raw));
        }

        walk.stack.truncate(base);
    }

    let dock_items = inputs.items.get(inputs.translated_len..).unwrap_or_default();

    if !dock_items.is_empty() {
        let mut dock = decoration(RegionType::Window, dock_items.to_vec());

        dock.widget.place.control_id = DOCK_CONTROL_ID.to_owned();
        seated.push(walk.seated(dock));
    }

    seated
}

fn include_region(shown: &mut Vec<ShownRegion>, region: RegionType, inputs: &AreaWidgetInputs<'_>) {
    if shown.iter().any(|held| held.region == region) {
        return;
    }

    shown.push(ShownRegion { region, rect: inputs.content, reads: sorted_reads((inputs.region_reads)(region)) });
}

fn decoration(region: RegionType, draws: Vec<DrawItem>) -> GraftedRaw {
    let place = WidgetPlace { region, control_id: decoration_id_of(region) };

    GraftedRaw {
        widget: SortedWidget::grafted(place, Vec::new(), Vec::new()),
        rect: PointRect::new(0.0, 0.0, 0.0, 0.0),
        draws,
        hits: Vec::new(),
    }
}

fn reads_by_node(tree: &InterfaceTree<RegionPiece>) -> HashMap<InterfaceNodeId, Vec<FieldKey>> {
    let mut reads: HashMap<InterfaceNodeId, Vec<FieldKey>> = HashMap::new();

    for (key, readers) in &tree.readers_of_key {
        for reader in readers.iter().filter(|reader| tree.node(reader.node).is_ok()) {
            reads.entry(reader.node).or_default().push(FieldKey { key: *key, member: tree.read_member(*reader) });
        }
    }

    for held in reads.values_mut() {
        held.sort_unstable();
        held.dedup();
    }

    reads
}

impl GraftWalk<'_> {
    fn subtree_widgets(&mut self, subtree: &DrawnSubtree, origin: RegionPoint) -> Vec<GraftedRaw> {
        let Ok(root_kind) = self.tree.node(subtree.node).map(|root| root.kind) else { return Vec::new() };

        let moved_by = RegionPoint { x: subtree.moved_by.x + origin.x, y: subtree.moved_by.y + origin.y };
        let placed = (subtree.region, moved_by);

        match root_kind {
            InterfaceNodeKind::Region => {
                for child in children_of(self.tree, subtree.node) {
                    self.collect(child, placed);
                }
            }
            _ => self.collect(subtree.node, placed),
        }

        std::mem::take(&mut self.raws)
    }

    fn collect(&mut self, node: InterfaceNodeId, (region, moved_by): (RegionType, RegionPoint)) {
        let Ok(held) = self.tree.node(node).copied() else { return };

        if held.kind != InterfaceNodeKind::Widget {
            self.path.push(ContainerStep { kind: held.kind, ordinal: self.containers_seen });
            self.containers_seen += 1;

            for child in children_of(self.tree, node) {
                self.collect(child, (region, moved_by));
            }

            self.path.pop();

            return;
        }

        let mut draws = Vec::new();
        let mut hits = Vec::new();

        for mark in self.tree.instances_of(node.index) {
            match mark {
                WidgetMark::Draw(drawn) => draws.push(moved_item(drawn, moved_by)),
                WidgetMark::Hit(target) => hits.push(moved_target(target, moved_by)),
                WidgetMark::Empty => {}
            }
        }

        let control_id = hits.first().map_or_else(|| decoration_id_of(region), |target| target.control_id.clone());
        let reads = self.reads_by_node.get(&node).cloned().unwrap_or_default();
        let rect = held.rect;
        let mut widget = SortedWidget::grafted(WidgetPlace { region, control_id }, reads, self.path.clone());

        widget.part = held.part;
        self.raws.push(GraftedRaw {
            widget,
            rect: moved_rect(PointRect::new(rect.x, rect.y, rect.width, rect.height), moved_by),
            draws,
            hits,
        });
    }
}

fn children_of(tree: &InterfaceTree<RegionPiece>, parent: InterfaceNodeId) -> Vec<InterfaceNodeId> {
    let Ok(held) = tree.node(parent) else { return Vec::new() };

    let mut children = Vec::new();
    let mut child = held.first_child;

    while child != NO_NODE_INDEX {
        let node = &tree.nodes[child as usize];

        children.push(InterfaceNodeId { index: child, generation: node.generation });
        child = node.next_sibling;
    }

    children
}

impl ClipWalk {
    fn push(&mut self, rect: PointRect) {
        let top = self.stack.last().copied();
        let clipped = top.map_or(Some(rect), |outer| rect.clipped_to(outer));

        self.stack.push(clipped.unwrap_or(PointRect::new(rect.x, rect.y, 0.0, 0.0)));
    }

    fn seated(&mut self, raw: GraftedRaw) -> SortedWidget {
        let GraftedRaw { mut widget, rect, draws, hits } = raw;
        let mut open: Option<PointRect> = None;
        let mut bounds: Option<PointRect> = None;

        for drawn in draws {
            match drawn {
                DrawItem::ClipPush(clip) => {
                    self.push(clip);
                    continue;
                }
                DrawItem::ClipPop => {
                    if self.stack.len() > 1 {
                        self.stack.pop();
                    }

                    continue;
                }
                _ => {}
            }

            let clip = self.stack.last().copied();

            if open != clip {
                if open.is_some() {
                    widget.marks.push(WidgetMark::Draw(DrawItem::ClipPop));
                }
                if let Some(shown) = clip {
                    widget.marks.push(WidgetMark::Draw(DrawItem::ClipPush(shown)));
                }

                open = clip;
            }

            let seen = drawn_bounds(&drawn).and_then(|drawn_rect| match clip {
                Some(shown) => drawn_rect.clipped_to(shown),
                None => Some(drawn_rect),
            });

            if let Some(seen) = seen {
                bounds = Some(bounds.map_or(seen, |held| held.union(seen)));
            }

            widget.marks.push(WidgetMark::Draw(drawn));
        }

        if open.is_some() {
            widget.marks.push(WidgetMark::Draw(DrawItem::ClipPop));
        }

        for target in hits {
            bounds = Some(bounds.map_or(target.rect, |held| held.union(target.rect)));
            widget.marks.push(WidgetMark::Hit(Box::new(target)));
        }

        widget.bounds = bounds.unwrap_or(rect);

        widget
    }
}
