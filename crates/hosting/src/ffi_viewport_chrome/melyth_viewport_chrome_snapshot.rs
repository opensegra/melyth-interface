use crate::ffi_host::view_local_collections::hidden_here_of;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::view_state::active_tool_state::ActiveToolState;
use melyth_interface::viewport_chrome::melyth_viewport_guides_glue::apply_quad_centre;
use melyth_interface::viewport_chrome::melyth_viewport_operation_glue::insert_operation_specials;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::{
    LOCAL_CAMERA_FIELD, active_mesh_name, viewport_chrome_pictures,
};
use melyth_interface::viewport_chrome::melyth_viewport_sidebar_glue::apply_view_extra_setting;
use melyth_interface::viewport_chrome::suggested_steps::SuggestedSteps;
use melyth_interface::viewport_chrome::viewport_setting_press::mode_switch_plan;
use std::collections::{HashMap, HashSet};

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::viewport_chrome::chrome_command::ChromeCommand;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_readings::{chrome_mode_of, chrome_object_kind_of};

use crate::ffi_host::melyth_engine::{MelythEngine, release_unshown_wire_edges};
use crate::ffi_viewport_chrome::melyth_viewport_chrome_snapshot::melyth_viewport_panels_glue::{
    apply_chrome_action, apply_median_setting, apply_weight_setting, insert_table_layouts,
};
use crate::interface_region_content::property_apply::apply_property;
use melyth_actions::render_gpu_core_shading_pipelines::ShadingKind;
use melyth_engine_session::object_type_filter::ViewObjectType;
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::apply_area_setting;
use melyth_interface::viewport_chrome::setting_path::{
    CUSTOM_PROPERTY_PREFIX, DEGREES_SUFFIX, HEADER_SETTING_PREFIX, MEDIAN_SETTING_PREFIX, OPERATION_SETTING_PREFIX,
    SettingChange, SettingOwner, TOOL_SETTING_PREFIX, VIEW_SETTING_PREFIX, WEIGHT_SETTING_PREFIX,
};
use melyth_interface::viewport_chrome::sidebar_panels::CURSOR_LOCATION_PATH;
use melyth_interface::viewport_chrome::viewport_chrome_region::ViewportChromeRegion;
use melyth_interface::viewport_chrome::viewport_chrome_snapshot::{ViewportChromeSnapshot, shading_preview_field};
use melyth_interface::viewport_chrome::viewport_panels_snapshot::{
    ConstraintLineFacts, ObjectTypeFacts, PanelLabelAnchor, ViewportPanelsSnapshot,
};
use melyth_interface::viewport_chrome::viewport_poll_reads::{VIEWPORT_DEBUG_READ, viewport_poll_reads};
use melyth_interface::viewport_chrome::viewport_setting_press::{operation_setting_plan, tool_setting_plan};

use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::StudioLightPicture;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_automasking_values;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_median;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_mesh_analysis_values;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_render_passes;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_studio_lights;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_tool_extras;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::insert_vertex_weights;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::statistic_rows_of;
use melyth_interface::viewport_chrome::melyth_viewport_panels_glue::timing_rows_of;
use melyth_interface::viewport_chrome::melyth_viewport_typed_commands::typed_chrome_action;

use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::region::annotation_rows::{AnnotationSubject, annotation_poll_reads};
use melyth_interface::region::properties_press::template_operator_request;
use melyth_interface_draw::point_rect::RegionPoint;

use melyth_action_values::assets::library::data::block_key::{DataBlockKey, DataBlockKind};
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::grease_pencil::onion_skinning::OnionSkinningSettings;
use melyth_interface::screen::node_tool_menu::offers_node_tools;
use melyth_interface::viewport_chrome::melyth_header_menus::node_tools_menu;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::insert_tool_values;
use melyth_interface::viewport_chrome::melyth_viewport_chrome_snapshot::{
    LABEL_OFFSET_PIXELS, apply_view_struct_setting, chrome_shading_of, insert_active_object, insert_engine_value,
    insert_view_values, labels_of, last_operation_facts, motion_paths_of, object_line_of, radians_of, shading_kind_of,
    solid_lighting_identifier, view_title_of,
};
use melyth_interface_draw::draw_list::LineSegment;

