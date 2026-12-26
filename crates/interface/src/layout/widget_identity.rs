use std::collections::HashMap;

use crate::hit_path::hit_list::WidgetId;
use crate::hit_path::property_standing::PropertyStanding;

const FNV_OFFSET_BASIS: u32 = 0x811c_9dc5;
const FNV_PRIME: u32 = 0x0100_0193;
const ELEMENT_SEPARATOR: u8 = 0x1f;

fn hash_bytes(seed: u32, bytes: &[u8]) -> u32 {
    bytes.iter().fold(seed, |hash, byte| (hash ^ u32::from(*byte)).wrapping_mul(FNV_PRIME))
}

pub fn widget_id_of(control_id: &str) -> WidgetId {
    WidgetId(hash_bytes(FNV_OFFSET_BASIS, control_id.as_bytes()))
}

pub fn widget_id_of_element(control_id: &str, element: u8) -> WidgetId {
    let control_hash = hash_bytes(FNV_OFFSET_BASIS, control_id.as_bytes());

    WidgetId(hash_bytes(control_hash, &[ELEMENT_SEPARATOR, element]))
}

fn element_of_path(path: &str) -> Option<(&str, u8)> {
    let (whole, element) = path.strip_suffix(']')?.rsplit_once('[')?;

    element.parse().ok().map(|element| (whole, element))
}

pub fn standings_by_widget(standings: &HashMap<String, PropertyStanding>) -> HashMap<WidgetId, PropertyStanding> {
    let whole = standings.iter().map(|(path, standing)| (widget_id_of(path), *standing));
    let elements = standings.iter().filter_map(|(path, standing)| {
        let (of_path, element) = element_of_path(path)?;

        Some((widget_id_of_element(of_path, element), *standing))
    });

    whole.chain(elements).collect()
}
