use crate::tree::node_rect::TreeNodeRect;

pub trait WidgetContent {
    type Item: Clone + Default;
    type PaintContext<'frame>;

    fn measure_height(&self, width: f32, context: &mut Self::PaintContext<'_>) -> f32;

    fn measure_width(&self, _row_height: f32, _context: &mut Self::PaintContext<'_>) -> f32 {
        0.0
    }

    fn fills_row(&self) -> bool {
        false
    }

    fn paint_items(&self, rect: TreeNodeRect, context: &mut Self::PaintContext<'_>, items: &mut Vec<Self::Item>);
}
