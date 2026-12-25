use std::collections::HashMap;

use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::ChoiceOption;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_mode::{ChromeMode, ChromeObjectKind};
use melyth_interface::viewport_chrome::last_operation_fields::{FieldControl, operation_field_of, operation_fields_of};
use melyth_interface::viewport_chrome::last_operation_layout::{
    NODE_TOOL_KIND, NODE_TOOL_TABLE, NodeToolControl, NodeToolInput, node_tool_layout,
};
use melyth_interface::viewport_chrome::setting_path::SettingChange;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::ViewportChromeSnapshot;
use melyth_interface::viewport_chrome::viewport_panels_snapshot::LastOperationFacts;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 1600.0, scroll_y_points: 0.0 };
const SWIFT_REDO_KINDS: [&str; 64] = [
    "clear_parent",
    "make_parent",
    "set_origin",
    "apply_transform",
    "paste_objects",
    "duplicate_objects",
    "translate",
    "duplicate_elements_and_move",
    "extend_vertices_and_move",
    "rotate",
    "resize",
    "skin_resize",
    "mirror",
    "extrude_and_move",
    "extrude_and_shrink_fatten",
    "shrink_fatten",
    "trackball",
    "select_random",
    "select_random_elements",
    "data_transfer",
    "datalayout_transfer",
    "duplicate_points_and_move",
    "duplicate_curve_points_and_move",
    "extrude_curve_points_and_move",
    "edit_curve_points",
    "dissolve_selection",
    "sort_elements",
    "select_similar",
    "bevel_elements",
    "merge_vertices",
    "add_collection_instance",
    "create_orientation",
    "uv_unwrap",
    "uv_smart_project",
    "uv_cube_project",
    "uv_cylinder_project",
    "uv_sphere_project",
    "uv_project_from_view",
    "add_empty",
    "add_camera",
    "add_light",
    "add_light_probe",
    "add_curve_primitive",
    "add_armature",
    "add_lattice",
    "add_plane",
    "add_cube",
    "add_monkey",
    "add_circle",
    "add_uv_sphere",
    "add_ico_sphere",
    "add_cylinder",
    "add_cone",
    "add_torus",
    "add_grid",
    "add_metaball",
    "add_text",
    "add_point_cloud",
    "add_volume",
    "add_empty_image",
    "add_curves_primitive",
    "add_random_curves",
    "add_lattice_to_selected",
    "convert_objects",
];

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn choice(text: &str) -> ShownValue {
    ShownValue::Choice(text.to_owned())
}

fn redo_snapshot(kind: &str, values: &[(&str, ShownValue)]) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(ChromeMode::Edit, Some(ChromeObjectKind::Mesh));

    snapshot.panels.last_operation =
        Some(LastOperationFacts { label: "Adjust".to_owned(), kind: kind.to_owned(), open: true });
    for (key, shown) in values {
        snapshot.panels.values.insert(format!("operation.{key}"), shown.clone());
    }

    snapshot
}

fn region_with(snapshot: ViewportChromeSnapshot, atlas: &mut GlyphAtlas) -> ViewportChromeRegion {
    let mut region = ViewportChromeRegion::new();

    region.adopt(snapshot);
    region.laid_out(&VIEW, atlas);

    region
}

fn target_of(region: &ViewportChromeRegion, control_id: &str) -> Option<PointRect> {
    region.targets().iter().find(|target| target.control_id == control_id).map(|target| target.rect)
}

fn shows(region: &ViewportChromeRegion, path: &str) -> bool {
    target_of(region, path).is_some()
}

fn centre(rect: PointRect) -> RegionPoint {
    RegionPoint { x: rect.x + 0.5 * rect.width, y: rect.y + 0.5 * rect.height }
}

