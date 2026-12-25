use crate::tree::widget_reads::WidgetReads;
use std::ops::Range;

use melyth_action_values::data_keys::DataKey;
use melyth_interface_draw::draw_list::DrawItem;

use crate::components::widget_mark::WidgetMark;
use crate::fields::panel_field::known_field_key;
use crate::hit_path::hit_list::{HitAction, HitTarget};
use crate::tree::interface_node::InterfaceNodeKind;
use crate::tree::interface_tree::InterfaceTree;
use crate::tree::interface_tree_error::InterfaceTreeError;
use crate::tree::node_id::{InterfaceNodeId, TreePartId};
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::region_tree::RegionPiece;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PlacedWidget {
    pub control_id: String,
    pub draws: Vec<Range<usize>>,
    pub targets: Vec<Range<usize>>,
    pub reads: Vec<DataKey>,
}

impl PlacedWidget {
    pub fn of_ranges(control_id: String, draw: Range<usize>, targets: Range<usize>) -> PlacedWidget {
        PlacedWidget { control_id, draws: vec![draw], targets: vec![targets], reads: Vec::new() }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WidgetPlacer {
    placed: Vec<PlacedWidget>,
    draw_from: usize,
}

impl WidgetPlacer {
    pub fn note_hit(&mut self, control_id: &str, draw_length: usize, target_at: usize) {
        self.placed.push(PlacedWidget::of_ranges(
            control_id.to_owned(),
            self.draw_from.min(draw_length)..draw_length,
            target_at..target_at + 1,
        ));
        self.draw_from = draw_length;
    }

    pub fn take(&mut self) -> Vec<PlacedWidget> {
        self.draw_from = 0;

        std::mem::take(&mut self.placed)
    }
}

#[derive(Clone, Default)]
pub struct PlacedTree {
    tree: InterfaceTree<RegionPiece>,
    widgets: Vec<(InterfaceNodeId, WidgetReads)>,
}

impl PlacedTree {
    pub fn of_placed(draw: &[DrawItem], targets: &[HitTarget], placed: &[PlacedWidget]) -> PlacedTree {
        let mut built = PlacedTree { tree: InterfaceTree::with_capacity(placed.len() + 4), widgets: Vec::new() };

        if built.add_widgets(draw, targets, placed).is_err() {
            built = PlacedTree::default();
        }

        built
    }

    fn add_widgets(
        &mut self,
        draw: &[DrawItem],
        targets: &[HitTarget],
        placed: &[PlacedWidget],
    ) -> Result<(), InterfaceTreeError> {
        let window = self.tree.add_window(TreePartId::PLACED);
        let workspace = self.tree.add_container(window, InterfaceNodeKind::Workspace, TreePartId::PLACED)?;
        let area = self.tree.add_container(workspace, InterfaceNodeKind::Area, TreePartId::PLACED)?;
        let region = self.tree.add_container(area, InterfaceNodeKind::Region, TreePartId::PLACED)?;

        for widget_placed in placed {
            let held_targets: Vec<&HitTarget> =
                widget_placed.targets.iter().filter_map(|range| targets.get(range.clone())).flatten().collect();
            let marks: Vec<WidgetMark> = widget_placed
                .draws
                .iter()
                .filter_map(|range| draw.get(range.clone()))
                .flatten()
                .cloned()
                .map(WidgetMark::Draw)
                .chain(held_targets.iter().map(|target| WidgetMark::Hit(Box::new((*target).clone()))))
                .collect();
            let mut reads: Vec<DataKey> = widget_placed.reads.clone();

            reads.extend(held_targets.iter().filter_map(|target| match &target.action {
                HitAction::SetProperty { field: path, .. } => known_field_key(path),
                _ => None,
            }));
            reads.sort_unstable();
            reads.dedup();

            let rect = held_targets.first().map(|target| target.rect).unwrap_or_default();
            let widget =
                self.tree.add_widget(region, TreePartId::PLACED, RegionPiece::Decoration { marks: marks.clone() }, &reads)?;

            self.tree.seat_painted(
                widget,
                TreeNodeRect { x: rect.x, y: rect.y, width: rect.width, height: rect.height },
                &marks,
            );
            self.widgets.push((widget, WidgetReads { control_id: widget_placed.control_id.clone(), reads }));
        }

        Ok(())
    }

    pub fn widget_reads(&self) -> impl Iterator<Item = &WidgetReads> {
        self.widgets.iter().map(|(_, reads)| reads)
    }

    pub fn widget_count(&self) -> usize {
        self.tree.widget_count()
    }
}

impl std::fmt::Debug for PlacedTree {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("PlacedTree").field("widgets", &self.widgets.len()).finish()
    }
}

impl PartialEq for PlacedTree {
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}
