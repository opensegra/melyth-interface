mod action_bake_to_view;
mod anim_change_to_slot;
mod anim_to_area;
mod armature_align_to_shortest;
mod armature_to_buttons;
mod cachefile_to_camera;
mod clip_add_to_set;
mod clip_to_collection;
mod console_to_constraint;
mod curve_cyclic_to_vertex;
mod curves_to_export_scene;
mod extensions_package_to_userpref;
mod file_to_fluid;
mod font_to_gpencil;
mod graph_bake_to_smooth;
mod graph_snap_to_view;
mod grease_pencil_active_to_primitive;
mod grease_pencil_primitive_to_weight;
mod grease_pencil_to_import_scene;
mod info_to_marker;
mod mask_to_mball;
mod mesh_attribute_to_flip;
mod mesh_hide_to_select;
mod mesh_select_to_wireframe;
mod mpfb_add_to_load;
mod mpfb_load_to_set;
mod mpfb_setup_to_write;
mod nla_action_to_view;
mod node_activate_to_duplicate;
mod node_duplicate_to_lazy;
mod node_lazy_to_select;
mod node_select_to_viewer;
mod object_add_to_grease;
mod object_grease_to_modifier;
mod object_modifier_to_shade;
mod object_shade_to_vertex;
mod object_vertex_to_voxel;
mod outliner_action_to_orphans;
mod outliner_parent_to_unhide;
mod paint_add_to_weight;
mod paintcurve_to_particle;
mod pointcloud_attribute_to_separate;
mod pose_armature_to_rigify;
mod pose_to_poselib;
mod preferences_to_render;
mod rigidbody_to_rigify;
mod scene_delete_to_view;
mod screen_to_script;
mod sculpt_to_curves;
mod sequencer_add_to_select;
mod sequencer_to_sound;
mod spreadsheet_to_text_editor;
mod texture_to_transform;
mod ui_to_uilist;
mod uv_align_to_weld;
mod view2d_edge_to_zoom;
mod view3d_add_to_view;
mod view3d_view_to_zoom;
mod wm_alembic_to_owner;
mod wm_path_to_xr;
mod workspace_to_world;

use crate::scenario_record::OperatorScenario;

