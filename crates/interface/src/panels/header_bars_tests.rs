use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;

use super::*;

const RECORDED_HEADER_BARS: [(&str, &str, &str); 26] = [
    ("properties", "header", "PROPERTIES_HT_header"),
    ("view_3d", "tool_header", "VIEW3D_HT_tool_header"),
    ("view_3d", "header", "VIEW3D_HT_header"),
    ("clip_editor", "header", "CLIP_HT_header"),
    ("console", "header", "CONSOLE_HT_header"),
    ("dopesheet_editor", "header", "DOPESHEET_HT_header"),
    ("dopesheet_editor", "footer", "DOPESHEET_HT_playback_controls"),
    ("file_browser", "header", "FILEBROWSER_HT_header"),
    ("graph_editor", "header", "GRAPH_HT_header"),
    ("graph_editor", "footer", "GRAPH_HT_playback_controls"),
    ("image_editor", "tool_header", "IMAGE_HT_tool_header"),
    ("image_editor", "header", "IMAGE_HT_header"),
    ("info", "header", "INFO_HT_header"),
    ("nla_editor", "header", "NLA_HT_header"),
    ("nla_editor", "footer", "NLA_HT_playback_controls"),
    ("node_editor", "header", "NODE_HT_header"),
    ("outliner", "header", "OUTLINER_HT_header"),
    ("sequence_editor", "tool_header", "SEQUENCER_HT_tool_header"),
    ("sequence_editor", "header", "SEQUENCER_HT_header"),
    ("sequence_editor", "footer", "SEQUENCER_HT_playback_controls"),
    ("spreadsheet", "header", "SPREADSHEET_HT_header"),
    ("statusbar", "header", "STATUSBAR_HT_header"),
    ("text_editor", "header", "TEXT_HT_header"),
    ("text_editor", "footer", "TEXT_HT_footer"),
    ("topbar", "header", "TOPBAR_HT_upper_bar"),
    ("preferences", "header", "USERPREF_HT_header"),
];

fn node_bar() -> &'static PanelDefinition {
    header_bar("node_editor", "header").unwrap_or_else(|| panic!("no node editor header bar"))
}

fn leaves(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row.child_rows() {
            [] => vec![format!("{row:?}")],
            children => leaves(children),
        })
        .collect()
}

fn operations_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Operator { operation, .. } => vec![operation.control_id()],
            other => operations_of(other.child_rows()),
        })
        .collect()
}

fn property_paths_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Property { field, .. } => vec![field.path().to_owned()],
            other => property_paths_of(other.child_rows()),
        })
        .collect()
}

fn inactive_paths_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Inactive { children } => property_paths_of(children),
            other => inactive_paths_of(other.child_rows()),
        })
        .collect()
}

fn read_of(pairs: &[(&str, ShownValue)]) -> HashMap<String, ShownValue> {
    pairs.iter().map(|(path, shown)| ((*path).to_owned(), shown.clone())).collect()
}

fn shader_object_read(has_tree: bool) -> HashMap<String, ShownValue> {
    read_of(&[
        ("SpaceNodeEditor.tree_type", ShownValue::Choice("ShaderNodeTree".to_owned())),
        ("SpaceNodeEditor.shader_type", ShownValue::Choice("OBJECT".to_owned())),
        ("SpaceNodeEditor.node_tree_sub_type", ShownValue::Choice("MODIFIER".to_owned())),
        ("context.object", ShownValue::Flag(true)),
        ("Object.type", ShownValue::Choice("MESH".to_owned())),
        ("Area.show_menus", ShownValue::Flag(true)),
        ("SpaceNodeEditor.id_from", ShownValue::Flag(true)),
        ("SpaceNodeEditor.pin", ShownValue::Flag(false)),
        ("SpaceNodeEditor.node_tree", ShownValue::Flag(has_tree)),
        ("SpaceNodeEditor.path", ShownValue::Whole(1)),
        ("SpaceNodeOverlay.show_overlays", ShownValue::Flag(true)),
    ])
}

fn geometry_read() -> HashMap<String, ShownValue> {
    let mut read = shader_object_read(true);

    read.insert("SpaceNodeEditor.tree_type".to_owned(), ShownValue::Choice("GeometryNodeTree".to_owned()));

    read
}