pub mod melyth_viewport_guides_glue;

pub mod melyth_viewport_header_popups_glue;

pub mod melyth_viewport_operation_glue;

pub mod melyth_viewport_panels_glue;

pub mod melyth_viewport_sidebar_glue;

pub mod melyth_viewport_sidebar_tables_glue;

pub mod melyth_viewport_suggestions_glue;

pub mod melyth_viewport_tool_header_glue;

pub fn viewport_chrome_snapshot(engine: &dyn SnapshotReads) -> ViewportChromeSnapshot {
    let mut snapshot = ViewportChromeSnapshot::of_mode(chrome_mode_of(engine), chrome_object_kind_of(engine));

    snapshot.adopt_tool_facts(engine.tool_mode_facts());
    snapshot.view_info_lines = vec![object_line_of(engine)];
    snapshot.header_menus.extend(offers_node_tools(engine).then(node_tools_menu));

    snapshot
}

#[derive(Clone, Debug)]
pub struct ChromeViewRead {
    pub view_fields: ViewportChromeSnapshot,
    pub view_values: HashMap<String, ShownValue>,
    pub info_title: String,
    pub grid_unit: Option<String>,
    pub shows_info_text: bool,
    pub shows_statistics: bool,
    pub shows_navigation: bool,
    pub median_global: bool,
    pub matcap_flipped: bool,
    pub previewed_field: Option<&'static str>,
    pub local_camera: Option<u64>,
    pub hidden_here: Option<HashSet<u64>>,
    pub active_tool: ActiveToolState,
    pub active_tool_name: Option<String>,
    pub owns_last_operation: bool,
    pub next_steps: SuggestedSteps,
}

pub fn chrome_view_read(
    melyth: &mut MelythEngine,
    view: u32,
    active_tool_name: Option<String>,
    owns_last_operation: bool,
) -> Option<ChromeViewRead> {
    let mut panels = overlay_panels_of(melyth, view)?;
    let next_steps = melyth_viewport_suggestions_glue::next_steps_of(melyth);
    let shown = melyth.views.get(&view)?;
    let snapshot = melyth.engine.published_snapshot();
    let lock_name = shown
        .lock_settings()
        .0
        .and_then(|part| snapshot.data_block_name(DataBlockKey { kind: DataBlockKind::Object, id: part.0 }));
    let mut view_values = HashMap::new();

    insert_view_values(&mut view_values, shown, lock_name);
    view_values.insert("view.overlays.show_stats".to_owned(), ShownValue::Flag(shown.shows_statistics));
    view_values.insert(
        VIEWPORT_DEBUG_READ.to_owned(),
        ShownValue::Flag(melyth.engine.session().viewport_preferences().use_viewport_debug),
    );
    melyth_viewport_sidebar_glue::insert_sidebar_view_facts(&mut panels, shown);
    view_values.extend(std::mem::take(&mut panels.values));

    panels.has_camera_frame = shown.is_through_camera();
    panels.object_types = shown
        .object_types()
        .rows()
        .into_iter()
        .map(|row| ObjectTypeFacts {
            index: usize::try_from(row.index).unwrap_or_default(),
            reference_name: usize::try_from(row.index)
                .ok()
                .and_then(|index| ViewObjectType::ALL.get(index))
                .map_or_else(String::new, |kind| kind.reference_name().to_owned()),
            title: row.title,
            type_icon: row.type_icon,
            arrives: row.arrives,
            shown: row.is_shown,
            selectable: row.is_selectable,
        })
        .collect();
    panels.object_types_icon = shown.object_types().header_icon().to_owned();

    let overlays = shown.scene_options.overlays;
    let shading = chrome_shading_of(shown.chosen_shading.kind);
    let view_fields = ViewportChromeSnapshot {
        shading,
        xray_shown: shown.chosen_shading.xray_flag_now(),
        overlays_shown: overlays.shown,
        orthographic: shown.camera.orthographic,
        through_camera: shown.is_through_camera(),
        camera_locked: shown.moves_camera_object(),
        panels,
        ..ViewportChromeSnapshot::default()
    };

    Some(ChromeViewRead {
        view_fields,
        view_values,
        info_title: view_title_of(shown),
        grid_unit: shown.grid_unit_name(melyth.engine.session()),
        shows_info_text: overlays.shown && overlays.text,
        shows_statistics: shown.shows_statistics && overlays.shown,
        shows_navigation: melyth_viewport_guides_glue::shows_navigation_controls(melyth, view),
        median_global: shown.median_global,
        matcap_flipped: shown.chosen_shading.matcap_flipped,
        previewed_field: shading_preview_field(
            shading,
            Some(solid_lighting_identifier(shown.chosen_shading.light)),
            shown.chosen_shading.use_scene_world,
        ),
        local_camera: shown.local_camera_settings.camera_id,
        hidden_here: hidden_here_of(shown),
        active_tool: melyth.active_tool.clone(),
        active_tool_name,
        owns_last_operation,
        next_steps,
    })
}

