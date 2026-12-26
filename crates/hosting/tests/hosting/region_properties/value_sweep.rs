use melyth_action_values::curves::modeling::point_primitives::CurvePrimitive;
use melyth_action_values::document::command::kinds::Command;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::light::probe_data::LightProbeType;
use melyth_action_values::rigging::object::kind::EmptyDisplay;
use melyth_actions::actions_physics::force_field_action::ForceFieldAction;
use melyth_actions::actions_physics::rigid_body_action::RigidBodyAction;
use melyth_actions::object::object_add_actions::object_add_action::ObjectAddAction;
use melyth_actions::operator_ids::Action;
use melyth_application::engine_connection::connect_application_engine;
use melyth_application::session_client_core::job_runner::start_or_apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::interface_region_content::melyth_region_properties::refresh_properties_editor;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::panels::panel_row::{PanelLayout, PanelRow};
use melyth_interface::region::interface_region::InterfaceRegion;
use melyth_interface::region::live_property::LiveProperty;
use melyth_interface::region::live_property_reading::{live_property_of, parse_engine_path};
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::view_state::properties_subject::PropertiesSubject;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_operators::action_context::ActionContext;
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use std::collections::HashMap;

pub const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

pub const SCENE_TABS: [&str; 6] = ["tool", "render", "output", "viewLayer", "scene", "world"];

pub const OBJECT_TABS: [&str; 9] =
    ["collection", "object", "modifiers", "particles", "physics", "constraints", "data", "material", "texture"];

pub const ARRIVAL_MARKS: [&str; 3] = ["(#", "(R", "(P"];

pub const TOOLTIP_ARRIVAL: &str = "arrives in";

#[derive(Debug)]
pub struct EmptyWidget {
    pub case: String,
    pub panel: String,
    pub path: String,
    pub label: String,
    pub enabled: bool,
}

pub fn load_system_atlas() -> GlyphAtlas {
    let font_bytes =
        std::fs::read(SYSTEM_FONT_PATH).unwrap_or_else(|error| panic!("the system font is readable: {error}"));

    GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font loads: {error}"))
}

pub fn is_arriving(label: &str) -> bool {
    ARRIVAL_MARKS.iter().any(|mark| label.contains(mark))
}

pub fn collect_empty_widgets(nodes: &[PanelRow], shown: &ShownWidgets, found: &mut Vec<EmptyWidget>) {
    for node in nodes {
        let shown_label = match node {
            PanelRow::Property { label, .. } | PanelRow::Operator { label, .. } => label.as_str(),
            PanelRow::Label { text, .. } | PanelRow::StyledLabel { text, .. } => text.as_str(),
            _ => "",
        };

        if is_arriving(shown_label) {
            found.push(EmptyWidget {
                case: shown.case.clone(),
                panel: shown.panel.clone(),
                path: "arrival in label".to_owned(),
                label: shown_label.to_owned(),
                enabled: false,
            });
        }

        match node {
            PanelRow::Tooltip { text, .. } if text.contains(TOOLTIP_ARRIVAL) => {}
            PanelRow::Property { field: path, .. } if path.is_empty() => {}
            PanelRow::Property { field: path, label, enabled, .. } => {
                let missing =
                    shown.values.get(path.path()).is_none_or(|shown_value| *shown_value == ShownValue::Missing);

                if missing {
                    found.push(EmptyWidget {
                        case: shown.case.clone(),
                        panel: shown.panel.clone(),
                        path: path.path().to_owned(),
                        label: label.clone(),
                        enabled: *enabled,
                    });
                }
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. }
            | PanelRow::ActiveWhen { children, .. }
            | PanelRow::EnabledWhen { children, .. }
            | PanelRow::Inactive { children }
            | PanelRow::Indented { children, .. } => collect_empty_widgets(children, shown, found),
            _ => {}
        }
    }
}

pub struct ShownWidgets {
    pub case: String,
    pub panel: String,
    pub values: HashMap<String, ShownValue>,
}

pub fn collect_panel_widgets(panel: &PanelLayout, shown: &mut ShownWidgets, found: &mut Vec<EmptyWidget>) {
    shown.panel.clone_from(&panel.id);
    collect_empty_widgets(&panel.header, shown, found);
    collect_empty_widgets(&panel.body, shown, found);

    for child in &panel.children {
        collect_panel_widgets(child, shown, found);
    }
}

