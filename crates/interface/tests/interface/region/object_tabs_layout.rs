use std::collections::BTreeMap;
use std::collections::HashMap;
use std::time::Instant;

use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionEvent};
use melyth_interface::panels::panel_row::PanelRow;
use melyth_interface::panels::panel_state_context::PanelStateContext;
use melyth_interface::panels::properties_content::{ListContent, PropertiesContent, StackEntry};
use melyth_interface::region::interface_region::InterfaceRegion;
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REVISION: u64 = 3;
const HEAVY_SWITCH_BUDGET_MICROS: f64 = 1000.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn pairs(entries: &[(&str, &str)]) -> Vec<(String, String)> {
    entries.iter().map(|(key, shown)| ((*key).to_owned(), (*shown).to_owned())).collect()
}

fn object_content(object: &str, recorded: &str, data_table: &str, tool_table: &str) -> PropertiesContent {
    let root = format!("objects[\"{object}\"]");
    let data_root = format!("{root}.data");

    PropertiesContent {
        states: PanelStateContext::of_recorded(recorded, &[], &["engine=eevee"], None),
        tables: pairs(&[("data", data_table), ("tool", tool_table)]).into(),
        owner_roots: vec![
            ("Object".to_owned(), root.clone()),
            ("ObjectDisplay".to_owned(), format!("{root}.display")),
            ("Mesh".to_owned(), data_root.clone()),
            ("Camera".to_owned(), data_root.clone()),
            ("Light".to_owned(), data_root.clone()),
            ("PointLight".to_owned(), data_root.clone()),
            ("CameraDOFSettings".to_owned(), format!("{data_root}.dof")),
        ],
        data_block_names: vec![("data".to_owned(), format!("{data_root}.name"))],
        lists: BTreeMap::from([(
            "material_slots".to_owned(),
            ListContent {
                rows: vec!["Material".to_owned()],
                active: Some(0),
                arrival: None,
                checks: Vec::new(),
                icons: Vec::new(),
            },
        )]),
        ..PropertiesContent::default()
    }
}

fn cube_content() -> PropertiesContent {
    let modifier = |name: &str, kind: &str, struct_name: &str| StackEntry {
        name: name.to_owned(),
        type_identifier: kind.to_owned(),
        struct_name: struct_name.to_owned(),
        path: format!("objects[\"Cube\"].modifiers[\"{name}\"]"),
    };
    let constraint = StackEntry {
        name: "Copy Location".to_owned(),
        type_identifier: "COPY_LOCATION".to_owned(),
        struct_name: "CopyLocationConstraint".to_owned(),
        path: "objects[\"Cube\"].constraints[\"Copy Location\"]".to_owned(),
    };

    PropertiesContent {
        modifiers: vec![
            modifier("Subdivision", "SUBSURF", "SubsurfModifier"),
            modifier("Bevel", "BEVEL", "BevelModifier"),
            modifier("Array", "ARRAY", "ArrayModifier"),
        ],
        object_constraints: vec![constraint],
        ..object_content("Cube", "object=mesh", "data.mesh", "tool.object")
    }
}

fn editor_with(content: PropertiesContent) -> PropertiesEditor {
    let mut editor = PropertiesEditor::new(360.0, 900.0);

    editor.set_content(content);

    editor
}

fn titles_of_tab(editor: &mut PropertiesEditor, atlas: &mut GlyphAtlas, tab: &str) -> Vec<String> {
    editor.show_tab(tab);
    let Some(region) = editor.active_panels_mut() else { return Vec::new() };

    if region.needs_values(REVISION) {
        region.adopt_values(REVISION, HashMap::new());
    }

    region.laid_out(atlas);

    region.panel_titles().into_iter().map(str::to_owned).collect()
}

fn assert_titles(titles: &[String], expected: &[&str], tab: &str) {
    println!("{tab}: {titles:?}");

    for title in expected {
        assert!(titles.iter().any(|shown| shown == title), "{tab} lacks {title}: {titles:?}");
    }
}