pub fn built_viewport_chrome(engine: &dyn SnapshotReads, read: &ChromeViewRead) -> ViewportChromeSnapshot {
    let mut snapshot = viewport_chrome_snapshot(engine);
    let seen = &read.view_fields;

    snapshot.shading = seen.shading;
    snapshot.xray_shown = seen.xray_shown;
    snapshot.overlays_shown = seen.overlays_shown;
    snapshot.orthographic = seen.orthographic;
    snapshot.through_camera = seen.through_camera;
    snapshot.camera_locked = seen.camera_locked;
    snapshot.view_info_lines.insert(0, read.info_title.clone());
    snapshot.view_info_lines.extend(read.grid_unit.clone());
    if !read.shows_info_text {
        snapshot.view_info_lines.clear();
    }

    snapshot.panels = built_panels(engine, read);
    snapshot.navigation_shown &= read.shows_navigation;
    if read.shows_statistics {
        snapshot.panels.statistic_rows = statistic_rows_of(engine, &snapshot);
    }

    let mode = snapshot.mode;

    snapshot.next_steps = read.next_steps.clone();
    snapshot.active_tool = read.active_tool_name.clone();

    let active_tool = snapshot.active_tool_entry().map(|entry| (entry.title.clone(), entry.icon.clone()));
    let render_engine = engine.scene_facts().map(|scene| scene.render_engine).unwrap_or_default();
    insert_mesh_analysis_values(&mut snapshot.panels, engine);

    let mut poll_reads = viewport_poll_reads(&snapshot, render_engine);

    poll_reads.extend(annotation_poll_reads(engine, Some(AnnotationSubject::Scene)));

    snapshot.panels.values.extend(poll_reads.iter().map(|(path, shown)| ((*path).to_owned(), shown.clone())));
    insert_table_layouts(&mut snapshot.panels, engine, mode, active_tool, &poll_reads);
    melyth_viewport_header_popups_glue::insert_header_layouts(&mut snapshot.panels, engine, mode);
    melyth_viewport_sidebar_tables_glue::insert_sidebar_layouts(&mut snapshot.panels, engine, &poll_reads);
    melyth_viewport_tool_header_glue::insert_tool_header(&mut snapshot, engine, &read.active_tool);
    if mode == ChromeMode::Sculpt {
        insert_automasking_values(&mut snapshot.panels, engine);
    }

    if !read.owns_last_operation {
        snapshot.panels.last_operation = None;
    }

    snapshot
}

pub fn viewport_chrome_snapshot_in_view(melyth: &mut MelythEngine, view: u32) -> Option<ViewportChromeSnapshot> {
    let read = chrome_view_read(melyth, view, None, true)?;

    Some(built_viewport_chrome(&*melyth.engine.published_snapshot(), &read))
}

