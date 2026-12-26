use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use super::PANEL_FAMILIES;

use super::PanelLineReader;

use super::PanelTables;

use super::built_panel_tables;

use super::built_tab_panels;

use super::panel_of_tab;

use super::panel_lines;

use super::panels_of_tab;

use super::parsed_panel_line;
use super::prepare_panel_tables;
use crate::panels::panel_row::PanelRow;
use crate::panels::property_definitions::property_definition;

const SWIFT_PANEL_COUNT: usize = 993;
const RECORDED_MENU_BAR_COUNT: usize = 18;
const SWIFT_ROWS_WITHOUT_DEFINITION: usize = 553;

const RENDER_TAB_PANEL_IDS: [&str; 91] = [
    "RENDER_PT_context",
    "RENDER_PT_eevee_sampling",
    "RENDER_PT_eevee_sampling_viewport",
    "RENDER_PT_eevee_sampling_render",
    "RENDER_PT_eevee_sampling_shadows",
    "RENDER_PT_eevee_sampling_advanced",
    "RENDER_PT_eevee_light_paths",
    "RENDER_PT_eevee_clamping",
    "RENDER_PT_eevee_clamping_surface",
    "RENDER_PT_eevee_clamping_volume",
    "RENDER_PT_eevee_light_paths_intensity",
    "RENDER_PT_eevee_raytracing",
    "RENDER_PT_eevee_screen_trace",
    "RENDER_PT_eevee_denoise",
    "RENDER_PT_eevee_gi_approximation",
    "RENDER_PT_eevee_volumes",
    "RENDER_PT_eevee_volumes_range",
    "RENDER_PT_eevee_hair",
    "RENDER_PT_simplify",
    "RENDER_PT_simplify_viewport",
    "RENDER_PT_simplify_render",
    "RENDER_PT_simplify_greasepencil",
    "RENDER_PT_eevee_depth_of_field",
    "RENDER_PT_eevee_motion_blur",
    "RENDER_PT_eevee_motion_blur_curve",
    "RENDER_PT_eevee_film",
    "RENDER_PT_eevee_performance",
    "RENDER_PT_eevee_performance_memory",
    "RENDER_PT_eevee_performance_viewport",
    "RENDER_PT_eevee_performance_compositor",
    "RENDER_PT_eevee_performance_compositor_denoise_settings",
    "RENDER_PT_opengl_sampling",
    "RENDER_PT_opengl_lighting",
    "RENDER_PT_opengl_color",
    "RENDER_PT_opengl_options",
    "RENDER_PT_opengl_film",
    "CYCLES_RENDER_PT_sampling",
    "CYCLES_RENDER_PT_sampling_viewport",
    "CYCLES_RENDER_PT_sampling_viewport_denoise",
    "CYCLES_RENDER_PT_sampling_render",
    "CYCLES_RENDER_PT_sampling_render_denoise",
    "CYCLES_RENDER_PT_sampling_path_guiding",
    "CYCLES_RENDER_PT_sampling_path_guiding_debug",
    "CYCLES_RENDER_PT_sampling_lights",
    "CYCLES_RENDER_PT_sampling_advanced",
    "CYCLES_RENDER_PT_sampling_advanced_sample_subset",
    "CYCLES_RENDER_PT_light_paths",
    "CYCLES_RENDER_PT_light_paths_max_bounces",
    "CYCLES_RENDER_PT_light_paths_clamping",
    "CYCLES_RENDER_PT_light_paths_caustics",
    "CYCLES_RENDER_PT_light_paths_fast_gi",
    "CYCLES_RENDER_PT_volumes",
    "CYCLES_RENDER_PT_subdivision",
    "CYCLES_RENDER_PT_curves",
    "CYCLES_RENDER_PT_curves_viewport_display",
    "CYCLES_RENDER_PT_simplify",
    "CYCLES_RENDER_PT_simplify_viewport",
    "CYCLES_RENDER_PT_simplify_render",
    "CYCLES_RENDER_PT_simplify_culling",
    "CYCLES_VIEW3D_PT_simplify_greasepencil",
    "CYCLES_RENDER_PT_motion_blur",
    "CYCLES_RENDER_PT_motion_blur_curve",
    "CYCLES_RENDER_PT_film",
    "CYCLES_RENDER_PT_film_pixel_filter",
    "CYCLES_RENDER_PT_film_transparency",
    "CYCLES_RENDER_PT_performance",
    "CYCLES_RENDER_PT_performance_compositor",
    "CYCLES_RENDER_PT_performance_compositor_denoise_settings",
    "CYCLES_RENDER_PT_performance_threads",
    "CYCLES_RENDER_PT_performance_memory",
    "CYCLES_RENDER_PT_performance_texture_cache",
    "CYCLES_RENDER_PT_performance_acceleration_structure",
    "CYCLES_RENDER_PT_performance_final_render",
    "CYCLES_RENDER_PT_performance_viewport",
    "CYCLES_RENDER_PT_bake",
    "CYCLES_RENDER_PT_bake_influence",
    "CYCLES_RENDER_PT_bake_selected_to_active",
    "CYCLES_RENDER_PT_bake_output",
    "CYCLES_RENDER_PT_bake_output_margin",
    "CYCLES_RENDER_PT_debug",
    "RENDER_PT_gpencil",
    "RENDER_PT_grease_pencil_viewport",
    "RENDER_PT_grease_pencil_render",
    "RENDER_PT_freestyle",
    "RENDER_PT_color_management",
    "RENDER_PT_color_management_curves",
    "RENDER_PT_color_management_white_balance",
    "RENDER_PT_color_management_working_space",
    "RENDER_PT_color_management_advanced",
    "RENDER_PT_hydra_debug",
    "PROPERTIES_PT_navigation_bar",
];