pub const RECORDED_SCENARIOS: &[&[OperatorScenario]] = &[
    action_bake_to_view::ACTION_BAKE_TO_VIEW_SCENARIOS,
    anim_change_to_slot::ANIM_CHANGE_TO_SLOT_SCENARIOS,
    anim_to_area::ANIM_TO_AREA_SCENARIOS,
    armature_align_to_shortest::ARMATURE_ALIGN_TO_SHORTEST_SCENARIOS,
    armature_to_buttons::ARMATURE_TO_BUTTONS_SCENARIOS,
    cachefile_to_camera::CACHEFILE_TO_CAMERA_SCENARIOS,
    clip_add_to_set::CLIP_ADD_TO_SET_SCENARIOS,
    clip_to_collection::CLIP_TO_COLLECTION_SCENARIOS,
    console_to_constraint::CONSOLE_TO_CONSTRAINT_SCENARIOS,
    curve_cyclic_to_vertex::CURVE_CYCLIC_TO_VERTEX_SCENARIOS,
    curves_to_export_scene::CURVES_TO_EXPORT_SCENE_SCENARIOS,
    extensions_package_to_userpref::EXTENSIONS_PACKAGE_TO_USERPREF_SCENARIOS,
    file_to_fluid::FILE_TO_FLUID_SCENARIOS,
    font_to_gpencil::FONT_TO_GPENCIL_SCENARIOS,
    graph_bake_to_smooth::GRAPH_BAKE_TO_SMOOTH_SCENARIOS,
    graph_snap_to_view::GRAPH_SNAP_TO_VIEW_SCENARIOS,
    grease_pencil_active_to_primitive::GREASE_PENCIL_ACTIVE_TO_PRIMITIVE_SCENARIOS,
    grease_pencil_primitive_to_weight::GREASE_PENCIL_PRIMITIVE_TO_WEIGHT_SCENARIOS,
    grease_pencil_to_import_scene::GREASE_PENCIL_TO_IMPORT_SCENE_SCENARIOS,
    info_to_marker::INFO_TO_MARKER_SCENARIOS,
    mask_to_mball::MASK_TO_MBALL_SCENARIOS,
    mesh_attribute_to_flip::MESH_ATTRIBUTE_TO_FLIP_SCENARIOS,
    mesh_hide_to_select::MESH_HIDE_TO_SELECT_SCENARIOS,
    mesh_select_to_wireframe::MESH_SELECT_TO_WIREFRAME_SCENARIOS,
    mpfb_add_to_load::MPFB_ADD_TO_LOAD_SCENARIOS,
    mpfb_load_to_set::MPFB_LOAD_TO_SET_SCENARIOS,
    mpfb_setup_to_write::MPFB_SETUP_TO_WRITE_SCENARIOS,
    nla_action_to_view::NLA_ACTION_TO_VIEW_SCENARIOS,
    node_activate_to_duplicate::NODE_ACTIVATE_TO_DUPLICATE_SCENARIOS,
    node_duplicate_to_lazy::NODE_DUPLICATE_TO_LAZY_SCENARIOS,
    node_lazy_to_select::NODE_LAZY_TO_SELECT_SCENARIOS,
    node_select_to_viewer::NODE_SELECT_TO_VIEWER_SCENARIOS,
    object_add_to_grease::OBJECT_ADD_TO_GREASE_SCENARIOS,
    object_grease_to_modifier::OBJECT_GREASE_TO_MODIFIER_SCENARIOS,
    object_modifier_to_shade::OBJECT_MODIFIER_TO_SHADE_SCENARIOS,
    object_shade_to_vertex::OBJECT_SHADE_TO_VERTEX_SCENARIOS,
    object_vertex_to_voxel::OBJECT_VERTEX_TO_VOXEL_SCENARIOS,
    outliner_action_to_orphans::OUTLINER_ACTION_TO_ORPHANS_SCENARIOS,
    outliner_parent_to_unhide::OUTLINER_PARENT_TO_UNHIDE_SCENARIOS,
    paint_add_to_weight::PAINT_ADD_TO_WEIGHT_SCENARIOS,
    paintcurve_to_particle::PAINTCURVE_TO_PARTICLE_SCENARIOS,
    pointcloud_attribute_to_separate::POINTCLOUD_ATTRIBUTE_TO_SEPARATE_SCENARIOS,
    pose_armature_to_rigify::POSE_ARMATURE_TO_RIGIFY_SCENARIOS,
    pose_to_poselib::POSE_TO_POSELIB_SCENARIOS,
    preferences_to_render::PREFERENCES_TO_RENDER_SCENARIOS,
    rigidbody_to_rigify::RIGIDBODY_TO_RIGIFY_SCENARIOS,
    scene_delete_to_view::SCENE_DELETE_TO_VIEW_SCENARIOS,
    screen_to_script::SCREEN_TO_SCRIPT_SCENARIOS,
    sculpt_to_curves::SCULPT_TO_CURVES_SCENARIOS,
    sequencer_add_to_select::SEQUENCER_ADD_TO_SELECT_SCENARIOS,
    sequencer_to_sound::SEQUENCER_TO_SOUND_SCENARIOS,
    spreadsheet_to_text_editor::SPREADSHEET_TO_TEXT_EDITOR_SCENARIOS,
    texture_to_transform::TEXTURE_TO_TRANSFORM_SCENARIOS,
    ui_to_uilist::UI_TO_UILIST_SCENARIOS,
    uv_align_to_weld::UV_ALIGN_TO_WELD_SCENARIOS,
    view2d_edge_to_zoom::VIEW2D_EDGE_TO_ZOOM_SCENARIOS,
    view3d_add_to_view::VIEW3D_ADD_TO_VIEW_SCENARIOS,
    view3d_view_to_zoom::VIEW3D_VIEW_TO_ZOOM_SCENARIOS,
    wm_alembic_to_owner::WM_ALEMBIC_TO_OWNER_SCENARIOS,
    wm_path_to_xr::WM_PATH_TO_XR_SCENARIOS,
    workspace_to_world::WORKSPACE_TO_WORLD_SCENARIOS,
];