fn apply_mode(melyth: &mut MelythEngine, target: ChromeMode) -> bool {
    let plan = mode_switch_plan(&*melyth.engine.published_snapshot(), target);

    melyth.engine.perform_press_plan(plan) && chrome_mode_of(&*melyth.engine.published_snapshot()) == target
}

pub fn applied_pressed_in_chrome(melyth: &mut MelythEngine, view: Option<u32>, operation: &PressedOperation) -> bool {
    let command = match operation {
        PressedOperation::Chrome(command) => command.clone(),
        PressedOperation::Setting(change) => ChromeCommand::ChangeSetting { change: change.clone() },
        PressedOperation::AreaDrag(drag) => {
            ChromeCommand::EditProfile { drag: drag.clone(), adjusts_last_operation: false }
        }
        PressedOperation::ListRow(row) => return melyth_viewport_panels_glue::applied_list_row(melyth, row),
        PressedOperation::RampStop { ramp, edit } => {
            return melyth_viewport_tool_header_glue::apply_ramp_stop(melyth, ramp, *edit);
        }
        PressedOperation::Template { .. } => {
            let asked = template_operator_request(&*melyth.engine.published_snapshot(), operation);

            return asked.is_some_and(|action| apply_chrome_action(melyth, action));
        }
        _ => return false,
    };

    match view {
        Some(view) => applied_chrome_command_in_view(melyth, view, command),
        None => applied_chrome_command(melyth, command),
    }
}

pub fn applied_chrome_command(melyth: &mut MelythEngine, command: ChromeCommand) -> bool {
    if let Some(action) = typed_chrome_action(&command) {
        return apply_chrome_action(melyth, action);
    }

    match command {
        ChromeCommand::SetMode { mode } => apply_mode(melyth, mode),
        ChromeCommand::ChangeSetting { change } => apply_setting_change(melyth, None, &change),
        ChromeCommand::FlipSetting { path } => flipped_setting(melyth, &path),
        ChromeCommand::ApplyHeldAction { index } => {
            melyth_viewport_suggestions_glue::applied_suggested_step(melyth, index)
        }
        ChromeCommand::EditProfile { drag, adjusts_last_operation } => {
            melyth_viewport_tool_header_glue::apply_area_drag(melyth, &drag, adjusts_last_operation)
        }
        _ => false,
    }
}

pub fn applied_chrome_command_in_view(melyth: &mut MelythEngine, view: u32, command: ChromeCommand) -> bool {
    if let ChromeCommand::SetMode { mode } = &command {
        return apply_mode(melyth, *mode);
    }
    if let ChromeCommand::EditProfile { drag, adjusts_last_operation } = &command {
        return melyth_viewport_tool_header_glue::apply_area_drag(melyth, drag, *adjusts_last_operation);
    }
    if let ChromeCommand::ChangeSetting { change } = &command {
        return apply_setting_change(melyth, Some(view), change);
    }
    if let ChromeCommand::FlipSetting { path } = &command {
        return flipped_setting(melyth, path);
    }
    if let Some(action) = typed_chrome_action(&command) {
        return apply_chrome_action(melyth, action);
    }
    if let ChromeCommand::ApplyHeldAction { index } = command {
        return melyth_viewport_suggestions_glue::applied_suggested_step(melyth, index);
    }
    if let ChromeCommand::OrbitView { phase, x_points, y_points } = command {
        let point = RegionPoint { x: x_points, y: y_points };

        return melyth_viewport_guides_glue::apply_orbit(melyth, view, phase, point);
    }
    if let ChromeCommand::DragNavigation { navigation, phase, x_points, y_points } = command {
        let point = RegionPoint { x: x_points, y: y_points };

        return melyth_viewport_guides_glue::apply_navigation_drag(melyth, view, navigation, phase, point);
    }
    if let ChromeCommand::LookAlong { axis_index, positive } = command {
        return melyth_viewport_guides_glue::apply_look_along(melyth, view, axis_index, positive);
    }
    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    let applied = match command {
        ChromeCommand::SetShading { shading } => {
            let mut chosen = shown.chosen_shading.clone();

            chosen.kind = shading_kind_of(shading);
            shown.set_shading(chosen);

            true
        }
        ChromeCommand::ToggleXray => {
            let mut chosen = shown.chosen_shading.clone();

            if chosen.kind == ShadingKind::Wireframe {
                chosen.show_xray_wireframe = !chosen.show_xray_wireframe;
            } else {
                chosen.show_xray = !chosen.show_xray;
            }

            shown.set_shading(chosen);

            true
        }
        ChromeCommand::ToggleOverlays => {
            let mut overlays = shown.scene_options.overlays;

            overlays.shown = !overlays.shown;
            shown.set_overlays(overlays);

            true
        }
        ChromeCommand::ToggleGreasePencilEditLines => {
            let mut overlays = shown.scene_options.overlays;

            overlays.grease_pencil_edit_lines = !overlays.grease_pencil_edit_lines;
            shown.set_overlays(overlays);

            true
        }
        ChromeCommand::ToggleGreasePencilMultieditLines => {
            let mut overlays = shown.scene_options.overlays;

            overlays.grease_pencil_multiedit_line_only = !overlays.grease_pencil_multiedit_line_only;
            shown.set_overlays(overlays);

            true
        }
        other => return applied_chrome_command(melyth, other),
    };

    release_unshown_wire_edges(melyth);

    applied
}