fn resolved_node_bar(read: &HashMap<String, ShownValue>, data_blocks: &HashMap<String, BarDataBlock>) -> Vec<PanelRow> {
    let states = PanelStateContext::default();
    let fields = HashMap::new();
    let operations = HashMap::new();
    let values = BarValues {
        editor_icon: "NODE_MATERIAL",
        read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks,
    };

    header_bar_rows("node_editor", "header", &values)
}

fn material_block() -> BarDataBlock {
    BarDataBlock {
        browse_path: "header.node_tree".to_owned(),
        browse_icon: "MATERIAL".to_owned(),
        candidates: Vec::new(),
        enabled: true,
        held: None,
        new: PressedOperation::Menu { menu: "NODE_MT_add".to_owned() },
        new_tooltip: "New: add a new data-block and show it here".to_owned(),
        new_enabled: true,
    }
}

#[test]
fn every_recorded_header_class_is_one_header_bar_of_its_space_and_region() {
    for (space, region, class) in RECORDED_HEADER_BARS {
        let bars = panels_of_tab(&header_bar_tab(space, region));

        assert_eq!(bars.iter().map(|bar| bar.id.as_str()).collect::<Vec<_>>(), vec![class], "{space} {region}");
    }
}

#[test]
fn the_node_editor_header_bar_holds_its_recorded_menus_template_and_toggles_in_order() {
    let shown = leaves(&node_bar().body);
    let position = |wanted: &str| {
        shown.iter().position(|leaf| leaf.contains(wanted)).unwrap_or_else(|| panic!("{wanted} not in {shown:#?}"))
    };

    assert!(position("NODE_MT_editor_menus") < position("SpaceNodeEditor.pin"));
    assert!(position("SpaceNodeEditor.pin") < position("ToolSettings.use_snap_node"));
    assert!(position("ToolSettings.use_snap_node") < position("SpaceNodeOverlay.show_overlays"));
}

#[test]
fn an_editor_s_menus_bar_is_found_in_its_own_space_only() {
    for (space, menu) in [
        ("clip_editor", "CLIP_MT_tracking_editor_menus"),
        ("clip_editor", "CLIP_MT_masking_editor_menus"),
        ("topbar", "TOPBAR_MT_editor_menus"),
    ] {
        let bar = header_menus_bar(space, menu).unwrap_or_else(|| panic!("no {menu} bar in {space}"));

        assert_eq!((bar.id.as_str(), bar.tab.as_str()), (menu, header_bar_tab(space, MENUS_REGION).as_str()));
        assert!(!bar.body.is_empty(), "{menu} has no rows");
    }

    assert!(header_menus_bar("topbar", "CLIP_MT_tracking_editor_menus").is_none());
    assert!(header_menus_bar("clip_editor", "CLIP_HT_header").is_none());
}

#[test]
fn a_separator_spacer_of_the_reference_loads_as_a_flexible_space() {
    let spacers = node_bar().body.iter().filter(|row| leaves(std::slice::from_ref(row)) == ["FlexibleSpace"]).count();
    let shown = resolved_node_bar(&shader_object_read(true), &HashMap::new());
    let resolved_spacers = leaves(&shown).iter().filter(|leaf| leaf.as_str() == "FlexibleSpace").count();

    assert!(spacers >= 2, "{spacers}");
    assert_eq!(resolved_spacers, 2);
}

#[test]
fn the_sub_type_menu_is_drawn_only_in_the_branches_the_reference_draws_it() {
    let shader = property_paths_of(&resolved_node_bar(&shader_object_read(true), &HashMap::new()));
    let geometry = property_paths_of(&resolved_node_bar(&geometry_read(), &HashMap::new()));

    assert!(!shader.iter().any(|path| path == "SpaceNodeEditor.node_tree_sub_type"), "{shader:?}");
    assert!(shader.iter().any(|path| path == "SpaceNodeEditor.shader_type"), "{shader:?}");
    assert!(geometry.iter().any(|path| path == "SpaceNodeEditor.node_tree_sub_type"), "{geometry:?}");
    assert!(!geometry.iter().any(|path| path == "SpaceNodeEditor.shader_type"), "{geometry:?}");
}