#[test]
fn a_default_cube_shows_its_object_tabs() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(cube_content());

    let tool = titles_of_tab(&mut editor, &mut atlas, "tool");
    let object = titles_of_tab(&mut editor, &mut atlas, "object");
    let modifiers = titles_of_tab(&mut editor, &mut atlas, "modifiers");
    let constraints = titles_of_tab(&mut editor, &mut atlas, "constraints");
    let object_data = titles_of_tab(&mut editor, &mut atlas, "data");
    let material = titles_of_tab(&mut editor, &mut atlas, "material");
    let particles = titles_of_tab(&mut editor, &mut atlas, "particles");
    let physics = titles_of_tab(&mut editor, &mut atlas, "physics");
    let texture = titles_of_tab(&mut editor, &mut atlas, "texture");
    let collection = titles_of_tab(&mut editor, &mut atlas, "collection");

    assert_titles(&tool, &["Options", "Workspace"], "tool");
    assert_titles(&object, &["Transform", "Relations", "Collections", "Instancing", "Visibility"], "object");
    assert_titles(&modifiers, &["Subdivision", "Bevel", "Array"], "modifiers");
    assert_titles(&constraints, &["Object Constraints", "Copy Location"], "constraints");
    assert_titles(&object_data, &["Vertex Groups", "Shape Keys", "UV Maps", "Color Attributes", "Attributes"], "data");
    assert_titles(&material, &["Preview"], "material");
    assert!(!particles.is_empty(), "particles shows its context panel");
    assert!(!physics.is_empty(), "physics shows its add buttons");
    assert!(!texture.is_empty(), "texture shows its context panel");
    assert_titles(&collection, &["Visibility", "Instancing"], "collection");

    Ok(())
}

#[test]
fn a_camera_shows_lens_panels_and_hides_mesh_only_panels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(object_content("Camera", "object=camera", "data.camera", "tool.object"));

    let object = titles_of_tab(&mut editor, &mut atlas, "object");
    let object_data = titles_of_tab(&mut editor, &mut atlas, "data");

    assert_titles(&object, &["Transform", "Relations"], "camera object");
    assert!(!object.iter().any(|title| title == "Instancing"), "a camera has no instancing panel");
    assert_titles(&object_data, &["Lens", "Camera", "Depth of Field", "Viewport Display"], "camera data");

    Ok(())
}

#[test]
fn a_point_light_shows_its_light_panels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(object_content("Light", "object=light,light=point", "data.light", "tool.object"));

    let object = titles_of_tab(&mut editor, &mut atlas, "object");
    let object_data = titles_of_tab(&mut editor, &mut atlas, "data");

    assert_titles(&object, &["Transform", "Visibility"], "light object");
    assert!(!object_data.is_empty(), "the light data tab has panels");
    assert!(!object_data.iter().any(|title| title == "Spot Shape"), "a point light has no spot panel: {object_data:?}");

    Ok(())
}

#[test]
fn every_paint_mode_tool_tab_has_panels() -> TestOutcome {
    let mut atlas = load_system_atlas()?;

    for (recorded, table) in [
        ("object=mesh", "tool.object"),
        ("object=mesh,mode=edit", "tool.edit"),
        ("object=mesh,mode=sculpt", "tool.sculpt"),
        ("object=mesh,mode=vertex_paint", "tool.vertex_paint"),
        ("object=mesh,mode=weight_paint", "tool.weight_paint"),
        ("object=mesh,mode=texture_paint", "tool.texture_paint"),
        ("object=armature,mode=pose", "tool.pose"),
    ] {
        let deviations: &[&str] =
            if recorded.contains("mode=") && recorded.starts_with("object=mesh") { &[recorded] } else { &[] };
        let base = if deviations.is_empty() { recorded } else { "object=mesh" };
        let content = PropertiesContent {
            states: PanelStateContext::of_recorded(base, deviations, &[], None),
            tables: pairs(&[("tool", table)]).into(),
            ..PropertiesContent::default()
        };
        let mut editor = editor_with(content);
        let titles = titles_of_tab(&mut editor, &mut atlas, "tool");

        println!("{table}: {titles:?}");
        assert!(!titles.is_empty(), "{table} has no panels");
    }

    Ok(())
}

#[test]
fn opening_a_closed_object_panel_lays_out_its_rows() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(cube_content());

    titles_of_tab(&mut editor, &mut atlas, "object");

    let region = editor.active_panels_mut().ok_or("the Object tab has a region")?;
    let panel_id = "OBJECT_PT_relations";
    let body_control = "objects[\"Cube\"].parent_type";
    let lays_out_parent =
        |region: &InterfaceRegion| region.targets().iter().any(|target| target.control_id == body_control);
    let header = region
        .targets()
        .iter()
        .find(|target| matches!(&target.action, HitAction::TogglePanel { id } if id == panel_id))
        .ok_or("the Relations panel header is laid out")?;
    let point = RegionPoint { x: header.rect.x + 6.0, y: header.rect.y + header.rect.height * 0.5 };

    assert!(!lays_out_parent(region));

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
    region.laid_out(&mut atlas);

    assert!(lays_out_parent(region));

    Ok(())
}

