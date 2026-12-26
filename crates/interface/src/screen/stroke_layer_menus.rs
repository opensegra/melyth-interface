use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_engine_session::part_lists::StrokeLayerLists;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::panels::stroke_layer_rows::stroke_data_root;
use crate::popup::menu_list_spec::MenuRow;
use crate::popup::popup_spec::{PopupContent, PopupSpec};
use crate::region::live_property_reading::live_property_of;
use crate::region::path_key_quoting::quoted;
use crate::region::stroke_layer_reading::active_stroke_layers;

const MASK_ADD_MENU: &str = "GREASE_PENCIL_MT_layer_mask_add";
const NO_LAYERS: &str = "No layers to add";
const AUTOLOCK_ROW: &str = "property.use_autolock_layers";
const MATERIAL_LOCK_ROW: &str = "property.ignore_locked_materials";

pub(super) fn text_operation(operator: OperatorId, text: &str) -> Option<ChoiceMenuOperation> {
    let choice = OperatorChoice::of_parts(vec![ChoicePart::Text(text.to_owned())]);

    Some(ChoiceMenuOperation::Session(PressedOperation::of_choice(operator, choice)))
}

fn mask_layer_rows(lists: Option<&StrokeLayerLists>) -> Vec<MenuRow> {
    let rows: Vec<MenuRow> = lists
        .into_iter()
        .flat_map(|lists| lists.layer_names.iter().map(move |name| (lists, name)))
        .filter(|(lists, name)| lists.active_layer.as_ref() != Some(*name))
        .filter(|(lists, name)| !lists.masks.iter().any(|mask| mask.layer_name == **name))
        .map(|(_, name)| MenuRow {
            key: format!("{}.{name}", OperatorId::GREASE_PENCIL_LAYER_MASK_ADD.idname()),
            label: name.clone(),
            operation: text_operation(OperatorId::GREASE_PENCIL_LAYER_MASK_ADD, name),
            ..MenuRow::default()
        })
        .collect();

    match rows.is_empty() {
        true => vec![MenuRow { label: NO_LAYERS.to_owned(), enabled: false, ..MenuRow::default() }],
        false => rows,
    }
}

fn setting_path(lists: &StrokeLayerLists, key: &str) -> Option<String> {
    let root = stroke_data_root(&lists.data_name);

    match key {
        AUTOLOCK_ROW => Some(format!("{root}.use_autolock_layers")),
        MATERIAL_LOCK_ROW => {
            let layer = lists.active_layer.as_ref()?;

            Some(format!("{root}.layers[\"{}\"].ignore_locked_materials", quoted(layer)))
        }
        _ => None,
    }
}

fn is_setting_row(row: &MenuRow) -> bool {
    row.key == AUTOLOCK_ROW || row.key == MATERIAL_LOCK_ROW
}

pub fn list_stroke_layers(spec: &mut PopupSpec, engine: &dyn SnapshotReads) {
    let PopupContent::MenuList(list) = &mut spec.content else { return };

    if list.searched_menu.as_deref() == Some(MASK_ADD_MENU) {
        list.rows = mask_layer_rows(active_stroke_layers(engine).as_ref());

        return;
    }
    if !list.rows.iter().any(is_setting_row) {
        return;
    }

    let lists = active_stroke_layers(engine);
    let path_of = |row: &MenuRow| lists.as_ref().and_then(|lists| setting_path(lists, &row.key));

    list.rows.retain(|row| !is_setting_row(row) || path_of(row).is_some());

    for row in &mut list.rows {
        let Some(path) = path_of(row) else { continue };

        row.checked = Some(live_property_of(engine, &path).value == ShownValue::Flag(true));
        row.operation = text_operation(OperatorId::WM_CONTEXT_TOGGLE, &path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use melyth_engine_session::part_lists::StrokeMaskRow;

    fn lists(names: &[&str]) -> StrokeLayerLists {
        StrokeLayerLists {
            layer_names: names.iter().map(|name| (*name).to_owned()).collect(),
            active_layer: Some("Lines".to_owned()),
            masks: vec![StrokeMaskRow { layer_name: "Fills".to_owned(), hidden: false, invert: false }],
            ..StrokeLayerLists::default()
        }
    }

    #[test]
    fn the_menu_leaves_out_the_active_layer_and_its_masks() {
        let rows = mask_layer_rows(Some(&lists(&["Fills", "Shade", "Lines"])));

        assert_eq!(rows.iter().map(|row| row.label.as_str()).collect::<Vec<_>>(), ["Shade"]);
        assert!(rows[0].operation.is_some());
    }

    #[test]
    fn a_menu_without_layers_says_so() {
        let rows = mask_layer_rows(Some(&lists(&["Fills", "Lines"])));

        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].label, NO_LAYERS);
        assert!(!rows[0].enabled);
    }
}