const OUTPUT_TAB_PANEL_IDS: [&str; 16] = [
    "RENDER_PT_format",
    "RENDER_PT_frame_range",
    "RENDER_PT_time_stretching",
    "RENDER_PT_stereoscopy",
    "RENDER_PT_output",
    "RENDER_PT_output_views",
    "RENDER_PT_output_color_management",
    "RENDER_PT_output_pixel_density",
    "RENDER_PT_encoding",
    "RENDER_PT_encoding_video",
    "RENDER_PT_encoding_audio",
    "RENDER_PT_stamp",
    "RENDER_PT_stamp_note",
    "RENDER_PT_stamp_burn",
    "RENDER_PT_post_processing",
    "CYCLES_PT_post_processing",
];

const SCENE_TAB_PANEL_IDS: [&str; 14] = [
    "SCENE_PT_context_scene",
    "SCENE_PT_scene",
    "SCENE_PT_unit",
    "SCENE_PT_physics",
    "SCENE_PT_simulation",
    "SCENE_PT_keying_sets",
    "SCENE_PT_keying_set_paths",
    "SCENE_PT_keyframing_settings",
    "SCENE_PT_audio",
    "SCENE_PT_rigid_body_world",
    "SCENE_PT_rigid_body_world_settings",
    "SCENE_PT_eevee_light_probes",
    "SCENE_PT_animation",
    "SCENE_PT_custom_props",
];

const OBJECT_TAB_PANEL_IDS: [&str; 26] = [
    "OBJECT_PT_context_object",
    "OBJECT_PT_transform",
    "OBJECT_PT_delta_transform",
    "OBJECT_PT_parent_inverse_transform",
    "OBJECT_PT_relations",
    "OBJECT_PT_collections",
    "OBJECT_PT_instancing",
    "OBJECT_PT_instancing_size",
    "OBJECT_PT_motion_paths",
    "OBJECT_PT_motion_paths_display",
    "OBJECT_PT_shading",
    "OBJECT_PT_light_linking",
    "OBJECT_PT_shadow_linking",
    "OBJECT_PT_shadow_terminator",
    "CYCLES_OBJECT_PT_shading_gi_approximation",
    "CYCLES_OBJECT_PT_shading_caustics",
    "CYCLES_OBJECT_PT_lightgroup",
    "OBJECT_PT_visibility",
    "CYCLES_OBJECT_PT_motion_blur",
    "CYCLES_OBJECT_PT_visibility",
    "CYCLES_OBJECT_PT_visibility_ray_visibility",
    "CYCLES_OBJECT_PT_visibility_culling",
    "OBJECT_PT_display",
    "OBJECT_PT_lineart",
    "OBJECT_PT_animation",
    "OBJECT_PT_custom_props",
];

const MODIFIER_TAB_PANEL_IDS: [&str; 1] = ["DATA_PT_modifiers"];

