pub const AREA_PATH_WORD: &str = "animation_area";
pub const EDITOR_PATH_WORD: &str = "animation_editor";
pub const MENU_WORD: &str = "menu";

pub const AREA_MODE: &str = "animation_area.mode";
pub const AREA_ONLY_SELECTED: &str = "animation_area.only_selected";
pub const AREA_SHOW_HIDDEN: &str = "animation_area.show_hidden";
pub const AREA_ONLY_ERRORS: &str = "animation_area.only_errors";
pub const AREA_SEARCH: &str = "animation_area.search";
pub const AREA_SHOW_MISSING_NLA: &str = "animation_area.show_missing_nla";
pub const AREA_ONLY_SLOT_OF_ACTIVE: &str = "animation_area.only_slot_of_active";
pub const AREA_NORMALIZE: &str = "animation_area.normalize";
pub const AREA_AUTO_NORMALIZE: &str = "animation_area.auto_normalize";
pub const AREA_SHOWS_OVERLAYS: &str = "animation_area.shows_overlays";
pub const AREA_SHOWS_SCENE_STRIP_RANGE: &str = "animation_area.shows_scene_strip_range";
pub const AREA_PIVOT: &str = "animation_area.pivot";

pub const ASSIGNED_ACTION: &str = "animation_editor.action";
pub const SNAP_KEYS: &str = "animation_editor.snap_keys";
pub const SNAP_DRIVER_KEYS: &str = "animation_editor.snap_driver_keys";
pub const PROPORTIONAL_ACTION: &str = "animation_editor.proportional_action";
pub const PROPORTIONAL_CURVES: &str = "animation_editor.proportional_curves";

pub const CURVE_PATH: &str = "animation_editor.curve.path";
pub const CURVE_INDEX: &str = "animation_editor.curve.index";
pub const CURVE_COLOUR_MODE: &str = "animation_editor.curve.colour_mode";
pub const CURVE_SMOOTHING: &str = "animation_editor.curve.smoothing";

pub const KEY_INTERPOLATION: &str = "animation_editor.key.interpolation";
pub const KEY_EASING: &str = "animation_editor.key.easing";
pub const KEY_FRAME: &str = "animation_editor.key.frame";
pub const KEY_VALUE: &str = "animation_editor.key.value";
pub const KEY_LEFT_HANDLE: &str = "animation_editor.key.left_handle";
pub const KEY_LEFT_FRAME: &str = "animation_editor.key.left_frame";
pub const KEY_LEFT_VALUE: &str = "animation_editor.key.left_value";
pub const KEY_RIGHT_HANDLE: &str = "animation_editor.key.right_handle";
pub const KEY_RIGHT_FRAME: &str = "animation_editor.key.right_frame";
pub const KEY_RIGHT_VALUE: &str = "animation_editor.key.right_value";

pub const SHOW_CURSOR: &str = "animation_editor.show_cursor";
pub const CURSOR_FRAME: &str = "animation_editor.cursor_position_x";
pub const CURSOR_VALUE: &str = "animation_editor.cursor_position_y";

pub const STRIP_NAME: &str = "animation_editor.strip.name";
pub const STRIP_START: &str = "animation_editor.strip.start";
pub const STRIP_END: &str = "animation_editor.strip.end";
pub const STRIP_EXTEND: &str = "animation_editor.strip.extend";
pub const STRIP_BLEND: &str = "animation_editor.strip.blend";
pub const STRIP_BLEND_IN: &str = "animation_editor.strip.blend_in";
pub const STRIP_BLEND_OUT: &str = "animation_editor.strip.blend_out";
pub const STRIP_AUTO_BLEND: &str = "animation_editor.strip.auto_blend";
pub const STRIP_REVERSED: &str = "animation_editor.strip.reversed";
pub const STRIP_CYCLIC_TIME: &str = "animation_editor.strip.cyclic_time";
pub const STRIP_INERTIAL: &str = "animation_editor.strip.inertial";
pub const STRIP_INFLUENCE: &str = "animation_editor.strip.influence";
pub const STRIP_ANIMATED_INFLUENCE: &str = "animation_editor.strip.animated_influence";
pub const STRIP_REPEAT: &str = "animation_editor.strip.repeat";
pub const STRIP_SCALE: &str = "animation_editor.strip.scale";
pub const STRIP_MUTED: &str = "animation_editor.strip.muted";
pub const STRIP_ANIMATED_TIME: &str = "animation_editor.strip.animated_time";
pub const STRIP_TIME: &str = "animation_editor.strip.strip_time";
pub const STRIP_ACTION: &str = "animation_editor.strip.action";
pub const STRIP_SLOT: &str = "animation_editor.strip.slot";
pub const STRIP_ACTION_START: &str = "animation_editor.strip.action_start";
pub const STRIP_ACTION_END: &str = "animation_editor.strip.action_end";
pub const STRIP_SYNC_LENGTH: &str = "animation_editor.strip.sync_length";

