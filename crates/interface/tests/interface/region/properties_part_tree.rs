use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_draw_list::field_member::{FieldMember, MemberStep};
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::glyph_atlas::interface_font::INTERFACE_FONT_BYTES;
use melyth_interface::layout::region_frame::RegionType;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::region::properties_part_tree::PropertiesPartTree;
use melyth_interface::tree::interface_node::{InterfaceNodeKind, NodeRevisions};
use melyth_interface::tree::node_id::InterfaceNodeId;

const CUBE: u64 = 41;
const REVISION: u64 = 5;
const PIXELS_PER_POINT: f32 = 2.0;
const TRANSFORM_PANEL: &str = "OBJECT_PT_transform";
const LOCATION_PATH: &str = "objects[\"Cube\"].location";
const ROTATION_PATHS: [&str; 3] = [
    "objects[\"Cube\"].rotation_euler",
    "objects[\"Cube\"].rotation_quaternion",
    "objects[\"Cube\"].rotation_axis_angle",
];
const SCALE_PATH: &str = "objects[\"Cube\"].scale";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn interface_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    Ok(GlyphAtlas::new(INTERFACE_FONT_BYTES, PIXELS_PER_POINT)?)
}

fn member_of(field: DataField, element: u64) -> FieldKey {
    FieldKey { key: DataKey::of(CUBE, field), member: FieldMember::WHOLE.with_step(MemberStep::Element(element)) }
}

fn location_key() -> FieldKey {
    member_of(DataField::Transform, 0)
}

fn rotation_key() -> FieldKey {
    FieldKey::whole(DataKey::of(CUBE, DataField::Rotation))
}

fn scale_key() -> FieldKey {
    member_of(DataField::Transform, 2)
}

fn element_path(path: &str) -> (&str, Option<u64>) {
    let Some(base) = path.strip_suffix(']') else { return (path, None) };
    let Some((base, element)) = base.rsplit_once('[') else { return (path, None) };

    match element.parse::<u64>() {
        Ok(element) => (base, Some(element)),
        Err(_) => (path, None),
    }
}

fn element_key(whole: FieldKey, element: Option<u64>) -> FieldKey {
    match element {
        Some(element) => FieldKey { key: whole.key, member: whole.member.with_step(MemberStep::Element(element)) },
        None => whole,
    }
}

fn engine_keys_of(path: &str, position: usize) -> Vec<FieldKey> {
    let (base, element) = element_path(path);

    match base {
        LOCATION_PATH => vec![element_key(location_key(), element)],
        SCALE_PATH => vec![element_key(scale_key(), element)],
        rotation if ROTATION_PATHS.contains(&rotation) => vec![rotation_key()],
        _ => vec![FieldKey::whole(DataKey::of(CUBE + 1 + position as u64, DataField::Name))],
    }
}

fn location_element_paths() -> Vec<String> {
    (0..3).map(|element| format!("{LOCATION_PATH}[{element}]")).collect()
}

fn one_cube_content() -> PropertiesContent {
    PropertiesContent {
        states: PanelStateContext::of_recorded("object=mesh", &[], &["engine=eevee"], None),
        owner_roots: vec![("Object".to_owned(), "objects[\"Cube\"]".to_owned())],
        ..PropertiesContent::default()
    }
}

fn read_every_value(editor: &mut PropertiesEditor) {
    if let Some(paths) = editor.paths_needing_reads() {
        let resolved =
            paths.iter().enumerate().map(|(position, path)| (path.clone(), engine_keys_of(path, position))).collect();

        editor.adopt_path_reads(resolved);
    }

    if let Some(region) = editor.active_panels_mut()
        && region.needs_values(REVISION)
    {
        region.adopt_values(REVISION, HashMap::new());
    }
}

fn editor_showing(tab: &str, atlas: &mut GlyphAtlas) -> PropertiesEditor {
    let mut editor = PropertiesEditor::new(360.0, 2000.0);

    editor.set_content(one_cube_content());
    editor.request_tab(tab);
    editor.show_tab(tab);
    read_every_value(&mut editor);
    editor.draw_list(atlas);
    editor.note_painted();

    editor
}

fn widgets_under(part: &PropertiesPartTree, node: InterfaceNodeId) -> Vec<InterfaceNodeId> {
    let mut found = Vec::new();

    for child in part.children_of(node) {
        match part.tree().node(child).map(|held| held.kind) {
            Ok(InterfaceNodeKind::Widget) => found.push(child),
            Ok(_) => found.extend(widgets_under(part, child)),
            Err(_) => {}
        }
    }

    found
}

fn every_widget_revision(part: &PropertiesPartTree) -> HashMap<InterfaceNodeId, NodeRevisions> {
    widgets_under(part, part.area())
        .into_iter()
        .filter_map(|widget| part.tree().node(widget).ok().map(|held| (widget, held.revisions)))
        .collect()
}