fn overlay_panels_of(melyth: &mut MelythEngine, view: u32) -> Option<ViewportPanelsSnapshot> {
    let mut panels = ViewportPanelsSnapshot::default();
    let snapshot = melyth.engine.published_snapshot();
    let auto_keying = snapshot.tool_settings().keyframing.auto_keying;
    let in_edit_mode = !snapshot.edited_parts().is_empty();
    let MelythEngine { engine, views, .. } = melyth;
    let shown = views.get_mut(&view)?;
    let pixels_per_point = shown.pixels_per_point.max(1.0);
    let overlays = shown.scene_options.overlays;

    if overlays.shown && overlays.performance {
        panels.timing_rows = timing_rows_of(shown);
    }

    panels.transform_readout = shown.transform_status(engine.session());
    panels.auto_keying_warning = shown.scene_options.transforming && auto_keying;
    panels.constraint_lines = shown
        .transform_constraint_lines(engine.session())
        .unwrap_or_default()
        .into_iter()
        .map(|line| ConstraintLineFacts {
            from: (line.from_pixel[0] / pixels_per_point, line.from_pixel[1] / pixels_per_point),
            to: (line.to_pixel[0] / pixels_per_point, line.to_pixel[1] / pixels_per_point),
            colour: Rgba::new(line.color[0], line.color[1], line.color[2], 1.0),
            dashed: line.dashed,
        })
        .collect();

    let mut labels =
        labels_of(&shown.object_names(engine.session()), pixels_per_point, LABEL_OFFSET_PIXELS, PanelLabelAnchor::Left);

    if in_edit_mode {
        labels.extend(labels_of(
            &shown.mesh_measurements(engine.session(), false),
            pixels_per_point,
            0.0,
            PanelLabelAnchor::BottomLeft,
        ));
    }

    labels.extend(labels_of(&shown.viewer_texts(engine.session()), pixels_per_point, 0.0, PanelLabelAnchor::Centre));
    panels.labels = labels;
    if let Some(overlay) = engine.shown_ghost_overlay().filter(|overlay| {
        overlays.shows_motion_paths()
            && shown.local_view.as_ref().is_none_or(|local| local.shown().contains(&overlay.part))
    }) {
        let projection = shown.view_projection();
        let projected = |position| {
            projection
                .screen_point_of(position)
                .map(|pixel| RegionPoint { x: pixel.x / pixels_per_point, y: pixel.y / pixels_per_point })
        };

        let part_opacity = ghost_opacity_of(snapshot.onion_skinning(overlay.part));

        panels.ghost_lines = overlay
            .strokes
            .iter()
            .filter_map(|stroke| {
                Some(LineSegment {
                    from: projected(stroke.endpoints[0])?,
                    to: projected(stroke.endpoints[1])?,
                    width_points: 1.0,
                    colour: ghost_line_colour(stroke.earlier, stroke.relative_opacity, part_opacity),
                })
            })
            .collect();
    }

    panels.motion_paths = motion_paths_of(&shown.motion_paths(engine.session()), pixels_per_point);
    panels.guides = melyth_viewport_guides_glue::guides_of(melyth, view);

    Some(panels)
}