#[test]
fn switching_to_the_heaviest_tab_and_laying_it_out_stays_under_a_millisecond() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let tabs = ["tool", "object", "modifiers", "constraints", "data", "material", "texture", "collection"];
    let mut heaviest = (0.0_f64, String::new());

    for tab in tabs {
        let mut editor = editor_with(cube_content());

        titles_of_tab(&mut editor, &mut atlas, tab);
        editor.show_tab("render");

        let repeat_count = 20_u32;
        let mut best_micros = f64::MAX;

        for _ in 0..repeat_count {
            let mut fresh = editor_with(cube_content());
            let started = Instant::now();

            titles_of_tab(&mut fresh, &mut atlas, tab);
            fresh.draw_list(&mut atlas);
            best_micros = best_micros.min(started.elapsed().as_secs_f64() * 1.0e6);
        }

        println!("{tab}: built, laid out and composed in {best_micros:.1} us");

        if best_micros > heaviest.0 {
            heaviest = (best_micros, tab.to_owned());
        }
    }

    assert!(heaviest.0 < HEAVY_SWITCH_BUDGET_MICROS, "switching to {} took {:.1} us", heaviest.1, heaviest.0);

    Ok(())
}

fn skin_content() -> PropertiesContent {
    PropertiesContent {
        modifiers: vec![StackEntry {
            name: "Skin".to_owned(),
            type_identifier: "SKIN".to_owned(),
            struct_name: "SkinModifier".to_owned(),
            path: "objects[\"Cube\"].modifiers[\"Skin\"]".to_owned(),
        }],
        local_values: vec![("properties_editor.object_has_skin_data".to_owned(), ShownValue::Flag(true))],
        ..object_content("Cube", "object=mesh", "data.mesh", "tool.object")
    }
}

#[test]
fn a_hovered_button_returns_its_tooltip_and_a_disabled_condition_greys_it() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(skin_content());

    titles_of_tab(&mut editor, &mut atlas, "modifiers");
    let Some(region) = editor.active_panels_mut() else { return Err("no modifier region".into()) };

    let targets = region.laid_out(&mut atlas).hits.targets.clone();
    let armature = targets.iter().find(|target| target.control_id.contains("skin_armature_create"));
    let skin_data = targets.iter().find(|target| target.control_id.contains("add_skin_data"));
    let Some(armature) = armature else { return Err("no Create Armature button".into()) };

    let centre =
        RegionPoint { x: armature.rect.x + armature.rect.width / 2.0, y: armature.rect.y + armature.rect.height / 2.0 };

    region.respond(&RegionEvent::PointerMoved { point: centre, modifiers: KeyModifiers::default() });

    assert_eq!(armature.tooltip.as_deref(), Some("Create an armature that parallels the skin layout"));
    assert_eq!(region.hovered_tooltip(), Some("Create an armature that parallels the skin layout"));
    assert_eq!(skin_data.map(|target| target.enabled), Some(false), "Add Skin Data is off once skin data exists");

    Ok(())
}

#[test]
fn hidden_panel_ids_and_prefixes_leave_the_tool_tab() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(cube_content());

    let shown = titles_of_tab(&mut editor, &mut atlas, "tool");
    let Some(region) = editor.active_panels_mut() else { return Err("no tool region".into()) };

    let hidden_now = region.hide_panels(&["WORKSPACE_PT_*"]);
    let hidden_again = region.hide_panels(&["WORKSPACE_PT_*"]);

    region.adopt_values(REVISION + 1, HashMap::new());
    region.laid_out(&mut atlas);

    let titles: Vec<String> = region.panel_titles().into_iter().map(str::to_owned).collect();

    assert!(shown.iter().any(|title| title == "Workspace"), "{shown:?}");
    assert!(hidden_now && !hidden_again);
    assert!(!titles.iter().any(|title| title == "Workspace"), "{titles:?}");
    assert!(titles.iter().any(|title| title == "Options"), "{titles:?}");

    Ok(())
}