const MESH_DATA_TAB_PANEL_IDS: [&str; 11] = [
    "DATA_PT_context_mesh",
    "DATA_PT_vertex_groups",
    "DATA_PT_shape_keys",
    "DATA_PT_uv_texture",
    "DATA_PT_vertex_colors",
    "DATA_PT_mesh_attributes",
    "DATA_PT_texture_space",
    "DATA_PT_remesh",
    "DATA_PT_customdata",
    "DATA_PT_mesh_animation",
    "DATA_PT_custom_props_mesh",
];

const MATERIAL_TAB_PANEL_IDS: [&str; 23] = [
    "EEVEE_MATERIAL_PT_context_material",
    "CYCLES_PT_context_material",
    "MATERIAL_PT_preview",
    "EEVEE_MATERIAL_PT_surface",
    "EEVEE_MATERIAL_PT_volume",
    "EEVEE_MATERIAL_PT_displacement",
    "EEVEE_MATERIAL_PT_thickness",
    "EEVEE_MATERIAL_PT_settings",
    "EEVEE_MATERIAL_PT_settings_surface",
    "EEVEE_MATERIAL_PT_settings_volume",
    "MATERIAL_PT_freestyle_line",
    "CYCLES_MATERIAL_PT_preview",
    "CYCLES_MATERIAL_PT_surface",
    "CYCLES_MATERIAL_PT_volume",
    "CYCLES_MATERIAL_PT_displacement",
    "CYCLES_MATERIAL_PT_settings",
    "CYCLES_MATERIAL_PT_settings_surface",
    "CYCLES_MATERIAL_PT_settings_volume",
    "MATERIAL_PT_lineart",
    "MATERIAL_PT_viewport",
    "MATERIAL_PT_animation",
    "MATERIAL_PT_custom_props",
    "MESH_PT_gltf2_mesh_variants",
];

fn every_family_table() -> Vec<PanelTables> {
    PANEL_FAMILIES.iter().map(|(_, sources)| built_panel_tables(panel_lines(sources))).collect()
}

fn shown_conditions_of<'tables>(nodes: &'tables [PanelRow], conditions: &mut Vec<&'tables str>) {
    for node in nodes {
        match node {
            PanelRow::Shown { condition, children } => {
                conditions.push(condition.source());
                shown_conditions_of(children, conditions);
            }
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children } => shown_conditions_of(children, conditions),
            _ => {}
        }
    }
}

fn panel_ids_of_tab(tab: &str) -> Vec<&'static str> {
    panels_of_tab(tab).iter().map(|panel| panel.id.as_str()).collect()
}

fn property_paths_of<'tables>(nodes: &'tables [PanelRow], paths: &mut Vec<&'tables str>) {
    for node in nodes {
        match node {
            PanelRow::Property { field: path, .. } if !path.is_empty() => paths.push(path),
            PanelRow::Row { children, .. }
            | PanelRow::Column { children, .. }
            | PanelRow::Split { children, .. }
            | PanelRow::Boxed { children }
            | PanelRow::Shown { children, .. }
            | PanelRow::Tooltip { children, .. } => property_paths_of(children, paths),
            _ => {}
        }
    }
}

#[test]
fn every_panel_line_parses() {
    let mut line_reader = PanelLineReader::new();
    let unparsed: Vec<&str> = PANEL_FAMILIES
        .iter()
        .flat_map(|(_, sources)| panel_lines(sources))
        .filter(|line| parsed_panel_line(line, &mut line_reader).is_none())
        .collect();

    assert!(unparsed.is_empty(), "unparsed panel lines: {unparsed:?}");
}

#[test]
fn every_swift_panel_and_every_recorded_menu_bar_appears() {
    let (mut panel_count, mut menu_bar_count) = (0, 0);

    for (tab, panels) in every_family_table().iter().flat_map(|tables| &tables.panels_by_tab) {
        if tab.starts_with("bar.") && tab.ends_with(".menus") {
            menu_bar_count += panels.len();
        } else {
            panel_count += panels.len();
        }
    }

    assert_eq!(panel_count, SWIFT_PANEL_COUNT);
    assert_eq!(menu_bar_count, RECORDED_MENU_BAR_COUNT);
}

