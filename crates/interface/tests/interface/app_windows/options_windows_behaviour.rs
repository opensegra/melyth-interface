use melyth_interface_draw::draw_list::DrawItem;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;
use melyth_interface::app_windows::app_window::AppWindow;
use melyth_interface::app_windows::app_window_snapshot::{AppWindowSnapshot, ListedEntry};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::hit_list::{HitAction, HitTarget};
use melyth_interface::hit_path::menu_choice::MenuChoice;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;

fn app_press(id: &str) -> PressedOperation {
    PressedOperation::parsed(id).unwrap_or_else(|| panic!("{id} names no operation"))
}

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const TALL_VIEW: RegionView = RegionView { width_points: 360.0, height_points: 6000.0, scroll_y_points: 0.0 };

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

struct OpenedWindow {
    window: AppWindow,
    atlas: GlyphAtlas,
}

fn options(identifiers: &[&str]) -> Vec<ListedEntry> {
    identifiers
        .iter()
        .map(|identifier| ListedEntry {
            id: (*identifier).to_owned(),
            label: identifier.to_lowercase(),
            detail: String::new(),
            enabled: true,
            picture: 0,
        })
        .collect()
}

fn snapshot_with(values: &[(&str, ShownValue)], lists: &[(&str, &[&str])]) -> AppWindowSnapshot {
    let with_values =
        values.iter().fold(AppWindowSnapshot::default(), |built, (path, shown)| built.with_value(path, shown.clone()));

    lists.iter().fold(with_values, |built, (name, identifiers)| built.with_list(name, options(identifiers)))
}

fn open(window_id: &str, snapshot: AppWindowSnapshot) -> Result<OpenedWindow, Box<dyn std::error::Error>> {
    let atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?;
    let mut window = AppWindow::open(window_id)?;

    window.adopt(snapshot);

    Ok(OpenedWindow { window, atlas })
}

impl OpenedWindow {
    fn targets(&mut self) -> Vec<HitTarget> {
        self.window.laid_out(&TALL_VIEW, &mut self.atlas).hits.targets.clone().into_vec()
    }

    fn target(&mut self, control_id: &str) -> Option<HitTarget> {
        self.targets().into_iter().find(|target| target.control_id == control_id)
    }

    fn has(&mut self, control_id: &str) -> bool {
        self.target(control_id).is_some()
    }

    fn click(&mut self, control_id: &str) -> Result<Vec<RegionCommand>, Box<dyn std::error::Error>> {
        let target = self.target(control_id).ok_or_else(|| format!("no control {control_id}"))?;
        let point = RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + target.rect.height * 0.5 };
        let modifiers = KeyModifiers::default();
        let pressed =
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, clicks: 1 };
        let mut commands = self.window.respond(&pressed).commands;

        self.window.laid_out(&TALL_VIEW, &mut self.atlas);

        let released = RegionEvent::PointerReleased { point, button: LogicalPointerButton::Primary, modifiers };

        commands.extend(self.window.respond(&released).commands);

        Ok(commands)
    }

    fn choose(&mut self, control_id: &str, identifier: &str) -> Vec<RegionCommand> {
        self.window.laid_out(&TALL_VIEW, &mut self.atlas);

        let chosen = RegionEvent::MenuChosen {
            control_id: control_id.to_owned(),
            choice: MenuChoice::Value(identifier.to_owned()),
        };

        self.window.respond(&chosen).commands
    }

    fn open_panel(&mut self, panel_id: &str) -> TestOutcome {
        self.click(panel_id)?;

        Ok(())
    }
}

fn set_flag(path: &str, flag: bool) -> RegionCommand {
    RegionCommand::SetProperty { field: path.to_owned().into(), value: ShownValue::Flag(flag), gesture: None }
}

fn set_choice(path: &str, identifier: &str) -> RegionCommand {
    RegionCommand::SetProperty {
        field: path.to_owned().into(),
        value: ShownValue::Choice(identifier.to_owned()),
        gesture: None,
    }
}