fn built_panels(engine: &dyn SnapshotReads, read: &ChromeViewRead) -> ViewportPanelsSnapshot {
    let mut panels = read.view_fields.panels.clone();
    let tool_settings = engine.tool_settings();

    insert_tool_values(&mut panels.values, tool_settings);
    insert_tool_extras(&mut panels, engine);
    insert_render_passes(&mut panels, engine);
    insert_studio_lights(&mut panels, engine, read.matcap_flipped, read.previewed_field);
    panels.values.extend(read.view_values.iter().map(|(path, shown)| (path.clone(), shown.clone())));
    panels.custom_orientations = tool_settings.custom_orientations.iter().map(|custom| custom.name.clone()).collect();
    panels.objects = engine.data_block_rows(DataBlockKind::Object).into_iter().map(|part| part.name).collect();
    panels.in_edit_mode = !engine.edited_parts().is_empty();

    let in_edit_mode = panels.in_edit_mode;

    panels.last_operation = last_operation_facts(engine, &mut panels.values);
    insert_operation_specials(&mut panels, engine);
    insert_engine_value(&mut panels.values, engine, CURSOR_LOCATION_PATH.to_owned());
    insert_engine_value(&mut panels.values, engine, format!("scene.cursor.rotation_euler{DEGREES_SUFFIX}"));
    insert_active_object(&mut panels, engine);
    if in_edit_mode {
        insert_median(&mut panels, engine, read.median_global);
        insert_vertex_weights(&mut panels, engine);
    }

    melyth_viewport_sidebar_glue::insert_sidebar_facts(
        &mut panels,
        engine,
        read.local_camera,
        read.hidden_here.as_ref(),
        read.median_global,
    );

    panels
}

fn apply_tool_setting(melyth: &mut MelythEngine, field: &str, shown: &ShownValue) -> bool {
    let plan = tool_setting_plan(&*melyth.engine.published_snapshot(), field, shown);

    melyth.engine.perform_press_plan(plan)
}

fn apply_operation_setting(melyth: &mut MelythEngine, key: &str, shown: &ShownValue) -> bool {
    let plan = operation_setting_plan(&*melyth.engine.published_snapshot(), key, shown);

    melyth.engine.perform_press_plan(plan)
}