#[test]
fn the_node_editor_popovers_are_rows_of_the_header_bar() {
    let operations = operations_of(&node_bar().body);

    for popover in ["popover.NODE_PT_material_slots", "popover.NODE_PT_gizmo_display", "popover.NODE_PT_overlay"] {
        assert!(operations.iter().any(|operation| operation == popover), "{popover} not in {operations:?}");
    }
}

#[test]
fn a_layout_made_inactive_after_its_controls_dims_them() {
    let without_tree = inactive_paths_of(&resolved_node_bar(&shader_object_read(false), &HashMap::new()));
    let with_tree = inactive_paths_of(&resolved_node_bar(&shader_object_read(true), &HashMap::new()));

    assert!(without_tree.iter().any(|path| path == "ToolSettings.use_snap_node"), "{without_tree:?}");
    assert!(without_tree.iter().any(|path| path == "SpaceNodeOverlay.show_overlays"), "{without_tree:?}");
    assert!(with_tree.is_empty(), "{with_tree:?}");
}

#[test]
fn each_data_block_template_names_the_property_it_browses() {
    let operations = operations_of(&node_bar().body);

    for template in [
        "template.ID.active_material",
        "template.ID.world",
        "template.ID.linestyle",
        "template.ID.active_texture",
        "template.ID.compositing_node_group",
        "template.ID.node_group",
        "template.ID.selected_node_group",
    ] {
        assert!(operations.iter().any(|operation| operation == template), "{template} not in {operations:?}");
    }
}

#[test]
fn one_material_template_is_drawn_for_an_object_with_a_material() {
    let data_blocks = HashMap::from([("template.ID.active_material".to_owned(), material_block())]);
    let shown = property_paths_of(&resolved_node_bar(&shader_object_read(true), &data_blocks));

    assert_eq!(shown.iter().filter(|path| path.as_str() == "header.node_tree").count(), 1, "{shown:?}");
}

#[test]
fn the_line_style_and_texture_use_nodes_toggles_read_the_edited_id() {
    let paths: Vec<String> =
        property_paths_of(&node_bar().body).into_iter().filter(|path| path.ends_with(".use_nodes")).collect();

    assert_eq!(paths, vec!["SpaceNodeEditor.id.use_nodes".to_owned(), "SpaceNodeEditor.id.use_nodes".to_owned()]);
}

#[test]
fn the_shader_header_shows_the_editor_type_its_type_menu_then_its_menus() {
    let shown = resolved_node_bar(&shader_object_read(true), &HashMap::new());
    let operations = operations_of(&shown);
    let first: Vec<&str> = operations.iter().take(5).map(String::as_str).collect();

    assert_eq!(
        first,
        vec!["menu.editor_type", "menu.NODE_MT_view", "menu.NODE_MT_select", "menu.NODE_MT_add", "menu.NODE_MT_node"]
    );
}

const SAVE_PRESSED: &str = "save_pressed";

