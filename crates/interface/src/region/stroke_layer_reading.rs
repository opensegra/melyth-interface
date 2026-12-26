use melyth_actions::grease_pencil_data_action::{GreasePencilDataAction, PropertyTarget};
use melyth_actions::operator_ids::Action;
use melyth_engine_session::part_lists::StrokeLayerLists;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::panels::properties_content::ListContent;
use crate::panels::stroke_layer_rows::{LAYER_TREE_LIST, MASK_HIDE, MASK_INVERT, MASK_LAYERS_LIST, MASK_PATH_PREFIX};
use crate::region::live_property::LiveProperty;
use crate::region::melyth_region_lists::{ATTRIBUTES, listed};
use crate::region::text_editor_rows::settable_row;

const ACTIVE_LAYER_READ: &str = "GreasePencilv3Layers.active";
const ACTIVE_GROUP_READ: &str = "GreasePencilv3LayerGroup.active";
const ACTIVE_MASK_INDEX: &str = "active_mask_index";

pub fn active_stroke_layers(engine: &dyn SnapshotReads) -> Option<StrokeLayerLists> {
    engine.part_lists(engine.active_part()?).stroke_layers
}

pub fn stroke_layer_reads(lists: &StrokeLayerLists) -> [(&'static str, ShownValue); 2] {
    let layer_is_active = lists.active_layer.is_some();
    let group_is_active = !layer_is_active && lists.active_row.is_some();

    [(ACTIVE_LAYER_READ, ShownValue::Flag(layer_is_active)), (ACTIVE_GROUP_READ, ShownValue::Flag(group_is_active))]
}

pub fn stroke_layer_list_rows(lists: &StrokeLayerLists) -> Vec<(String, ListContent)> {
    let layers = lists.tree.iter().map(|row| row.name.clone()).collect();
    let masks = lists.masks.iter().map(|mask| mask.layer_name.clone()).collect();

    vec![
        (LAYER_TREE_LIST.to_owned(), listed(layers, lists.active_row)),
        (MASK_LAYERS_LIST.to_owned(), listed(masks, lists.active_mask)),
        (ATTRIBUTES.to_owned(), listed(lists.attributes.names.clone(), lists.attributes.active)),
    ]
}

pub fn stroke_list_row_action(engine: &dyn SnapshotReads, list: &str, (index, name): (usize, &str)) -> Option<Action> {
    let built = match list {
        LAYER_TREE_LIST => GreasePencilDataAction::LayerNodeActive { name: name.to_owned() },
        MASK_LAYERS_LIST => GreasePencilDataAction::PropertySet {
            target: Some(PropertyTarget::Node(active_stroke_layers(engine)?.active_layer?)),
            property: Some(ACTIVE_MASK_INDEX.to_owned()),
            value: Some(ShownValue::Whole(i64::try_from(index).ok()?)),
        },
        _ => return None,
    };

    Some(Action::GreasePencilData(built))
}

fn mask_place(path: &str) -> Option<(usize, &str)> {
    let (index, field) = path.strip_prefix(MASK_PATH_PREFIX)?.split_once('.')?;

    Some((index.parse().ok()?, field))
}

pub fn stroke_mask_property(engine: &dyn SnapshotReads, path: &str) -> Option<LiveProperty> {
    let (index, field) = mask_place(path)?;
    let lists = active_stroke_layers(engine)?;
    let mask = lists.masks.get(index)?;
    let is_on = match field {
        MASK_HIDE => mask.hidden,
        MASK_INVERT => mask.invert,
        _ => return None,
    };

    Some(settable_row(ShownValue::Flag(is_on), PropertyControl::Toggle))
}

pub fn stroke_mask_request(engine: &dyn SnapshotReads, path: &str, shown: &ShownValue) -> Option<Action> {
    let (index, field) = mask_place(path)?;
    let layer = active_stroke_layers(engine)?.active_layer?;

    Some(Action::GreasePencilData(GreasePencilDataAction::PropertySet {
        target: Some(PropertyTarget::Mask(layer, index)),
        property: Some(field.to_owned()),
        value: Some(shown.clone()),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mask_path_names_its_row_and_field() {
        assert_eq!(mask_place("stroke_layer_mask.2.invert"), Some((2, "invert")));
        assert_eq!(mask_place("stroke_layer_mask.x.invert"), None);
        assert_eq!(mask_place("grease_pencils[\"A\"].name"), None);
    }

    #[test]
    fn an_active_group_is_not_an_active_layer() {
        let lists = StrokeLayerLists { active_row: Some(0), ..StrokeLayerLists::default() };
        let [(_, layer), (_, group)] = stroke_layer_reads(&lists);

        assert_eq!(layer, ShownValue::Flag(false));
        assert_eq!(group, ShownValue::Flag(true));
    }
}
