use crate::hit_path::hit_list::{HitList, WidgetId};
use melyth_interface_draw::point_rect::RegionPoint;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct BarPointerStates {
    pub hovered: Option<WidgetId>,
    pub pressed: Option<WidgetId>,
}

pub fn target_index_at(hits: &HitList, point: RegionPoint) -> Option<usize> {
    hits.targets.iter().rposition(|target| target.enabled && target.rect.contains(point))
}

pub fn widget_at(hits: &HitList, point: RegionPoint) -> Option<WidgetId> {
    target_index_at(hits, point).and_then(|index| hits.targets.get(index)).map(|target| target.widget)
}

pub fn tooltip_of(hits: &HitList, widget: Option<WidgetId>) -> Option<&str> {
    let widget = widget?;

    hits.targets.iter().find(|target| target.widget == widget)?.tooltip.as_deref()
}