fn preferences_save_label(label: Option<&str>) -> Option<String> {
    let read = read_of(&[
        ("Area.show_menus", ShownValue::Flag(true)),
        ("Preferences.use_preferences_save", ShownValue::Flag(false)),
    ]);
    let states = PanelStateContext::default();
    let fields = HashMap::new();
    let data_blocks = HashMap::new();
    let save = BarOperation::Pressed {
        operation: PressedOperation::Menu { menu: SAVE_PRESSED.to_owned() },
        icon: None,
        tooltip: String::new(),
        look: None,
        label: label.map(str::to_owned),
        enabled: true,
    };
    let operations = HashMap::from([("wm.save_userpref".to_owned(), save)]);
    let values = BarValues {
        editor_icon: "PREFERENCES",
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    labels_of(&header_bar_rows("preferences", "header", &values), SAVE_PRESSED)
}

fn labels_of(rows: &[PanelRow], menu: &str) -> Option<String> {
    rows.iter().find_map(|row| match row {
        PanelRow::Operator { operation: PressedOperation::Menu { menu: found }, label, .. } if found == menu => {
            Some(label.clone())
        }
        other => labels_of(other.child_rows(), menu),
    })
}

#[test]
fn a_pressed_operation_with_a_label_replaces_the_recorded_label() {
    assert_eq!(preferences_save_label(None).as_deref(), Some("Save Preferences"));
    assert_eq!(preferences_save_label(Some("* Save Preferences")).as_deref(), Some("* Save Preferences"));
}

fn pressed_with(operation: PressedOperation, label: &str) -> BarOperation {
    BarOperation::Pressed {
        operation,
        icon: None,
        tooltip: String::new(),
        look: None,
        label: Some(label.to_owned()),
        enabled: true,
    }
}

#[test]
fn an_aligned_operation_draws_each_of_its_presses_with_its_own_label_in_one_aligned_row() {
    let new = PressedOperation::of_operator(OperatorId::TEXT_NEW);
    let open = PressedOperation::of_operator(OperatorId::TEXT_OPEN);
    let aligned =
        BarOperation::Each { operations: vec![pressed_with(new.clone(), "New"), pressed_with(open.clone(), "Open")] };
    let drawn = pressed_row(&aligned, "Id", true);

    let PanelRow::Row { children, aligned: true } = &drawn else { panic!("not one aligned row: {drawn:?}") };

    assert_eq!(operations_of(children), vec![new.control_id(), open.control_id()]);
    assert!(
        matches!(children.as_slice(), [PanelRow::Operator { label: first, .. }, PanelRow::Operator { label: second, .. }] if first == "New" && second == "Open")
    );
}

fn clip_label_of(read: &HashMap<String, ShownValue>) -> Vec<String> {
    let states = PanelStateContext::default();
    let fields = HashMap::new();
    let operations = HashMap::new();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: "TRACKER",
        read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    label_texts_of(&header_bar_rows("clip_editor", "header", &values))
}

fn label_texts_of(rows: &[PanelRow]) -> Vec<String> {
    rows.iter()
        .flat_map(|row| match row {
            PanelRow::Label { text, .. } => vec![text.clone()],
            other => label_texts_of(other.child_rows()),
        })
        .collect()
}

#[test]
fn an_empty_recorded_label_shows_the_bars_label_value() {
    let mut read = read_of(&[
        ("SpaceClipEditor.mode", ShownValue::Choice("TRACKING".to_owned())),
        ("SpaceClipEditor.view", ShownValue::Choice("CLIP".to_owned())),
        ("SpaceClipEditor.clip", ShownValue::Flag(true)),
        ("MovieTrackingReconstruction.is_valid", ShownValue::Flag(true)),
    ]);
    let unfilled = clip_label_of(&read);

    read.insert(DRAWN_LABEL_KEY.to_owned(), ShownValue::Text("Solve error: 0.25 px".to_owned()));

    assert_eq!(unfilled, [String::new()]);
    assert_eq!(clip_label_of(&read), ["Solve error: 0.25 px".to_owned()]);
}

fn arrival_of(rows: &[PanelRow], path: &str) -> Option<(String, bool)> {
    rows.iter().find_map(|row| match row {
        PanelRow::Tooltip { text, children } => match children.as_slice() {
            [PanelRow::Property { field, enabled, .. }] if field.path() == path => Some((text.clone(), *enabled)),
            _ => arrival_of(children, path),
        },
        other => arrival_of(other.child_rows(), path),
    })
}

#[test]
fn each_unbound_image_popover_row_is_disabled_and_names_the_issue_it_arrives_in() {
    let read = HashMap::new();
    let states = PanelStateContext::default();
    let fields = HashMap::new();
    let operations = HashMap::new();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: "",
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };
    let waiting = [
        ("IMAGE_PT_snapping", "ToolSettings.snap_angle_increment_2d_precision", "Arrives in #2300"),
        ("IMAGE_PT_proportional_edit", "ToolSettings.proportional_size", "Proportional Size: arrives in #2300"),
        ("IMAGE_PT_overlay_render_guides", "SpaceImageOverlay.show_text_info", "Text Info: arrives in #2300"),
        ("IMAGE_PT_overlay_render_guides", "SpaceImageOverlay.show_render_size", "Render Region: arrives in #2300"),
        ("IMAGE_PT_overlay_render_guides", "SpaceImageOverlay.passepartout_alpha", "Passepartout: arrives in #2300"),
    ];

    for (panel_id, path, tooltip) in waiting {
        let panels = bound_popover_panels(panel_id, &values);
        let body: Vec<PanelRow> = panels.into_iter().flat_map(|panel| panel.body).collect();

        assert_eq!(arrival_of(&body, path), Some((tooltip.to_owned(), false)), "{panel_id} {path}");
    }
}