#[test]
fn properties_editor_tabs_keep_the_swift_order() {
    assert_eq!(panel_ids_of_tab("render"), RENDER_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("output"), OUTPUT_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("scene"), SCENE_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("object"), OBJECT_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("modifiers"), MODIFIER_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("data.mesh"), MESH_DATA_TAB_PANEL_IDS);
    assert_eq!(panel_ids_of_tab("material"), MATERIAL_TAB_PANEL_IDS);
}

#[test]
fn panels_are_found_by_id() {
    let context = panel_of_tab("render", "RENDER_PT_context");
    let shadows = panel_of_tab("render", "RENDER_PT_eevee_sampling_shadows");

    assert!(context.is_some_and(|found| found.tab == "render" && found.hides_header && found.parent.is_none()));
    assert!(shadows.is_some_and(|found| found.closed_at_first && found.header.len() == 1));
    assert_eq!(shadows.and_then(|found| found.parent.as_deref()), Some("RENDER_PT_eevee_sampling"));
}

#[test]
fn a_panel_id_drawn_in_two_tabs_is_found_in_the_tab_asked_for() {
    for tab in ["tool.sculpt", "tool.weight_paint", "tool.sculpt"] {
        let falloff = panel_of_tab(tab, "VIEW3D_PT_tools_brush_falloff");

        assert_eq!(falloff.map(|found| found.tab.as_str()), Some(tab));
    }

    assert!(panel_of_tab("render", "VIEW3D_PT_tools_brush_falloff").is_none());
    assert!(panel_of_tab("no_such_family", "RENDER_PT_context").is_none());
}

#[test]
fn a_panel_id_repeated_in_one_tab_finds_its_first_panel() {
    for (tab, id) in
        [("header.shading", "VIEW3D_PT_shading_compositor"), ("data.curve", "DATA_PT_geometry_curve_bevel")]
    {
        let first = panels_of_tab(tab).iter().find(|listed| listed.id == id);
        let found = panel_of_tab(tab, id);

        assert!(found.zip(first).is_some_and(|(found, first)| std::ptr::eq(found, first)), "{tab} {id}");
    }
}

#[test]
fn every_property_row_resolves_or_is_listed_missing() {
    let tables = every_family_table();
    let mut missing = BTreeSet::new();

    for panels in tables.iter().flat_map(|family| family.panels_by_tab.values()) {
        for panel in panels {
            let mut paths = Vec::new();

            property_paths_of(&panel.header, &mut paths);
            property_paths_of(&panel.body, &mut paths);

            for path in paths.into_iter().filter(|path| property_definition(path).is_none()) {
                missing.insert(format!("{}\t{}\tproperty.{}", panel.tab, panel.id, path));
            }
        }
    }

    for row in &missing {
        eprintln!("missing definition: {row}");
    }

    assert_eq!(missing.len(), SWIFT_ROWS_WITHOUT_DEFINITION);
}

#[test]
fn loading_one_tabs_panels_takes_under_a_millisecond() {
    prepare_panel_tables();

    let mut slowest = (Duration::ZERO, String::new());

    for (_, sources) in PANEL_FAMILIES {
        let tabs: BTreeSet<&str> =
            panel_lines(sources).filter_map(|line| line.strip_prefix("panel\t")?.split('\t').next()).collect();
        for tab in tabs {
            let mut panels = built_tab_panels(tab);
            let mut elapsed = Duration::MAX;

            for _ in 0..3 {
                let started = Instant::now();

                panels = built_tab_panels(tab);
                elapsed = elapsed.min(started.elapsed());
            }

            assert!(!panels.is_empty(), "{tab} has no panels");

            if elapsed > slowest.0 {
                slowest = (elapsed, tab.to_owned());
            }
        }
    }

    assert!(slowest.0.as_secs_f64() < 0.001, "loading {} took {:?}", slowest.1, slowest.0);
}

#[test]
fn every_tab_loads_one_panel_per_panel_line_of_its_family() {
    let mut differing = Vec::new();

    for (_, sources) in PANEL_FAMILIES {
        let mut panel_lines_by_tab: BTreeMap<&str, usize> = BTreeMap::new();

        for tab in panel_lines(sources).filter_map(|line| line.strip_prefix("panel\t")?.split('\t').next()) {
            *panel_lines_by_tab.entry(tab).or_default() += 1;
        }

        for (tab, panel_line_count) in panel_lines_by_tab {
            let loaded = built_tab_panels(tab).len();

            if loaded != panel_line_count {
                differing.push(format!("{tab}: {loaded} loaded, {panel_line_count} panel lines"));
            }
        }
    }

    assert!(differing.is_empty(), "{differing:?}");
}