fn sculpt_draw_content() -> PropertiesContent {
    use melyth_interface::panels::panel_subject::PanelSubject;

    let brush = PanelSubject {
        mode: "sculpt".to_owned(),
        subject_type: "draw".to_owned(),
        fields: pairs(&[
            ("size_unit", "view"),
            ("use_unified_size", "true"),
            ("use_unified_strength", "false"),
            ("show_size_curve", "false"),
            ("show_strength_curve", "false"),
            ("show_jitter_curve", "false"),
            ("curve_distance_falloff_preset", "custom"),
            ("stroke_method", "space"),
            ("jitter_unit", "view"),
            ("edited", "false"),
            ("palette", "none"),
        ]),
    };
    let paint = "scene.tool_settings.sculpt";

    PropertiesContent {
        states: PanelStateContext::of_recorded("object=mesh", &["object=mesh,mode=sculpt"], &[], None)
            .with_subject(brush),
        tables: pairs(&[("tool", "tool.sculpt")]).into(),
        owner_roots: vec![
            ("Brush".to_owned(), format!("{paint}.brush")),
            ("Paint".to_owned(), paint.to_owned()),
            ("Sculpt".to_owned(), paint.to_owned()),
            ("UnifiedPaintSettings".to_owned(), format!("{paint}.unified_paint_settings")),
        ],
        ..PropertiesContent::default()
    }
}

#[test]
fn brush_settings_start_with_size_under_the_header() -> TestOutcome {
    use melyth_interface::hit_path::hit_list::WidgetKind;

    let mut atlas = load_system_atlas()?;
    let mut editor = editor_with(sculpt_draw_content());

    titles_of_tab(&mut editor, &mut atlas, "tool");

    let region = editor.active_panels_mut().ok_or("the tool tab has a region")?;
    let targets = region.laid_out(&mut atlas).hits.targets.clone();
    let header = targets
        .iter()
        .find(|target| target.kind == WidgetKind::PanelHeader && target.control_id == "VIEW3D_PT_tools_brush_settings")
        .ok_or("Brush Settings has a header")?;
    let first_row = targets
        .iter()
        .filter(|target| target.rect.y > header.rect.max_y() && target.kind != WidgetKind::PanelHeader)
        .min_by(|first, second| first.rect.y.total_cmp(&second.rect.y))
        .ok_or("Brush Settings has rows")?;

    assert!(first_row.rect.y - header.rect.max_y() < 40.0, "a gap opens above {}", first_row.control_id);

    Ok(())
}

fn placeholder_operators(nodes: &[PanelRow], found: &mut Vec<String>) {
    const PLACEHOLDER_OPERATORS: [&str; 4] =
        ["template.ID", "template.node_view", "template.asset_shelf_popover", "template.search"];
    const PLACEHOLDER_TITLES: [&str; 3] = ["Data-Block", "Node View", "Asset Shelf Popover"];

    for node in nodes {
        match node {
            PanelRow::Operator { operation, label, .. } => {
                let id = operation.control_id();
                if PLACEHOLDER_OPERATORS.contains(&id.as_str()) || PLACEHOLDER_TITLES.contains(&label.as_str()) {
                    found.push(format!("{id} \"{label}\""));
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
            | PanelRow::Indented { children, .. } => placeholder_operators(children, found),
            _ => {}
        }
    }
}

#[test]
fn no_properties_tab_draws_a_template_placeholder() {
    use melyth_interface::region::tab_layout::panels_of_tab;

    let data_tables = [
        "data.armature",
        "data.camera",
        "data.curve",
        "data.curves",
        "data.empty",
        "data.lattice",
        "data.light",
        "data.lightprobe",
        "data.mesh",
        "data.metaball",
        "data.pointcloud",
        "data.volume",
    ];
    let tool_tables = [
        "tool.object",
        "tool.edit",
        "tool.pose",
        "tool.sculpt",
        "tool.texture_paint",
        "tool.vertex_paint",
        "tool.weight_paint",
    ];
    let mut cases: Vec<(&str, &str)> = data_tables.iter().map(|table| ("data", *table)).collect();

    cases.extend(tool_tables.iter().map(|table| ("tool", *table)));
    cases.extend(
        [
            "object",
            "material",
            "texture",
            "particles",
            "physics",
            "constraints",
            "modifiers",
            "collection",
            "bone",
            "bone_constraints",
            "render",
            "output",
            "scene",
            "view_layer",
            "world",
        ]
        .iter()
        .map(|tab| (*tab, *tab)),
    );

    let mut found = Vec::new();

    for (tab, table) in cases {
        let mut content = cube_content();

        content.tables = pairs(&[(tab, table)]).into();

        for panel in panels_of_tab(tab, &content) {
            let mut panel_found = Vec::new();

            placeholder_operators(&panel.header, &mut panel_found);
            placeholder_operators(&panel.body, &mut panel_found);
            found.extend(panel_found.into_iter().map(|placeholder| format!("{table} {}: {placeholder}", panel.id)));
        }
    }

    assert!(found.is_empty(), "placeholders left: {found:#?}");
}
