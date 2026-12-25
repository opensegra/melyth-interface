pub mod sorted_panels;

use crate::hit_path::hit_list::{HitAction, HitList};
use crate::hit_path::region_event::{CursorShape, LogicalPointerButton, RegionEvent};
use melyth_interface_draw::point_rect::RegionPoint;

use melyth_screen_values::panel_order::{PanelHeader, PanelOrder};

const DRAG_START_POINTS: f32 = 4.0;

#[derive(Clone, Debug, PartialEq)]
struct HeldPanel {
    id: String,
    from_y: f32,
    moved: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PanelDragAnswer {
    Took,
    Hovering,
    Moved,
    Dropped,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct PanelColumnDrag {
    order: Vec<String>,
    held: Option<HeldPanel>,
}

impl PanelColumnDrag {
    pub fn order(&self) -> &[String] {
        &self.order
    }

    pub fn restore(&mut self, order: Vec<String>) {
        self.order = order;
    }

    pub fn cursor(answer: PanelDragAnswer) -> CursorShape {
        match answer {
            PanelDragAnswer::Dropped => CursorShape::Arrow,
            _ => CursorShape::Hand,
        }
    }

    pub fn arranged(&self, generated: &[String]) -> Vec<String> {
        PanelOrder::arranged(generated, &self.order)
    }

    pub fn sorted_ids(&self, generated: &[String]) -> Vec<String> {
        if self.order.is_empty() { generated.to_vec() } else { self.arranged(generated) }
    }

    pub fn respond(&mut self, event: &RegionEvent, hits: &HitList) -> Option<PanelDragAnswer> {
        match event {
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } => {
                let id = Self::grip_at(hits, *point)?;

                self.held = Some(HeldPanel { id, from_y: point.y, moved: false });

                Some(PanelDragAnswer::Took)
            }
            RegionEvent::PointerMoved { point, .. } if self.held.is_none() => {
                Self::grip_at(hits, *point).map(|_| PanelDragAnswer::Hovering)
            }
            RegionEvent::PointerMoved { point, .. } => self.move_held(point.y, hits),
            RegionEvent::PointerReleased { .. } => {
                let held = self.held.take()?;

                held.moved.then_some(PanelDragAnswer::Dropped)
            }
            _ => None,
        }
    }

    fn move_held(&mut self, pointer_y: f32, hits: &HitList) -> Option<PanelDragAnswer> {
        let held = self.held.as_ref()?;
        if !held.moved && (pointer_y - held.from_y).abs() < DRAG_START_POINTS {
            return None;
        }

        let id = held.id.clone();
        let headers = Self::headers(hits);
        let wanted = PanelOrder::dropping(&id, f64::from(pointer_y), &headers);

        if let Some(held) = self.held.as_mut() {
            held.moved = true;
        }
        if wanted == self.order {
            return Some(PanelDragAnswer::Hovering);
        }

        self.order = PanelOrder::saved(&wanted, &self.order);

        Some(PanelDragAnswer::Moved)
    }

    fn grip_at(hits: &HitList, point: RegionPoint) -> Option<String> {
        let target = hits.target_at(point)?;
        let HitAction::DragArea { control_id } = &target.action else { return None };

        Some(control_id.clone())
    }

    fn headers(hits: &HitList) -> Vec<PanelHeader> {
        hits.targets
            .iter()
            .filter_map(|target| match &target.action {
                HitAction::DragArea { control_id } => Some(PanelHeader {
                    id: control_id.clone(),
                    mid_y: f64::from(target.rect.y + target.rect.height * 0.5),
                }),
                _ => None,
            })
            .collect()
    }
}