fn flag(path: &str, shown: bool) -> (&str, ShownValue) {
    (path, ShownValue::Flag(shown))
}

fn chosen<'path>(path: &'path str, identifier: &str) -> (&'path str, ShownValue) {
    (path, ShownValue::Text(identifier.to_owned()))
}

struct WindowCase {
    id: &'static str,
    toggle: &'static str,
    choice: &'static str,
    choice_option: &'static str,
    paths: &'static [&'static str],
}

const CASES: [WindowCase; 15] = [
    WindowCase {
        id: "import.obj",
        toggle: "use_split_objects",
        choice: "mtl_name_collision_mode",
        choice_option: "REFERENCE_EXISTING",
        paths: &["global_scale", "clamp_size", "forward_axis", "up_axis", "collection_separator", "validate_meshes"],
    },
    WindowCase {
        id: "import.stl",
        toggle: "use_facet_normal",
        choice: "forward_axis",
        choice_option: "Y",
        paths: &["global_scale", "use_scene_unit", "use_mesh_validate"],
    },
    WindowCase {
        id: "import.ply",
        toggle: "merge_verts",
        choice: "import_colors",
        choice_option: "LINEAR",
        paths: &["global_scale", "use_scene_unit", "forward_axis"],
    },
    WindowCase {
        id: "export.obj",
        toggle: "export_uv",
        choice: "export_eval_mode",
        choice_option: "DAG_EVAL_RENDER",
        paths: &["export_selected_objects", "export_eval_mode", "export_smooth_groups", "export_pbr_extensions"],
    },
    WindowCase {
        id: "export.stl",
        toggle: "ascii_format",
        choice: "evaluation_mode",
        choice_option: "RENDER",
        paths: &["use_batch", "global_scale", "apply_modifiers"],
    },
    WindowCase {
        id: "export.ply",
        toggle: "export_normals",
        choice: "export_colors",
        choice_option: "LINEAR",
        paths: &["ascii_format", "export_attributes", "export_triangulated_mesh"],
    },
    WindowCase {
        id: "import.gltf",
        toggle: "merge_vertices",
        choice: "import_shading",
        choice_option: "FLAT",
        paths: &["export_import_convert_lighting_mode", "import_pack_images", "import_scene_extras"],
    },
    WindowCase {
        id: "export.gltf",
        toggle: "use_selection",
        choice: "export_format",
        choice_option: "GLTF_SEPARATE",
        paths: &["export_copyright", "will_save_settings", "export_extras", "export_lights"],
    },
    WindowCase {
        id: "import.fbx",
        toggle: "use_custom_normals",
        choice: "import_colors",
        choice_option: "LINEAR",
        paths: &["global_scale", "use_custom_props", "ignore_leaf_bones", "use_anim"],
    },
    WindowCase {
        id: "import.fbx_legacy",
        toggle: "use_image_search",
        choice: "colors_type",
        choice_option: "LINEAR",
        paths: &["decal_offset", "bake_space_transform", "use_manual_orientation", "axis_forward", "axis_up"],
    },
    WindowCase {
        id: "export.fbx",
        toggle: "use_custom_props",
        choice: "apply_scale_options",
        choice_option: "FBX_SCALE_ALL",
        paths: &["path_mode", "batch_mode", "use_selection", "axis_forward", "bake_space_transform", "bake_anim"],
    },
    WindowCase {
        id: "import.usd",
        toggle: "import_cameras",
        choice: "mtl_purpose",
        choice_option: "MTL_PURPOSE_PREVIEW",
        paths: &["prim_path_mask", "scale", "property_import_mode", "import_volumes"],
    },
    WindowCase {
        id: "export.usd",
        toggle: "export_meshes",
        choice: "export_subdivision",
        choice_option: "IGNORE",
        paths: &["root_prim_path", "convert_scene_units", "xform_op_mode", "export_hair"],
    },
    WindowCase {
        id: "export.alembic",
        toggle: "uvs",
        choice: "evaluation_mode",
        choice_option: "RENDER",
        paths: &["global_scale", "start", "end", "xsamples", "sh_open", "triangulate"],
    },
    WindowCase {
        id: "import.motion_capture",
        toggle: "use_cyclic",
        choice: "rotate_mode",
        choice_option: "XYZ",
        paths: &["target", "global_scale", "frame_start", "forward_axis", "up_axis"],
    },
];