fn apply_view_setting(melyth: &mut MelythEngine, view: u32, field: &str, shown_value: &ShownValue) -> bool {
    if let Some(engine_path) = field.strip_prefix("engine_text.") {
        let ShownValue::Choice(text) = shown_value else { return false };

        let path = match engine_path {
            "stencil_uv_layer" => match active_mesh_name(&*melyth.engine.published_snapshot()) {
                Some(mesh) => format!("meshes[\"{mesh}\"].uv_layer_stencil"),
                None => return false,
            },
            other => other.to_owned(),
        };

        return apply_property(melyth, &path, &ShownValue::Text(text.clone()), None);
    }
    if let Some(applied) = melyth_viewport_sidebar_glue::apply_collection_setting(melyth, view, field, shown_value) {
        if let Some(shown) = melyth.views.get_mut(&view) {
            shown.note_settings_changed();
        }

        release_unshown_wire_edges(melyth);

        return applied;
    }

    let lock_target = match (field, shown_value) {
        ("lock_object", ShownValue::Choice(name)) => {
            Some(melyth.engine.published_snapshot().data_block_id(DataBlockKind::Object, name).map(PartId))
        }
        _ => None,
    };
    let camera_target = match (field, shown_value) {
        (LOCAL_CAMERA_FIELD, ShownValue::Choice(name)) => {
            melyth.engine.published_snapshot().data_block_id(DataBlockKind::Object, name)
        }
        _ => None,
    };
    let Some(shown) = melyth.views.get_mut(&view) else { return false };

    let flags_before = shown.quad_view.region_flags();
    let number = match shown_value {
        ShownValue::Real(real) => Some(*real as f32),
        ShownValue::Whole(whole) => Some(*whole as f32),
        _ => None,
    };
    let (lock_object, lock_cursor, lock_rotation) = shown.lock_settings();

    let applied = match (field, number, shown_value) {
        ("lens", Some(mm), _) if mm > 0.0 => {
            shown.camera.set_focal_length(mm);
            true
        }
        ("clip_start", Some(start), _) if start > 0.0 => {
            shown.camera.clip_start = start;
            shown.camera.clip_end = shown.camera.clip_end.max(start + 0.001);

            true
        }
        ("clip_end", Some(end), _) if end > 0.0 => {
            shown.camera.clip_end = end;
            shown.camera.clip_start = shown.camera.clip_start.min(end - 0.001).max(f32::EPSILON);

            true
        }
        ("lock_object", _, _) => {
            shown.set_lock(lock_target.flatten(), lock_cursor, lock_rotation);
            true
        }
        ("lock_cursor", _, ShownValue::Flag(flag)) => {
            shown.set_lock(lock_object, *flag, lock_rotation);
            true
        }
        ("overlays.show_stats", _, ShownValue::Flag(flag)) => {
            shown.shows_statistics = *flag;
            true
        }
        ("median_global", _, ShownValue::Choice(choice)) => {
            shown.median_global = choice == "global";
            true
        }
        ("lock_rotation", _, ShownValue::Flag(flag)) => {
            shown.set_lock(lock_object, lock_cursor, *flag);
            true
        }
        ("quad_view.centre", _, _) => apply_quad_centre(shown, shown_value),
        _ if apply_view_extra_setting(shown, field, shown_value).is_some() => true,
        _ => apply_area_setting(shown, field, shown_value, camera_target)
            .unwrap_or_else(|| apply_view_struct_setting(shown, field, shown_value)),
    };

    if applied {
        shown.note_settings_changed();
    }

    crate::ffi_host::quad_view_sync::settle_quad_change(melyth, view, flags_before);
    release_unshown_wire_edges(melyth);

    applied
}

fn flipped_setting(melyth: &mut MelythEngine, path: &str) -> bool {
    let Some(field) = path.strip_prefix(TOOL_SETTING_PREFIX) else { return false };
    let Some(ShownValue::Flag(held)) = melyth.engine.published_snapshot().tool_settings().field(field) else {
        return false;
    };

    apply_tool_setting(melyth, field, &ShownValue::Flag(!held))
}