pub const NO_ACTION: &str = "none";
pub const NO_VERTEX_GROUP: &str = "none";

pub const SHAPE_KEY_VALUE: &str = "animation_editor.shape_key.value";
pub const SHAPE_KEY_SLIDER_MIN: &str = "animation_editor.shape_key.slider_min";
pub const SHAPE_KEY_SLIDER_MAX: &str = "animation_editor.shape_key.slider_max";
pub const SHAPE_KEY_VERTEX_GROUP: &str = "animation_editor.shape_key.vertex_group";
pub const SHAPE_KEY_RELATIVE_TO: &str = "animation_editor.shape_key.relative_key";

pub const ACTION_RANGE_ROOT: &str = "animation_editor.action_range";
pub const ACTION_MANUAL_RANGE: &str = "animation_editor.action_range.use_frame_range";
pub const ACTION_START: &str = "animation_editor.action_range.frame_start";
pub const ACTION_END: &str = "animation_editor.action_range.frame_end";
pub const ACTION_CYCLIC: &str = "animation_editor.action_range.use_cyclic";

pub const KEY_SLIDER_FACTOR: &str = "animation_editor.key_slider.factor";

pub const FRAME_CURRENT_PATH: &str = "scene.frame_current";

pub const DOPE_SHEET_FILTERS_POPOVER: &str = "menu.DOPESHEET_PT_filters";
pub const GRAPH_FILTERS_POPOVER: &str = "menu.GRAPH_PT_filters";
pub const NLA_FILTERS_POPOVER: &str = "menu.NLA_PT_filters";
pub const DOPE_SHEET_SNAPPING_POPOVER: &str = "menu.DOPESHEET_PT_snapping";
pub const GRAPH_SNAPPING_POPOVER: &str = "menu.GRAPH_PT_snapping";
pub const DRIVER_SNAPPING_POPOVER: &str = "menu.GRAPH_PT_driver_snapping";
pub const NLA_SNAPPING_POPOVER: &str = "menu.NLA_PT_snapping";
pub const DOPE_SHEET_PROPORTIONAL_POPOVER: &str = "menu.DOPESHEET_PT_proportional_edit";
pub const GRAPH_PROPORTIONAL_POPOVER: &str = "menu.GRAPH_PT_proportional_edit";
pub const OVERLAYS_POPOVER: &str = "menu.DOPESHEET_PT_overlay";
pub const MENU_PREFIX: &str = "menu.";

pub const ADD_CURVE_MODIFIER: &str = "animation_editor.add_curve_modifier";
pub const ADD_STRIP_MODIFIER: &str = "animation_editor.add_strip_modifier";
pub const DRIVER_KIND: &str = "animation_editor.driver.kind";
pub const DRIVER_EXPRESSION: &str = "animation_editor.driver.expression";
pub const DRIVER_USE_SELF: &str = "animation_editor.driver.use_self";
pub const ANIM_DATA_EXTEND: &str = "animation_editor.anim_data.extend";
pub const ANIM_DATA_BLEND: &str = "animation_editor.anim_data.blend";
pub const ANIM_DATA_INFLUENCE: &str = "animation_editor.anim_data.influence";
pub const SLOT_ROOT: &str = "animation_editor.slot";
pub const SLOT_NAME: &str = "animation_editor.slot.name_display";