#[test]
fn item_conditions_load_as_shown_nodes() {
    let output = panel_of_tab("output", "RENDER_PT_output");
    let context = panel_of_tab("render", "RENDER_PT_context");
    let mut output_conditions = Vec::new();
    let mut context_conditions = Vec::new();

    if let Some(found) = output {
        shown_conditions_of(&found.body, &mut output_conditions);
    }
    if let Some(found) = context {
        shown_conditions_of(&found.body, &mut context_conditions);
    }

    assert_eq!(output_conditions, ["!render.is_movie_format", "!render.is_movie_format"]);
    assert_eq!(context_conditions, ["render.engine == \"CYCLES\""]);
}

#[test]
fn no_header_property_repeats_its_panel_title() {
    let repeated: Vec<String> = every_family_table()
        .iter()
        .flat_map(|tables| tables.panels_by_tab.values().flatten())
        .filter(|found| {
            found.header.iter().any(|node| matches!(node, PanelRow::Property { label, .. } if *label == found.title))
        })
        .map(|found| found.id.clone())
        .collect();

    assert!(repeated.is_empty(), "{repeated:?}");
}

#[test]
fn recorded_preset_menus_become_the_presets_icon_at_the_header_end() {
    let camera = panels_of_tab("data.camera").iter().find(|found| found.id == "DATA_PT_camera");
    let header = camera.map(|found| format!("{:?}", found.header)).unwrap_or_default();

    assert!(header.starts_with("[Separator"), "{header}");
    assert!(header.contains("Popover { panel: \"CAMERA_PT_presets\" }"), "{header}");
    assert!(header.contains("icon: Some(\"PRESET\")"), "{header}");
    assert!(!header.contains("list.bullet.rectangle"), "{header}");
}

#[test]
fn the_raytracing_preset_popover_is_icon_only_past_the_header_s_separator() {
    let raytracing = panels_of_tab("render").iter().find(|found| found.id == "RENDER_PT_eevee_raytracing");
    let header = raytracing.map(|found| format!("{:?}", found.header)).unwrap_or_default();
    let past_separator = header.split_once("Separator").map(|(_, rest)| rest.to_owned()).unwrap_or_default();

    assert!(header.contains("Use Ray-Tracing"), "{header}");
    assert!(past_separator.contains("icon: Some(\"PRESET\")"), "{header}");
    assert!(!header.contains("Raytracing Presets"), "{header}");
}

#[test]
fn the_reset_backdrop_operator_with_a_dotted_id_parses_as_a_view_operation() {
    let line = "node\tbody\t0\t\t\toperator\tnode.nw_bg_reset\tReset Backdrop\t\t#157";

    assert!(parsed_panel_line(line, &mut PanelLineReader::new()).is_some());
}

#[test]
fn the_frame_rate_preset_menu_is_one_menu_button_named_by_the_current_rate() {
    let format = panels_of_tab("output").iter().find(|found| found.id == "RENDER_PT_format");
    let body = format.map(|found| format!("{:?}", found.body)).unwrap_or_default();

    assert_eq!(body.matches("RENDER_MT_framerate_presets").count(), 1, "{body}");
    assert!(body.contains("Menu { menu: \"RENDER_MT_framerate_presets\" }, label: \"24 fps\""), "{body}");
}

#[test]
fn shape_key_settings_are_there_for_every_kind_that_has_shape_keys() {
    let settings = [
        "ShapeKey.value",
        "ShapeKey.slider_min",
        "ShapeKey.slider_max",
        "ShapeKey.vertex_group",
        "ShapeKey.relative_key",
        "ShapeKey.interpolation",
        "Key.eval_time",
    ];

    for tab in ["data.mesh", "data.curve", "data.lattice"] {
        let Some(panel) = panel_of_tab(tab, "DATA_PT_shape_keys") else { panic!("{tab} has the panel") };
        let rows = format!("{:?}", panel.body);

        for setting in settings {
            assert!(rows.contains(setting), "{tab} shows {setting}");
        }
    }
}