pub fn collect_panel_titles(panel: &PanelLayout, titles: &mut Vec<String>) {
    titles.push(panel.title.clone());

    for child in &panel.children {
        collect_panel_titles(child, titles);
    }
}

fn apply_request(engine: &mut Engine, action: &Action) -> bool {
    let action = action.clone();
    let context = ActionContext { window: None, source: Source::User };

    start_or_apply_action(engine, context, action).is_ok()
}

fn activate_part_named(engine: &mut Engine, name: &str) {
    let part = engine.document.project.parts().iter().find(|part| part.name == name).map(|part| part.id);

    let active = Some(part.unwrap_or_else(|| panic!("no part named {name}")));
    let selected = engine.document.project.selected_parts().clone();

    engine
        .execute(Command::SetSelection { selected, active }, Source::User, None)
        .unwrap_or_else(|error| panic!("the part is active: {error}"));
}

fn add_every_object_kind(engine: &mut Engine) -> Vec<(String, String)> {
    let mut cases = vec![
        ("mesh".to_owned(), "Cube".to_owned()),
        ("camera".to_owned(), "Camera".to_owned()),
        ("light".to_owned(), "Light".to_owned()),
    ];
    let requests = [
        (
            "empty",
            Action::ObjectAdd(ObjectAddAction::AddEmpty {
                display: EmptyDisplay::PlainAxes,
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "armature",
            Action::ObjectAdd(ObjectAddAction::AddArmature {
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "lattice",
            Action::ObjectAdd(ObjectAddAction::AddLattice {
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "curve",
            Action::ObjectAdd(ObjectAddAction::AddCurvePrimitive {
                primitive: CurvePrimitive::Bezier,
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "surface",
            Action::ObjectAdd(ObjectAddAction::AddCurvePrimitive {
                primitive: CurvePrimitive::SurfacePatch,
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "text",
            Action::ObjectAdd(ObjectAddAction::AddText {
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "metaball",
            Action::ObjectAdd(ObjectAddAction::AddMetaball {
                primitive: Default::default(),
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "point_cloud",
            Action::ObjectAdd(ObjectAddAction::AddPointCloud {
                name: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "volume",
            Action::ObjectAdd(ObjectAddAction::AddVolume {
                name: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "hair_curves",
            Action::ObjectAdd(ObjectAddAction::AddRandomCurves {
                name: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
        (
            "light_probe",
            Action::ObjectAdd(ObjectAddAction::AddLightProbe {
                probe: LightProbeType::Sphere,
                name: Default::default(),
                radius_metres: Default::default(),
                align: Default::default(),
                location_metres: Default::default(),
                reference_euler_radians: Default::default(),
            }),
        ),
    ];

    for (kind, request) in requests {
        if !apply_request(engine, &request) {
            println!("UNAPPLIED {request:?}");
            continue;
        }

        let added = engine.project().active_part().and_then(|id| engine.project().parts().by_id(id));

        cases.push((kind.to_owned(), added.unwrap_or_else(|| panic!("the added object is active")).name.clone()));
    }

    cases
}

#[test]
fn every_properties_tab_of_the_startup_scene_shows_a_value_in_every_value_widget() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let mut atlas = load_system_atlas();
    let cases = add_every_object_kind(&mut engine);
    let mut found = Vec::new();

    activate_part_named(&mut engine, "Cube");
    for tab in SCENE_TABS {
        found.extend(empty_widgets_of_tab(&*engine.published_snapshot(), &mut atlas, "scene", tab));
    }

    for (kind, name) in &cases {
        activate_part_named(&mut engine, name);

        let tabs: &[&str] = if kind == "mesh" { &OBJECT_TABS } else { &["object", "data"] };

        for tab in tabs {
            let subject_tab_shown = !(*tab == "data" && kind == "empty");
            if subject_tab_shown {
                found.extend(empty_widgets_of_tab(&*engine.published_snapshot(), &mut atlas, kind, tab));
            }
        }
    }

    let mut counts: Vec<(String, usize)> = Vec::new();

    for widget in &found {
        println!(
            "EMPTY {} | {} | {} | {} | {}",
            widget.case,
            widget.panel,
            widget.path,
            widget.label,
            if widget.enabled { "enabled" } else { "disabled" }
        );
        match counts.iter_mut().find(|(case, _)| *case == widget.case) {
            Some((_, count)) => *count += 1,
            None => counts.push((widget.case.clone(), 1)),
        }
    }

    let mut paths: Vec<&str> = found.iter().map(|widget| widget.path.as_str()).collect();

    paths.sort_unstable();
    paths.dedup();
    for path in paths {
        let reading = parse_engine_path(path).map(|parsed| engine.property(&parsed));

        println!("READING {path}: {reading:?}");
    }

    for (case, count) in &counts {
        println!("COUNT {case}: {count}");
    }

    assert!(found.is_empty(), "{} value widgets show no value", found.len());
}

#[test]
fn the_startup_scene_shows_the_reference_values_that_were_missing() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let render = shown_values_of_tab(&*engine.published_snapshot(), "render");
    let output = shown_values_of_tab(&*engine.published_snapshot(), "output");
    let scene = shown_values_of_tab(&*engine.published_snapshot(), "scene");
    let material = shown_values_of_tab(&*engine.published_snapshot(), "material");
    let object_data = shown_values_of_tab(&*engine.published_snapshot(), "data");
    let choice = |name: &str| ShownValue::Choice(name.to_owned());

    assert_eq!(render.get("scene.view_settings.view_transform"), Some(&choice("AgX")));
    assert_eq!(render.get("scene.view_settings.look"), Some(&choice("None")));
    assert_eq!(render.get("scene.display_settings.display_device"), Some(&choice("sRGB")));
    assert_eq!(render.get("scene.display_settings.emulation"), Some(&choice("AUTO")));
    assert_eq!(render.get("scene.sequencer_colorspace_settings.name"), Some(&choice("sRGB")));
    assert_eq!(render.get("scene.view_settings.use_curve_mapping"), Some(&ShownValue::Flag(false)));
    assert_eq!(output.get("scene.render.views.active.file_suffix"), Some(&ShownValue::Text("_L".to_owned())));
    assert_eq!(scene.get("scene.use_gravity"), Some(&ShownValue::Flag(true)));
    assert_eq!(scene.get("scene.gravity"), Some(&ShownValue::Reals(vec![0.0, 0.0, -9.81])));
    assert_eq!(scene.get("scene.camera"), Some(&ShownValue::Text("Camera".to_owned())));
    assert_eq!(material.get("materials[\"Material\"].roughness"), Some(&ShownValue::Real(0.5)));
    assert_eq!(material.get("materials[\"Material\"].surface_render_method"), Some(&choice("DITHERED")));
    assert_eq!(object_data.get("objects[\"Cube\"].data.use_auto_texspace"), Some(&ShownValue::Flag(true)));
    assert_eq!(object_data.get("objects[\"Cube\"].data.remesh_mode"), Some(&choice("VOXEL")));
}

#[test]
fn affect_only_options_read_and_write_the_tool_settings() {
    use melyth_operators::session_pick_core::selected_property_edit::SelectedPropertyEditEngine;

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let path = "scene.tool_settings.use_transform_data_origin";

    assert_eq!(live_property_of(&*engine.published_snapshot(), path).value, ShownValue::Flag(false));

    let parsed = PropertyPath::parse(path).expect("the path parses");
    let set = engine.set_property(&parsed, PropertyValue::Boolean(true), Default::default(), Source::User, None);

    assert!(set.is_ok(), "{set:?}");
    assert!(engine.document.project.tool_settings().affect_only_origins);
}

#[test]
fn the_physics_tab_draws_a_card_for_every_physics_the_object_has() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let mut atlas = load_system_atlas();

    activate_part_named(&mut engine, "Cube");
    assert!(
        apply_request(
            &mut engine,
            &Action::ForceField(ForceFieldAction::ForcefieldToggle { part: Default::default() })
        ),
        "the force field turns on"
    );
    assert!(
        apply_request(&mut engine, &Action::RigidBody(RigidBodyAction::ObjectAdd { body_type: Default::default() })),
        "the body is added"
    );
    assert!(
        apply_request(
            &mut engine,
            &Action::RigidBody(RigidBodyAction::ConstraintAdd { constraint_type: Default::default() })
        ),
        "the constraint is added"
    );

    let titles = panel_titles_of_tab(&*engine.published_snapshot(), &mut atlas, "physics", &[]);

    for wanted in ["Force Fields", "Rigid Body", "Rigid Body Constraint"] {
        assert!(titles.iter().any(|title| title == wanted), "{wanted} is missing from {titles:?}");
    }
}

#[test]
fn the_scene_tab_draws_the_rigid_body_world_it_has() {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::startup();
    let mut atlas = load_system_atlas();

    assert!(apply_request(&mut engine, &Action::RigidBody(RigidBodyAction::WorldAdd)), "the world is added");

    let titles =
        panel_titles_of_tab(&*engine.published_snapshot(), &mut atlas, "scene", &["SCENE_PT_rigid_body_world"]);

    for wanted in ["Rigid Body World", "Settings", "Cache", "Field Weights"] {
        assert!(titles.iter().any(|title| title == wanted), "{wanted} is missing from {titles:?}");
    }
}

fn empty_widgets_of_tab(engine: &EngineSnapshot, atlas: &mut GlyphAtlas, case: &str, tab: &str) -> Vec<EmptyWidget> {
    let subject = PropertiesSubject::showing(tab);
    let mut editor = PropertiesEditor::new(360.0, 4000.0);

    editor.request_tab(tab);
    refresh_properties_editor(&mut editor, engine, &subject);
    if editor.shown_tab() != tab {
        println!("UNSHOWN {case} {tab}");
        return Vec::new();
    }

    let locals = editor.content().local_values.clone();
    let region = editor.active_panels_mut().unwrap_or_else(|| panic!("the tab has a region"));
    let live: HashMap<String, LiveProperty> =
        region.property_paths().iter().map(|path| (path.clone(), live_property_of(engine, path))).collect();
    let mut values: HashMap<String, ShownValue> =
        live.iter().map(|(path, property)| (path.clone(), property.value.clone())).collect();

    values.extend(locals);
    region.adopt_values(1, live);
    region.laid_out(atlas);

    let mut shown = ShownWidgets { case: format!("{case} {tab}"), panel: String::new(), values };
    let mut found = Vec::new();

    for panel in &region.region_layout().panels {
        collect_panel_widgets(panel, &mut shown, &mut found);
    }

    found
}

fn press_panel_header(region: &mut InterfaceRegion, panel_id: &str) {
    let Some(header) = region
        .targets()
        .iter()
        .find(|target| matches!(&target.action, HitAction::TogglePanel { id } if id == panel_id))
    else {
        panic!("the {panel_id} header is laid out");
    };

    let point = RegionPoint { x: header.rect.x + 6.0, y: header.rect.y + header.rect.height * 0.5 };

    region.respond(&RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 1,
    });
    region.respond(&RegionEvent::PointerReleased {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
    });
}

fn shown_values_of_tab(engine: &EngineSnapshot, tab: &str) -> HashMap<String, ShownValue> {
    let subject = PropertiesSubject::showing(tab);
    let mut editor = PropertiesEditor::new(360.0, 4000.0);

    editor.request_tab(tab);
    refresh_properties_editor(&mut editor, engine, &subject);

    let region = editor.active_panels_mut().unwrap_or_else(|| panic!("the tab has a region"));

    region.property_paths().iter().map(|path| (path.clone(), live_property_of(engine, path).value)).collect()
}

fn panel_titles_of_tab(engine: &EngineSnapshot, atlas: &mut GlyphAtlas, tab: &str, opened: &[&str]) -> Vec<String> {
    let subject = PropertiesSubject::showing(tab);
    let mut editor = PropertiesEditor::new(360.0, 4000.0);

    editor.request_tab(tab);
    refresh_properties_editor(&mut editor, engine, &subject);

    let Some(region) = editor.active_panels_mut() else { return Vec::new() };

    let live: HashMap<String, LiveProperty> =
        region.property_paths().iter().map(|path| (path.clone(), live_property_of(engine, path))).collect();

    region.adopt_values(1, live);
    region.laid_out(atlas);

    for panel_id in opened {
        press_panel_header(region, panel_id);
        region.laid_out(atlas);
    }

    let mut titles = Vec::new();

    for panel in &region.region_layout().panels {
        collect_panel_titles(panel, &mut titles);
    }

    titles
}
