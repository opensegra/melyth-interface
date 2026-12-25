use crate::hit_path::hit_list::HitAction;
use crate::screen::interface_screen::InterfaceScreen;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_actions::data::DataAction;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_actions::operator_ids::Action;

pub const MATERIAL_SLOTS_ROOT: &str = "material_slots[";

pub const MATERIAL_SLOT_LEAF: &str = ".material";

#[derive(Clone, Debug, PartialEq)]
pub struct DropTarget {
    pub rect: PointRect,
    pub property_path: Option<String>,
}

pub fn drop_target_at(screen: &InterfaceScreen, point: RegionPoint) -> Option<DropTarget> {
    let found = screen
        .every_shown_area()
        .flat_map(|area| area.targets())
        .find(|target| target.enabled && target.rect.contains(point))?;
    let property_path = match &found.action {
        HitAction::SetProperty { field: path, .. } => Some(path.path().to_owned()),
        _ => None,
    };

    Some(DropTarget { rect: found.rect, property_path })
}

pub fn dropped_action(path: &str, payload: &str) -> Option<Action> {
    let parsed = PropertyPath::parse(path).ok()?;
    let on_a_material_slot = path.contains(MATERIAL_SLOTS_ROOT) && path.ends_with(MATERIAL_SLOT_LEAF);

    match on_a_material_slot {
        true => Some(Action::Data(DataAction::DropMaterial { path: parsed, material: payload.to_owned() })),
        false => Some(Action::Data(DataAction::DropName { path: parsed, name: payload.to_owned() })),
    }
}
