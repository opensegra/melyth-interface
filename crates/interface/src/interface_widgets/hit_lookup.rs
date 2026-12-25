use crate::hit_path::hit_list::{HitList, HitTarget, WidgetId};
use melyth_interface_draw::point_rect::RegionPoint;

pub fn find_enabled_target_at(hits: &HitList, point: RegionPoint) -> Option<&HitTarget> {
    hits.targets.iter().rev().find(|target| target.enabled && target.rect.contains(point))
}

pub fn find_target_with_widget(hits: &HitList, widget: WidgetId) -> Option<&HitTarget> {
    hits.targets.iter().find(|target| target.widget == widget)
}

pub fn find_target_with_control<'hits>(hits: &'hits HitList, control_id: &str) -> Option<&'hits HitTarget> {
    hits.targets.by_name(control_id)
}