fn click(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas, point: RegionPoint) -> Vec<RegionCommand> {
    let mut commands =
        region.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }).commands;

    region.laid_out(&VIEW, atlas);
    commands.extend(
        region
            .respond(&RegionEvent::PointerPressed {
                point,
                button: LogicalPointerButton::Primary,
                modifiers: KeyModifiers::default(),
                clicks: 1,
            })
            .commands,
    );
    region.laid_out(&VIEW, atlas);
    commands.extend(
        region
            .respond(&RegionEvent::PointerReleased {
                point,
                button: LogicalPointerButton::Primary,
                modifiers: KeyModifiers::default(),
            })
            .commands,
    );
    region.laid_out(&VIEW, atlas);

    commands
}

fn setting_changes(commands: &[RegionCommand]) -> Vec<SettingChange> {
    commands
        .iter()
        .filter_map(|command| match command {
            RegionCommand::RunOperator { operation } => match operation.chrome_command() {
                Some(ChromeCommand::ChangeSetting { change }) => Some(change),
                _ => None,
            },
            _ => None,
        })
        .collect()
}

fn texts_of(region: &mut ViewportChromeRegion, atlas: &mut GlyphAtlas) -> Vec<String> {
    region
        .laid_out(&VIEW, atlas)
        .draw
        .items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Text(run) => Some(run.text.clone()),
            DrawItem::StyledText(styled) => Some(styled.run.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn every_kind_the_redo_panel_showed_has_fields() {
    for kind in SWIFT_REDO_KINDS {
        assert!(operation_fields_of(kind).is_some_and(|fields| !fields.is_empty()), "{kind} has no fields");
    }
}

#[test]
fn axis_toggles_change_one_axis_without_picking_exclusively() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut region = region_with(redo_snapshot("mirror", &[]), &mut atlas);
    let axis = target_of(&region, "operation.constraint_axis#1").ok_or("no Y axis")?;
    let changes = setting_changes(&click(&mut region, &mut atlas, centre(axis)));

    assert_eq!(changes, vec![SettingChange::new("operation.constraint_axis#1", ShownValue::Flag(true))]);

    Ok(())
}

#[test]
fn combined_conditions_show_rows_only_when_every_clause_holds() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let random = region_with(redo_snapshot("sort_elements", &[("type", choice("randomize"))]), &mut atlas);

    assert!(shows(&random, "operation.seed") && !shows(&random, "operation.reverse"));

    let by_view = region_with(redo_snapshot("sort_elements", &[("type", choice("view_z_axis"))]), &mut atlas);

    assert!(!shows(&by_view, "operation.seed") && shows(&by_view, "operation.reverse"));

    let stretch = [("method", choice("minimum_stretch"))];
    let unweighted = region_with(redo_snapshot("uv_unwrap", &stretch), &mut atlas);

    assert!(!shows(&unweighted, "operation.weight_group"));

    let weighted = [("method", choice("minimum_stretch")), ("use_weights", ShownValue::Flag(true))];
    let weighted = region_with(redo_snapshot("uv_unwrap", &weighted), &mut atlas);

    assert!(shows(&weighted, "operation.weight_group"));

    Ok(())
}

#[test]
fn labels_follow_their_condition_and_faded_rows_stay_listed() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut custom = region_with(redo_snapshot("bevel_elements", &[("profile_type", choice("custom"))]), &mut atlas);

    let custom_texts = texts_of(&mut custom, &mut atlas);

    assert!(custom_texts.iter().any(|text| text.starts_with("Miter Profile")));

    let mut vertices = region_with(redo_snapshot("bevel_elements", &[("affect", choice("vertices"))]), &mut atlas);

    assert!(shows(&vertices, "operation.mark_seam"));
    assert!(texts_of(&mut vertices, &mut atlas).iter().any(|text| text == "Mark Seams"));

    let field = operation_field_of("bevel_elements", "mark_seam").ok_or("no mark seam")?;
    let path_of = |key: &str| format!("operation.{key}");
    let mut values = HashMap::from([("operation.affect".to_owned(), choice("vertices"))]);

    assert!(field.is_shown(&values, path_of) && !field.is_enabled(&values, path_of));
    values.insert("operation.affect".to_owned(), choice("edges"));
    assert!(field.is_enabled(&values, path_of));

    Ok(())
}