#[test]
fn the_object_tab_puts_the_transform_panel_on_the_area_tree_with_its_read_keys() -> TestOutcome {
    let mut atlas = interface_atlas()?;
    let editor = editor_showing("object", &mut atlas);
    let part = editor.part_tree();
    let window = part.region_node(RegionType::Window).ok_or("the area has a window region")?;
    let transform = part.panel_node(TRANSFORM_PANEL).ok_or("the object tab shows the transform panel")?;

    assert_eq!(part.tree().node(part.area())?.kind, InterfaceNodeKind::Area);
    assert_eq!(part.tree().node(window)?.kind, InterfaceNodeKind::Region);
    assert!(part.children_of(part.area()).contains(&window), "the window region hangs off the area");
    assert_eq!(part.tree().node(transform)?.kind, InterfaceNodeKind::Panel);
    assert!(part.children_of(window).contains(&transform), "the transform panel hangs off the window region");

    let layouts = part.children_of(transform);
    let body = *layouts.first().ok_or("the transform panel holds a layout")?;

    assert_eq!(part.tree().node(body)?.kind, InterfaceNodeKind::Layout);

    let rows = widgets_under(part, body);

    for (paths, key) in [
        (&[LOCATION_PATH][..], location_key()),
        (&ROTATION_PATHS[..], rotation_key()),
        (&[SCALE_PATH][..], scale_key()),
    ] {
        let reading = part.widgets_reading(key);

        assert!(!reading.is_empty(), "no widget reads the key of {paths:?}");

        for widget in reading {
            let path = part.widget_path(widget).ok_or("a reading widget has no property path")?;

            assert!(rows.contains(&widget), "{path} is read outside the transform panel's layout");
            assert!(paths.contains(&element_path(path).0), "{path} reads the key of {paths:?}");
        }
    }

    Ok(())
}

#[test]
fn a_change_to_one_objects_location_repaints_only_the_location_widgets() -> TestOutcome {
    let mut atlas = interface_atlas()?;
    let mut editor = editor_showing("object", &mut atlas);
    let before = every_widget_revision(editor.part_tree());
    let builds_before = editor.part_tree().panel_builds();
    let location_widgets: BTreeSet<u32> =
        editor.part_tree().widgets_reading(location_key()).iter().map(|widget| widget.index).collect();
    let moved: HashMap<String, LiveProperty> = location_element_paths()
        .into_iter()
        .zip([1.0, 2.0, 3.0])
        .map(|(path, metres)| {
            (path, LiveProperty { value: ShownValue::Real(metres), control: None, settable: true, arrives: None })
        })
        .collect();

    assert!(!location_widgets.is_empty(), "the location row is on the tree");
    assert_eq!(editor.paths_reached_by(&[location_key()]), location_element_paths());

    editor.adopt_changed_values(REVISION + 1, moved, &[location_key()]);
    editor.draw_list(&mut atlas);

    let after = every_widget_revision(editor.part_tree());

    assert_eq!(before.len(), after.len(), "a value change rebuilt part of the tree");

    for (widget, revisions) in &after {
        let held = before.get(widget).ok_or("a widget was replaced by a value change")?;
        let refreshed = revisions.content != held.content;

        assert_eq!(refreshed, location_widgets.contains(&widget.index), "widget {widget:?} refreshed wrongly");
    }

    let radius = editor.last_placement_radius();

    assert_eq!(radius.widgets_refreshed as usize, location_widgets.len());
    assert_eq!(radius.nodes_laid_out, 0);
    assert_eq!(editor.part_tree().panel_builds(), builds_before);

    Ok(())
}

#[test]
fn a_tab_switch_rebuilds_only_the_window_regions_panels() -> TestOutcome {
    let mut atlas = interface_atlas()?;
    let mut editor = editor_showing("object", &mut atlas);
    let part = editor.part_tree();
    let header = part.region_node(RegionType::Header).ok_or("the area has a header region")?;
    let header_widgets: Vec<InterfaceNodeId> = widgets_under(part, header);
    let object_panels: Vec<InterfaceNodeId> = part.panels().iter().map(|panel| panel.node).collect();
    let builds_before = part.panel_builds();

    assert!(!object_panels.is_empty(), "the object tab shows panels");

    editor.show_tab("physics");
    read_every_value(&mut editor);
    editor.draw_list(&mut atlas);

    let part = editor.part_tree();
    let window = part.region_node(RegionType::Window).ok_or("the area has a window region")?;
    let physics_panels: Vec<InterfaceNodeId> = part.panels().iter().map(|panel| panel.node).collect();

    assert!(!physics_panels.is_empty(), "the physics tab shows panels");
    assert!(object_panels.iter().all(|panel| part.tree().node(*panel).is_err()), "an object panel survived");
    assert!(physics_panels.iter().all(|panel| part.children_of(window).contains(panel)));
    assert_eq!(part.panel_builds() - builds_before, physics_panels.len() as u64);
    assert_eq!(part.panel_node(TRANSFORM_PANEL), None);
    assert!(
        header_widgets.iter().all(|widget| part.tree().node(*widget).is_ok()),
        "a tab switch rebuilt the header region"
    );

    Ok(())
}