#[test]
fn every_options_window_lays_out_its_rows_and_sets_by_serde_field() -> TestOutcome {
    for case in &CASES {
        let mut lists: Vec<(String, Vec<&str>)> =
            case.paths.iter().map(|path| (format!("options.{path}"), vec!["X", "Y"])).collect();

        lists.push((format!("options.{}", case.choice), vec!["FIRST", case.choice_option]));

        let list_refs: Vec<(&str, &[&str])> =
            lists.iter().map(|(name, identifiers)| (name.as_str(), identifiers.as_slice())).collect();
        let mut opened = open(case.id, snapshot_with(&[flag(case.toggle, false)], &list_refs))?;

        for path in case.paths {
            assert!(opened.has(path), "{} shows {path}", case.id);
        }

        assert_eq!(opened.click(case.toggle)?, vec![set_flag(case.toggle, true)], "{} toggles", case.id);
        assert_eq!(
            opened.choose(case.choice, case.choice_option),
            vec![set_choice(case.choice, case.choice_option)],
            "{} chooses",
            case.id
        );
    }

    Ok(())
}

#[test]
fn obj_smooth_group_bitflags_follow_smooth_groups() -> TestOutcome {
    let mut off = open("export.obj", snapshot_with(&[flag("export_smooth_groups", false)], &[]))?;
    let mut on = open("export.obj", snapshot_with(&[flag("export_smooth_groups", true)], &[]))?;

    assert_eq!(off.target("smooth_group_bitflags").map(|target| target.enabled), Some(false));
    assert_eq!(on.target("smooth_group_bitflags").map(|target| target.enabled), Some(true));

    Ok(())
}

#[test]
fn obj_animation_section_opens_and_its_frames_follow_the_switch() -> TestOutcome {
    let mut window = open("export.obj", snapshot_with(&[flag("export_animation", false)], &[]))?;

    assert!(!window.has("start_frame"));
    window.open_panel("obj_export.export_animation")?;
    assert_eq!(window.target("start_frame").map(|target| target.enabled), Some(false));
    assert_eq!(window.click("export_animation")?, vec![set_flag("export_animation", true)]);

    Ok(())
}

#[test]
fn gltf_import_round_trip_rows_follow_bone_direction() -> TestOutcome {
    let mut round_trip = open("import.gltf", snapshot_with(&[chosen("bone_heuristic", "ROUND_TRIP")], &[]))?;
    let mut fortune = open("import.gltf", snapshot_with(&[chosen("bone_heuristic", "FORTUNE")], &[]))?;

    assert!(round_trip.has("guess_original_bind_pose"));
    assert!(round_trip.has("bone_shape_scale_factor"));
    assert!(!fortune.has("guess_original_bind_pose"));

    Ok(())
}

#[test]
fn gltf_export_separate_format_shows_texture_rows() -> TestOutcome {
    let mut separate = open("export.gltf", snapshot_with(&[chosen("export_format", "GLTF_SEPARATE")], &[]))?;
    let mut binary = open("export.gltf", snapshot_with(&[chosen("export_format", "GLB")], &[]))?;

    assert!(separate.has("export_keep_originals"));
    assert!(separate.has("export_texture_dir"));
    assert!(!binary.has("export_keep_originals"));

    Ok(())
}