#[test]
fn listed_choices_come_from_the_snapshot() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = redo_snapshot("select_similar", &[("type", choice("edge_length"))]);
    let options = vec![
        ChoiceOption {
            identifier: "edge_length".to_owned(),
            label: "Length".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        },
        ChoiceOption {
            identifier: "edge_seam".to_owned(),
            label: "Seam".to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        },
    ];

    snapshot.panels.choices.insert("operation.type".to_owned(), options);

    let mut region = region_with(snapshot, &mut atlas);
    let picker = target_of(&region, "operation.type").ok_or("no type picker")?;
    let commands = click(&mut region, &mut atlas, centre(picker));
    let listed: Vec<String> = commands
        .iter()
        .find_map(|command| match command {
            RegionCommand::OpenMenu { options, .. } => {
                Some(options.iter().map(|option| option.identifier.clone()).collect())
            }
            _ => None,
        })
        .ok_or("the picker opened no menu")?;

    assert_eq!(listed, vec!["edge_length".to_owned(), "edge_seam".to_owned()]);
    assert!(shows(&region, "operation.threshold"));

    Ok(())
}

#[test]
fn node_tool_inputs_lay_out_from_the_glue_table() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut snapshot = redo_snapshot(NODE_TOOL_KIND, &[("inputs.Socket_1", ShownValue::Flag(false))]);
    let inputs = [
        NodeToolInput {
            identifier: "Socket_1".to_owned(),
            label: "Smooth".to_owned(),
            control: NodeToolControl::Toggle,
        },
        NodeToolInput {
            identifier: "Socket_2".to_owned(),
            label: "Offset".to_owned(),
            control: NodeToolControl::Vector { length: 3 },
        },
    ];

    snapshot.panels.table_layouts.insert(NODE_TOOL_TABLE.to_owned(), node_tool_layout(&inputs));

    let mut region = region_with(snapshot, &mut atlas);

    assert!(region.shows_last_operation());

    let smooth = target_of(&region, "operation.inputs.Socket_1").ok_or("no Smooth toggle")?;
    let changes = setting_changes(&click(&mut region, &mut atlas, centre(smooth)));

    assert_eq!(changes, vec![SettingChange::new("operation.inputs.Socket_1", ShownValue::Flag(true))]);

    Ok(())
}

#[test]
fn synthetic_rows_and_modes_route_through_operation_paths() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut orientation = region_with(redo_snapshot("create_orientation", &[]), &mut atlas);
    let use_view = target_of(&orientation, "operation.@use_view").ok_or("no Use View")?;
    let changes = setting_changes(&click(&mut orientation, &mut atlas, centre(use_view)));

    assert_eq!(changes, vec![SettingChange::new("operation.@use_view", ShownValue::Flag(true))]);

    let major = region_with(redo_snapshot("add_torus", &[]), &mut atlas);

    assert!(shows(&major, "operation.major_radius_metres") && !shows(&major, "operation.@exterior_radius"));

    let exterior =
        region_with(redo_snapshot("add_torus", &[("@dimensions_mode", choice("exterior_interior"))]), &mut atlas);

    assert!(!shows(&exterior, "operation.major_radius_metres") && shows(&exterior, "operation.@exterior_radius"));

    Ok(())
}

#[test]
fn placed_vectors_are_marked_for_reference_axes() {
    let location = operation_field_of("add_cube", "location_metres").map(|field| field.control.clone());
    let rotation = operation_field_of("add_cube", "reference_euler_radians").map(|field| field.control.clone());
    let trackball = operation_field_of("trackball", "angle_degrees").map(|field| field.control.clone());

    assert_eq!(location, Some(FieldControl::Vector { unit: "m", length: 3, world: true, radians: false }));
    assert_eq!(rotation, Some(FieldControl::Vector { unit: "°", length: 3, world: false, radians: true }));
    assert_eq!(trackball, Some(FieldControl::Vector { unit: "°", length: 2, world: false, radians: false }));
}
