use crate::layout::layout_leaf::{LeafNeighbours, measure_layout_leaf, paint_layout_leaf};
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::tree::node_rect::TreeNodeRect;
use crate::tree::widget_content::WidgetContent;
use melyth_interface_draw::point_rect::PointRect;

use crate::components::component_kind::{ComponentKind, component_of_leaf};
use crate::components::component_paint_context::ComponentPaintContext;
use crate::components::widget_mark::WidgetMark;
use crate::panels::panel_row::PanelRow;

#[derive(Clone, Debug, PartialEq)]
pub struct LeafWidget {
    pub leaf: PanelRow,
    pub neighbours: LeafNeighbours,
}

impl LeafWidget {
    pub fn kind(&self) -> Option<ComponentKind> {
        component_of_leaf(&self.leaf)
    }
}

impl WidgetContent for LeafWidget {
    type Item = WidgetMark;
    type PaintContext<'frame> = ComponentPaintContext;

    fn measure_height(&self, _width: f32, context: &mut ComponentPaintContext) -> f32 {
        measure_layout_leaf(&self.leaf, context.property_split, &context.theme)
    }

    fn paint_items(&self, rect: TreeNodeRect, context: &mut ComponentPaintContext, items: &mut Vec<WidgetMark>) {
        let mut leaf_context = LeafPaintContext {
            values: &context.values,
            states: &context.states,
            theme: &context.theme,
            atlas: &mut context.atlas,
            property_split: context.property_split,
            zoom: 1.0,
        };
        let painted = paint_layout_leaf(
            &self.leaf,
            PointRect::new(rect.x, rect.y, rect.width, rect.height),
            self.neighbours,
            &mut leaf_context,
        );

        items.extend(painted.draw.items.into_iter().map(WidgetMark::Draw));
        items.extend(painted.hits.targets.into_iter().map(|target| WidgetMark::Hit(Box::new(target))));
    }
}