#[test]
fn gltf_export_missing_gltfpack_disables_its_rows_and_offers_install() -> TestOutcome {
    let snapshot = snapshot_with(&[], &[]).with_text("gltf.gltfpack_missing", "Needs the gltfpack driver");
    let mut window = open("export.gltf", snapshot)?;

    window.open_panel("gltf_export.gltfpack")?;
    assert_eq!(window.target("export_use_gltfpack").map(|target| target.enabled), Some(false));
    assert_eq!(
        window.click("gltf.install_gltfpack")?,
        vec![RegionCommand::RunOperator { operation: app_press("gltf.install_gltfpack") }]
    );

    Ok(())
}

#[test]
fn fbx_export_object_types_toggle_members() -> TestOutcome {
    let snapshot = snapshot_with(
        &[flag("object_types.MESH", true), flag("object_types.ARMATURE", false)],
        &[("options.object_types", &["MESH", "ARMATURE"])],
    );
    let mut window = open("export.fbx", snapshot)?;

    assert_eq!(window.click("object_types.MESH")?, vec![set_flag("object_types.MESH", false)]);
    assert_eq!(window.click("object_types.ARMATURE")?, vec![set_flag("object_types.ARMATURE", true)]);

    Ok(())
}

#[test]
fn fbx_export_limits_follow_batch_mode_and_textures_follow_copy() -> TestOutcome {
    let batching = snapshot_with(&[chosen("batch_mode", "SCENE"), chosen("path_mode", "AUTO")], &[]);
    let mut window = open("export.fbx", batching)?;

    assert_eq!(window.target("use_selection").map(|target| target.enabled), Some(false));
    assert_eq!(window.target("use_visible").map(|target| target.enabled), Some(false));
    assert_eq!(window.target("use_batch_own_dir").map(|target| target.enabled), Some(true));
    assert_eq!(window.target("embed_textures").map(|target| target.enabled), Some(false));
    window.open_panel("fbx_export.geometry")?;
    assert!(window.target("use_tspace").is_some_and(|target| target.enabled));

    Ok(())
}

#[test]
fn fbx_legacy_axes_follow_manual_orientation() -> TestOutcome {
    let mut window = open(
        "import.fbx_legacy",
        snapshot_with(&[flag("use_manual_orientation", false)], &[("options.axis_forward", &["X", "Y"])]),
    )?;

    assert!(window.targets().iter().filter(|target| target.control_id == "axis_forward").all(|target| !target.enabled));

    Ok(())
}

#[test]
fn usd_export_axes_and_custom_units_appear_when_chosen() -> TestOutcome {
    let snapshot = snapshot_with(
        &[flag("convert_orientation", true), chosen("convert_scene_units", "CUSTOM")],
        &[("options.export_global_forward_selection", &["X", "Y"])],
    );
    let mut window = open("export.usd", snapshot)?;
    let mut plain = open("export.usd", snapshot_with(&[], &[]))?;

    assert!(window.has("export_global_forward_selection"));
    assert!(window.has("meters_per_unit"));
    assert!(!plain.has("export_global_forward_selection"));
    assert!(!plain.has("meters_per_unit"));

    Ok(())
}

#[test]
fn usd_import_texture_rows_need_materials_and_copy_mode() -> TestOutcome {
    let snapshot = snapshot_with(&[flag("import_materials", true), chosen("import_textures_mode", "IMPORT_PACK")], &[]);
    let mut window = open("import.usd", snapshot)?;

    window.open_panel("usd_import.textures")?;
    assert_eq!(window.target("import_textures_mode").map(|target| target.enabled), Some(true));
    assert_eq!(window.target("import_textures_dir").map(|target| target.enabled), Some(false));

    Ok(())
}

