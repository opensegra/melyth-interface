use crate::hit_path::hit_list::WidgetId;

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