fn apply_setting_change(melyth: &mut MelythEngine, view: Option<u32>, change: &SettingChange) -> bool {
    let path = change.path.as_str();

    match change.owner() {
        SettingOwner::View => match (view, path.strip_prefix(VIEW_SETTING_PREFIX)) {
            (Some(view), Some(field)) => apply_view_setting(melyth, view, field, &change.value),
            _ => false,
        },
        SettingOwner::Tool => {
            path.strip_prefix(TOOL_SETTING_PREFIX).is_some_and(|field| apply_tool_setting(melyth, field, &change.value))
        }
        SettingOwner::Operation => path.strip_prefix(OPERATION_SETTING_PREFIX).is_some_and(|key| {
            melyth_viewport_operation_glue::apply_special_operation_setting(melyth, view, key, &change.value)
                .unwrap_or_else(|| apply_operation_setting(melyth, key, &change.value))
        }),
        SettingOwner::Median => {
            let global = view.and_then(|view| melyth.views.get(&view)).is_some_and(|shown| shown.median_global);

            match path.strip_prefix(MEDIAN_SETTING_PREFIX) {
                Some(field) => match field.strip_prefix("point.") {
                    Some(point_field) => melyth_viewport_sidebar_glue::apply_point_median_setting(
                        melyth,
                        point_field,
                        &change.value,
                        change.gesture,
                        global,
                    ),
                    None => apply_median_setting(melyth, field, &change.value, change.gesture, global),
                },
                None => false,
            }
        }
        SettingOwner::Header => path
            .strip_prefix(HEADER_SETTING_PREFIX)
            .is_some_and(|key| melyth_viewport_tool_header_glue::apply_tool_header_setting(melyth, key, &change.value)),
        SettingOwner::Custom => path.strip_prefix(CUSTOM_PROPERTY_PREFIX).is_some_and(|name| {
            melyth_viewport_sidebar_glue::apply_custom_setting(melyth, name, &change.value, change.gesture)
        }),
        SettingOwner::Weight => path
            .strip_prefix(WEIGHT_SETTING_PREFIX)
            .is_some_and(|group| apply_weight_setting(melyth, group, &change.value, change.gesture)),
        SettingOwner::EngineInDegrees => path
            .strip_suffix(DEGREES_SUFFIX)
            .is_some_and(|engine_path| apply_property(melyth, engine_path, &radians_of(&change.value), change.gesture)),
        SettingOwner::Engine => apply_property(melyth, path, &change.value, change.gesture),
    }
}

fn ghost_opacity_of(settings: Option<&OnionSkinningSettings>) -> f32 {
    settings.map_or_else(|| OnionSkinningSettings::default().opacity, |held| held.opacity).clamp(0.0, 1.0)
}

fn ghost_line_colour(earlier: bool, falloff: f32, part_opacity: f32) -> Rgba {
    let alpha = falloff * part_opacity;

    if earlier { Rgba::new(0.24, 0.65, 1.0, alpha) } else { Rgba::new(1.0, 0.46, 0.20, alpha) }
}

pub fn refresh_viewport_chrome_overlays(melyth: &mut MelythEngine, view: u32, region: &mut ViewportChromeRegion) {
    let Some(fresh) = overlay_panels_of(melyth, view) else { return };

    let current = region.snapshot();
    let unchanged = current.panels.labels == fresh.labels
        && current.panels.ghost_lines == fresh.ghost_lines
        && current.panels.motion_paths == fresh.motion_paths
        && current.panels.constraint_lines == fresh.constraint_lines
        && current.panels.transform_readout == fresh.transform_readout
        && current.panels.auto_keying_warning == fresh.auto_keying_warning
        && current.panels.timing_rows == fresh.timing_rows
        && current.panels.guides == fresh.guides;
    if unchanged {
        return;
    }

    let mut updated = current.clone();

    updated.panels.labels = fresh.labels;
    updated.panels.ghost_lines = fresh.ghost_lines;
    updated.panels.motion_paths = fresh.motion_paths;
    updated.panels.constraint_lines = fresh.constraint_lines;
    updated.panels.transform_readout = fresh.transform_readout;
    updated.panels.auto_keying_warning = fresh.auto_keying_warning;
    updated.panels.timing_rows = fresh.timing_rows;
    updated.panels.guides = fresh.guides;
    region.adopt(updated);
}

pub fn region_chrome_pictures(region: &ViewportChromeRegion) -> Vec<StudioLightPicture> {
    viewport_chrome_pictures(region.snapshot())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ghost_fades_by_its_distance_and_by_the_part_onion_opacity() {
        let faint = OnionSkinningSettings { opacity: 0.2, ..OnionSkinningSettings::default() };

        assert_eq!(ghost_opacity_of(None), OnionSkinningSettings::default().opacity);
        assert_eq!(ghost_opacity_of(Some(&faint)), 0.2);
        assert_eq!(ghost_line_colour(true, 0.5, 0.2).alpha, 0.1);
        assert_eq!(ghost_line_colour(false, 1.0, ghost_opacity_of(None)).alpha, 0.5);
        assert_ne!(ghost_line_colour(true, 1.0, 1.0), ghost_line_colour(false, 1.0, 1.0));
    }
}