#[test]
fn alembic_triangulate_shows_methods_and_merge_uvs_follow_uvs() -> TestOutcome {
    let snapshot = snapshot_with(&[flag("triangulate", true), flag("uvs", false)], &[]);
    let mut window = open("export.alembic", snapshot)?;
    let mut alembic_import = open("import.alembic", snapshot_with(&[], &[]))?;

    assert!(window.has("quad_method"));
    assert_eq!(window.target("packuv").map(|target| target.enabled), Some(false));
    assert!(alembic_import.has("always_add_cache_reader"));

    Ok(())
}

#[test]
fn motion_capture_export_lays_out_frames() -> TestOutcome {
    let mut window = open("export.motion_capture", snapshot_with(&[flag("sort_children_by_names", false)], &[]))?;

    assert!(window.has("frame_start") && window.has("frame_end") && window.has("root_transform_only"));
    assert_eq!(window.click("sort_children_by_names")?, vec![set_flag("sort_children_by_names", true)]);

    Ok(())
}

#[test]
fn image_export_rows_follow_the_format_choices() -> TestOutcome {
    let snapshot = snapshot_with(
        &[chosen("media_type", "image"), flag("choices.shows_quality", true), flag("choices.shows_jpeg2000", false)],
        &[("options.color_mode", &["BW", "RGB"]), ("options.color_depth", &["8"])],
    );
    let mut window = open("export.image", snapshot)?;
    let mut layered = open("export.image", snapshot_with(&[chosen("media_type", "multi_layer_image")], &[]))?;

    assert!(window.has("format") && window.has("color_mode") && window.has("quality"));
    assert!(!window.has("color_depth") && !window.has("jpeg2000_cinema"));
    assert!(!layered.has("format"));

    Ok(())
}

#[test]
fn collection_exporters_show_the_active_exporter_options_under_a_prefix() -> TestOutcome {
    let snapshot =
        snapshot_with(&[flag("panel_open.exporters.active_exporter", true), flag("exporter.export_uv", true)], &[])
            .with_list("exporters", options(&["0", "1"]))
            .with_list(
                "exporters.handlers",
                vec![
                    ListedEntry {
                        id: "IO_FH_obj".to_owned(),
                        label: "Wavefront OBJ".to_owned(),
                        detail: String::new(),
                        enabled: true,
                        picture: 0,
                    },
                    ListedEntry {
                        id: "IO_FH_x".to_owned(),
                        label: "X".to_owned(),
                        detail: "#1".to_owned(),
                        enabled: false,
                        picture: 0,
                    },
                ],
            )
            .with_text("exporters.active", "0")
            .with_text("exporter.kind", "obj")
            .with_text("exporter.title", "Wavefront OBJ");
    let mut window = open("collection_exporters", snapshot)?;

    assert!(window.has("exporter.export_uv"));
    assert!(window.has("exporter_file.filepath"));
    assert!(window.has("exporters.name.1"));
    assert_eq!(window.click("exporter.export_uv")?, vec![set_flag("exporter.export_uv", false)]);
    assert_eq!(
        window.click("exporters.export")?,
        vec![RegionCommand::RunOperator { operation: app_press("exporters.export") }]
    );
    assert_eq!(
        window.click("exporters.active_exporter")?,
        vec![set_flag("panel_open.exporters.active_exporter", false)]
    );
    window.open_panel("exporters.add")?;
    assert_eq!(window.target("exporters.add.IO_FH_x").map(|target| target.enabled), Some(false));
    assert!(matches!(
        window.target("exporters.add.IO_FH_obj").map(|target| target.action),
        Some(HitAction::RunOperator { .. })
    ));

    Ok(())
}

impl OpenedWindow {
    fn hover_tooltip(&mut self, control_id: &str) -> Result<Option<String>, Box<dyn std::error::Error>> {
        let target = self.target(control_id).ok_or_else(|| format!("no control {control_id}"))?;
        let point = RegionPoint { x: target.rect.x + 4.0, y: target.rect.y + target.rect.height * 0.5 };

        Ok(self.window.respond(&RegionEvent::PointerMoved { point, modifiers: KeyModifiers::default() }).tooltip)
    }

