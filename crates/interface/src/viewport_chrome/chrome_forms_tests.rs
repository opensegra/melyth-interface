use std::collections::HashMap;

use melyth_interface_draw::layout_tree::PropertyControl;

use super::*;
use crate::panels::panel_row::PanelRow;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use crate::viewport_chrome::last_operation_layout::last_operation_layout;
use crate::viewport_chrome::sidebar_edit_panels::vertex_weights_panel;
use crate::viewport_chrome::sidebar_view_panels::{LOCAL_COLLECTIONS_PATH, collections_panel};
use crate::viewport_chrome::slot_lists::{SlotRow, slot_list_layout};
use crate::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use crate::viewport_chrome::viewport_panels_snapshot::{LastOperationFacts, VertexWeightsFacts, WeightRowFacts};
use crate::viewport_chrome::viewport_popup_kind::{TEXTURE_PAINT_SLOTS, VERTEX_GROUP_SLOTS};
use crate::viewport_chrome::viewport_sidebar_snapshot::{CollectionMark, CollectionRowFacts, CollectionsFacts};

fn property_of(row: &PanelRow) -> (&str, &str, bool) {
    let PanelRow::Property { field, label, enabled, .. } = row else { panic!("a property row, not {row:?}") };

    (field.path(), label.as_str(), *enabled)
}

fn operator_of(row: &PanelRow) -> (&PressedOperation, &str, Option<&str>, bool) {
    let PanelRow::Operator { operation, label, icon, enabled } = row else { panic!("an operator row, not {row:?}") };

    (operation, label.as_str(), icon.as_deref(), *enabled)
}

fn form_lines_of(table: &str, panel_id: &str) -> usize {
    let mut inside = false;
    let mut count = 0;

    for line in table.lines() {
        if line.starts_with("panel\t") {
            inside = line.split('\t').nth(1) == Some(panel_id);
        } else if inside {
            count += 1;
        }
    }

    count
}

#[test]
fn every_sidebar_form_panel_is_read_from_its_table() {
    for panel_id in ["collections", "point_median", "meta_element", "mesh_median"] {
        assert!(form_lines_of(SIDEBAR_PANELS_FORM, panel_id) > 0, "{panel_id} has rows in the table");
        assert!(form_panel(SIDEBAR_PANELS_FORM, panel_id, &AppWindowSnapshot::default()).is_some(), "{panel_id}");
    }
}

#[test]
fn collections_list_one_isolate_operator_and_eye_per_collection_after_the_local_toggle() {
    let row = |id: u64, name: &str, shown: bool, parent_shown: bool| CollectionRowFacts {
        id,
        name: name.to_owned(),
        starts_group: id == 2,
        mark: if id == 1 { CollectionMark::HoldsSelected } else { CollectionMark::HoldsNothing },
        shown,
        parent_shown,
    };
    let facts = CollectionsFacts { local: false, rows: vec![row(1, "Rig", true, true), row(2, "Props", false, false)] };
    let panel = collections_panel(&facts).unwrap_or_else(|| panic!("the collections panel"));

    assert_eq!(property_of(&panel.body[0]), (LOCAL_COLLECTIONS_PATH, "Local Collections", true));
    assert!(matches!(panel.body[2], PanelRow::Separator), "the second group opens with a separator");

    let PanelRow::Row { children: first, aligned: true } = &panel.body[1] else { panic!("{:?}", panel.body[1]) };

    let (_, label, icon, _) = operator_of(&first[0]);

    assert_eq!((label, icon), ("Rig", Some("LAYER_ACTIVE")));

    let PanelRow::Row { children: second, .. } = &panel.body[3] else { panic!("{:?}", panel.body[3]) };
    let PanelRow::Property { icon, enabled, .. } = &second[1] else { panic!("{:?}", second[1]) };

    assert_eq!((icon.as_deref(), *enabled), (Some("HIDE_ON"), false));
}

#[test]
fn a_locked_vertex_group_greys_its_weight_and_buttons_but_not_its_name() {
    let weights = VertexWeightsFacts {
        rows: vec![WeightRowFacts { group: 4, name: "Arm".to_owned(), active: true, locked: true }],
        copy_disabled: true,
    };
    let panel = vertex_weights_panel(&weights);
    let PanelRow::Row { children, .. } = &panel.body[1] else { panic!("{:?}", panel.body[1]) };

    assert_eq!(panel.id, "VIEW3D_PT_vgroup");
    assert_eq!(operator_of(&children[0]).2, Some("RADIOBUT_ON"));
    assert!(operator_of(&children[0]).3);
    assert_eq!(property_of(&children[1]), ("weights.4", "Arm", false));
    assert_eq!(operator_of(&children[3]).2, Some("LOCKED"));
}

#[test]
fn a_button_carries_its_tooltip_look_and_enabled_state() {
    let button = ChromeButton::new(ChromeCommand::ToggleSidebar.into(), "", Some("ICON"))
        .told("Sidebar")
        .looking(RowLook::PLAIN.flat())
        .enabled_when(false);
    let panel = buttons_panel(&[button]);
    let PanelRow::Tooltip { text, children } = &panel.body[0] else { panic!("{:?}", panel.body[0]) };
    let PanelRow::Presented { children: pressed, .. } = &children[0] else { panic!("{:?}", children[0]) };

    assert_eq!(text, "Sidebar");
    assert_eq!(operator_of(&pressed[0]).2, Some("ICON"));
    assert!(!operator_of(&pressed[0]).3);
}

#[test]
fn an_empty_slot_list_says_none_and_texture_slots_offer_every_paint_layer() {
    let empty = slot_list_layout(VERTEX_GROUP_SLOTS, &[]);
    let painted =
        slot_list_layout(TEXTURE_PAINT_SLOTS, &[SlotRow { label: "Base".to_owned(), operation: None, active: true }]);
    let empty_body = &empty.panels.iter().next().unwrap_or_else(|| panic!("a panel")).body;
    let painted_body = &painted.panels.iter().next().unwrap_or_else(|| panic!("a panel")).body;

    assert!(matches!(&empty_body[0], PanelRow::Label { text, .. } if text == "None"));
    assert!(
        matches!(&painted_body[0], PanelRow::Label { text, icon } if text == "Base" && icon.as_deref() == Some("RADIOBUT_ON"))
    );
    assert_eq!(painted_body.len(), 1 + 2 + 7);
}

#[test]
fn the_last_operation_panel_draws_its_fields_in_table_order() {
    let mut snapshot = ViewportChromeSnapshot::default();

    snapshot.panels.last_operation =
        Some(LastOperationFacts { label: "Edge Slide".to_owned(), kind: "edge_slide".to_owned(), open: true });

    let layout = last_operation_layout(&snapshot, &HashMap::new()).unwrap_or_else(|| panic!("the redo panel"));
    let panel = layout.panels.iter().next().unwrap_or_else(|| panic!("a panel"));
    let labels: Vec<&str> = panel.body.iter().map(|row| property_of(row).1).collect();

    assert_eq!(panel.title, "Edge Slide");
    assert_eq!(labels, vec!["Factor", "Even", "Flipped", "Clamp", "Mirror Editing", "Correct UVs"]);
    assert!(matches!(&panel.body[0], PanelRow::Property { control: PropertyControl::Number { .. }, .. }));
}