    fn text_left_of(&mut self, control_id: &str) -> Result<Vec<String>, Box<dyn std::error::Error>> {
        let target = self.target(control_id).ok_or_else(|| format!("no control {control_id}"))?;
        let laid = self.window.laid_out(&TALL_VIEW, &mut self.atlas);

        Ok(laid
            .draw
            .items
            .iter()
            .filter_map(|draw_item| match draw_item {
                DrawItem::Text(run)
                    if run.baseline_origin.x < target.rect.x
                        && run.baseline_origin.y > target.rect.y
                        && run.baseline_origin.y <= target.rect.y + target.rect.height =>
                {
                    Some(run.text.clone())
                }
                _ => None,
            })
            .collect())
    }
}

#[test]
fn headings_sit_left_of_their_first_toggle_only() -> TestOutcome {
    let mut obj_export = open("export.obj", AppWindowSnapshot::default())?;
    let mut stl = open("export.stl", AppWindowSnapshot::default())?;
    let mut usd = open("import.usd", AppWindowSnapshot::default())?;

    assert_eq!(obj_export.text_left_of("export_selected_objects")?, vec!["Include".to_owned()]);
    assert_eq!(stl.text_left_of("ascii_format")?, vec!["Format".to_owned()]);
    assert!(stl.text_left_of("use_batch")?.is_empty());
    assert_eq!(usd.text_left_of("import_visible_only")?, vec!["Include".to_owned()]);

    let toggle = obj_export.target("export_selected_objects").ok_or("no toggle")?;
    let scale = obj_export.target("global_scale").ok_or("no scale")?;

    assert!((toggle.rect.x - scale.rect.x).abs() < 1.0, "the headed toggle lines up with the value column");

    Ok(())
}

#[test]
fn gltf_export_lists_come_from_the_setting_enums() -> TestOutcome {
    let mut window = open("export.gltf", AppWindowSnapshot::default())?;

    let format = window.target("export_format").ok_or("no format")?;
    let HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } = format.action else {
        return Err("format is not a choice".into());
    };

    let identifiers: Vec<&str> = options.iter().map(|option| option.identifier.as_str()).collect();

    assert_eq!(identifiers, vec!["GLB", "GLTF_SEPARATE"]);
    assert_eq!(options[0].label, "glTF Binary (.glb)");
    assert_eq!(window.choose("export_format", "GLTF_SEPARATE"), vec![set_choice("export_format", "GLTF_SEPARATE")]);

    Ok(())
}

#[test]
fn image_export_codec_lists_come_from_the_setting_enums() -> TestOutcome {
    let mut window = open(
        "export.image",
        snapshot_with(&[chosen("media_type", "image"), flag("choices.shows_tiff_codec", true)], &[]),
    )?;

    let media = window.target("media_type").ok_or("no media type")?;
    let tiff = window.target("tiff_codec").ok_or("no tiff codec")?;

    for (target, expected) in
        [(media, vec!["Image", "Multi-Layer EXR"]), (tiff, vec!["None", "Deflate", "LZW", "Pack Bits"])]
    {
        let HitAction::SetProperty { control: PropertyControl::Choice { options, .. }, .. } = target.action else {
            return Err("not a choice".into());
        };

        assert_eq!(options.iter().map(|option| option.label.as_str()).collect::<Vec<_>>(), expected);
    }

    Ok(())
}

#[test]
fn collection_exporter_buttons_show_their_tooltips() -> TestOutcome {
    let snapshot =
        AppWindowSnapshot::default().with_list("exporters", options(&["0"])).with_text("exporters.active", "0");
    let mut window = open("collection_exporters", snapshot)?;

    assert_eq!(window.hover_tooltip("exporters.move_up")?.as_deref(), Some("Move Exporter"));
    assert_eq!(window.hover_tooltip("exporters.remove")?.as_deref(), Some("Remove Exporter"));

    Ok(())
}
