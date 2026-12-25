use melyth_action_values::operator_connection::OperatorId;

pub static GENERAL_TOOLTIPS: [(&str, &str); 2] = [
    ("general.commands_per_minute", "Commands per minute: 0 means no limit"),
    ("general.render_minutes", "Render time per session, in minutes: 0 means no limit"),
];

pub static INTERFACE_TOOLTIPS: [(&str, &str); 28] = [
    ("interface.scene_duration", "Show scene duration"),
    ("interface.video_memory", "This Mac's graphics share the system's memory, so there is no separate figure"),
    ("interface.render_in", "Select where rendered images will be displayed"),
    ("interface.reduce_motion", "Avoid animations and other motion effects in the interface"),
    ("interface.splash_screen", "Display splash screen on startup"),
    ("interface.developer_extras", "Display advanced settings and tools for developers"),
    ("interface.user_tooltips", "Display tooltips"),
    ("interface.operator_tooltips", "Show each command's operator id in its tooltip"),
    ("interface.sort_by_most_recent", "Sort the recently searched items at the top"),
    ("interface.show_hidden", "Show data-blocks with dot-prefixed names in search menus"),
    ("interface.region_overlap", "Display tool/property regions over the main region"),
    ("interface.corner_handles", "Show visible area maintenance corner handles"),
    ("interface.numeric_input_arrows", "Display arrows in numeric input fields for increasing or decreasing values"),
    ("interface.navigation_controls", "Show navigation controls in 2D and 3D views which do not have scroll bars"),
    ("interface.header_position", "Default header position for new space-types"),
    ("interface.factor_display_type", "How factor values are displayed"),
    ("interface.menu_close_leave", "Close menus when the mouse is moved out of the region."),
    ("interface.open_on_mouse_over", "Open menu buttons and pull-downs automatically when the mouse is hovering"),
    ("interface.translate_reports", "Translate additional information, such as error messages"),
    ("interface.translate_new_data", "Translate the names of new data-blocks"),
    ("interface.border_width", "Size of the padding around each editor"),
    ("interface.top_level", "Time delay in 1/10 seconds before automatically opening top level menus"),
    ("interface.animation_timeout", "Time needed to fully animate the pie to unfolded state (in 1/100ths of sec)"),
    (
        "interface.tap_key_timeout",
        "Pie menu button held longer than this will dismiss menu on release (in 1/100ths of sec)",
    ),
    (
        "interface.recenter_timeout",
        "Pie menus will use the initial mouse position as center for this amount of time (in 1/100ths of sec)",
    ),
    ("interface.radius", "Pie menu size in pixels"),
    ("interface.threshold", "Distance from center needed before a selection can be made"),
    ("interface.confirm_threshold", "Distance threshold after which selection is made (zero to disable)"),
];

pub static VIEWPORT_TOOLTIPS: [(&str, &str); 18] = [
    (
        "viewport.object_info",
        "Object Info: include the name of the active object and the current frame number in the text info overlay",
    ),
    ("viewport.view_name", "View Name: include the name of the view orientation in the text info overlay"),
    (
        "viewport.shows_playback_fps",
        "Include the number of frames displayed per second in the text info overlay while animation is played back",
    ),
    (
        "viewport.playback_fps_samples",
        "Include the number of frames displayed per second in the text info overlay while animation is played back",
    ),
    ("viewport.gizmo_size", "Gizmo Size: diameter of the gizmo"),
    ("viewport.lookdev_sphere_size", "Reference Sphere Size: diameter of the HDRI reference spheres"),
    ("viewport.axes_type", "3D Viewport Axes: show small rotating 3D axes in the top right corner of the 3D viewport"),
    ("viewport.simple_axes_size", "Size: the axes icon's size"),
    ("viewport.simple_axes_brightness", "Brightness: brightness of the icon"),
    ("viewport.navigate_gizmo_size", "Size: the Navigate Gizmo size"),
    (
        "viewport.fresnel_edit_mode",
        "Edit Mode: enable a fresnel effect on edit mesh overlays. It improves shape readability of very dense meshes, but increases eye fatigue when modeling lower poly",
    ),
    ("viewport.anti_aliasing", "Viewport Anti-Aliasing: method of anti-aliasing in 3d viewport"),
    ("viewport.smooth_wires_overlay", "Overlay Smooth Wires: enable overlay smooth wires, reducing aliasing"),
    ("viewport.smooth_wires_edit_mode", "Edit Mode Smooth Wires: enable edit mode edge smoothing, reducing aliasing"),
    ("viewport.limit_size", "Limit Size: limit the texture size to save graphics memory"),
    ("viewport.anisotropic_filtering", "Anisotropic Filtering: quality of anisotropic filtering"),
    ("viewport.clip_alpha", "Clip Alpha: clip alpha below this threshold in the 3D textured view"),
    (
        "viewport.gpu_subdivision",
        "GPU Subdivision: enable GPU acceleration for evaluating the last subdivision surface modifiers in the stack",
    ),
];

pub static LIGHTS_TOOLTIPS: [(&str, &str); 26] = [
    ("preferences.studiolight_install.", "Install a user defined light"),
    ("preferences.studiolight_uninstall.", "Delete Studio Light: delete the light from Melyth's lights"),
    (
        "preferences.studiolight_copy_settings.",
        "Copy Studio Light Settings: copy its lamps into the Studio Light Editor",
    ),
    ("lights.editing", "Edit Studio Light: view the result of the studio light editor in the viewport"),
    ("lights.save_as_studio_light", "Save Custom Studio Light: save the editor's lamps as a studio light"),
    ("lights.ambient", "Ambient Color: color of the ambient light that uniformly lights the scene"),
    ("lights.lamp.0.used", "Enabled: enable this light in solid shading mode"),
    ("lights.lamp.1.used", "Enabled: enable this light in solid shading mode"),
    ("lights.lamp.2.used", "Enabled: enable this light in solid shading mode"),
    ("lights.lamp.3.used", "Enabled: enable this light in solid shading mode"),
    ("lights.lamp.0.diffuse", "Diffuse Color: color of the light's diffuse highlight"),
    ("lights.lamp.1.diffuse", "Diffuse Color: color of the light's diffuse highlight"),
    ("lights.lamp.2.diffuse", "Diffuse Color: color of the light's diffuse highlight"),
    ("lights.lamp.3.diffuse", "Diffuse Color: color of the light's diffuse highlight"),
    ("lights.lamp.0.specular", "Specular Color: color of the light's specular highlight"),
    ("lights.lamp.1.specular", "Specular Color: color of the light's specular highlight"),
    ("lights.lamp.2.specular", "Specular Color: color of the light's specular highlight"),
    ("lights.lamp.3.specular", "Specular Color: color of the light's specular highlight"),
    ("lights.lamp.0.smooth", "Smooth: smooth the lighting from this light"),
    ("lights.lamp.1.smooth", "Smooth: smooth the lighting from this light"),
    ("lights.lamp.2.smooth", "Smooth: smooth the lighting from this light"),
    ("lights.lamp.3.smooth", "Smooth: smooth the lighting from this light"),
    ("lights.lamp.0.direction", "Direction: direction that the light is shining"),
    ("lights.lamp.1.direction", "Direction: direction that the light is shining"),
    ("lights.lamp.2.direction", "Direction: direction that the light is shining"),
    ("lights.lamp.3.direction", "Direction: direction that the light is shining"),
];

pub static EDITING_TOOLTIPS: [(&str, &str); 26] = [
    (
        "editing.material_link",
        "Link Materials To: toggle whether the material is linked to object data or the object block",
    ),
    ("editing.align_to", "The default alignment for objects added from a 3D viewport menu"),
    ("editing.enter_edit_mode", "Enter edit mode automatically after adding a new object"),
    ("editing.instance_empty_size", "Display size of the empty when new collection instances are created"),
    ("editing.duplicate.action", "Causes actions to be duplicated with the data-blocks"),
    ("editing.duplicate.armature", "Causes armature data to be duplicated with the object"),
    ("editing.duplicate.camera", "Causes camera data to be duplicated with the object"),
    ("editing.duplicate.curve", "Causes curve data to be duplicated with the object"),
    ("editing.duplicate.curves", "Causes curves data to be duplicated with the object"),
    ("editing.duplicate.lattice", "Causes lattice data to be duplicated with the object"),
    ("editing.duplicate.light", "Causes light data to be duplicated with the object"),
    ("editing.duplicate.lightprobe", "Causes light probe data to be duplicated with the object"),
    ("editing.duplicate.material", "Causes material data to be duplicated with the object"),
    ("editing.duplicate.mesh", "Causes mesh data to be duplicated with the object"),
    ("editing.duplicate.metaball", "Causes metaball data to be duplicated with the object"),
    ("editing.duplicate.node_tree", "Make copies of node groups when duplicating nodes in the node editor"),
    ("editing.duplicate.point_cloud", "Causes point cloud data to be duplicated with the object"),
    ("editing.duplicate.surface", "Causes surface data to be duplicated with the object"),
    ("editing.duplicate.text", "Causes text data to be duplicated with the object"),
    ("editing.duplicate.volume", "Causes volume data to be duplicated with the object"),
    ("editing.surface_project", "Use the surface depth for cursor placement"),
    ("editing.lock_adjust", "Place the cursor without 'jumping' to the new location (when lock-to-cursor is used)"),
    (
        "editing.auto_offset",
        "Automatically offset the following or previous nodes in a chain when inserting a new node",
    ),
    ("editing.auto_offset_margin", "Minimum distance between nodes for Auto-offsetting nodes"),
    ("editing.preview_resolution", "Preview Resolution: the resolution shader node previews are rendered at"),
    ("editing.sculpt_overlay_color", "Color of texture overlay"),
];

pub static ANIMATION_TOOLTIPS: [(&str, &str); 25] = [
    ("animation.minimum_grid_spacing", "Minimum number of pixels between each gridline in 2D Viewports"),
    ("animation.timecode_style", "Format of timecode displayed when not displaying timing in terms of frames"),
    ("animation.zoom_to_frame_type", "How zooming to frame focuses around current frame"),
    ("animation.zoom_seconds", "Seconds around cursor that we zoom around"),
    ("animation.zoom_keyframes", "Keyframes around cursor that we zoom around"),
    ("animation.allow_negative_frames", "Current frame number can be manually set to a negative value"),
    ("animation.key_location", "The default channels that are keyed when inserting a keyframe in the 3D Viewport"),
    ("animation.key_rotation", "The default channels that are keyed when inserting a keyframe in the 3D Viewport"),
    ("animation.key_scale", "The default channels that are keyed when inserting a keyframe in the 3D Viewport"),
    ("animation.key_rotation_mode", "The default channels that are keyed when inserting a keyframe in the 3D Viewport"),
    (
        "animation.key_custom_properties",
        "The default channels that are keyed when inserting a keyframe in the 3D Viewport",
    ),
    (
        "animation.only_insert_needed_manual",
        "Only insert keyframes where they're needed in the relevant F-Curves when manually keying",
    ),
    (
        "animation.only_insert_needed_auto",
        "Only insert keyframes where they're needed in the relevant F-Curves when auto keying",
    ),
    ("animation.visual_keying", "Use Visual keying automatically for constrained objects"),
    (
        "animation.enable_in_new_scenes",
        "Automatic keyframe insertion for Objects and Bones (default setting used for new Scenes)",
    ),
    ("animation.show_warning", "Show warning indicators when transforming objects and bones if auto keying is enabled"),
    ("animation.only_insert_available", "Insert Keyframes only for properties that are already animated"),
    ("animation.unselected_opacity", "The opacity of unselected F-Curves against the background of the Graph Editor"),
    ("animation.default_smoothing_mode", "The automatic handle smoothing mode used for new F-Curves"),
    (
        "animation.default_interpolation",
        "Interpolation mode used for first keyframe on newly added F-Curves (subsequent keyframes take interpolation from preceding keyframe)",
    ),
    ("animation.default_handles", "Handle type for handles of new keyframes"),
    (
        "animation.xyz_to_rgb",
        "Color for newly added transformation F-Curves (Location, Rotation, Scale) and also Color is based on the transform axis",
    ),
    ("animation.channel_group_colors", "Use animation channel group colors, generally to show bone group colors"),
    ("animation.only_selected_curve_keyframes", "Only keyframes of selected F-Curves are visible and editable"),
    (
        "animation.use_high_quality_display",
        "Display F-Curves using Anti-Aliasing and other fancy effects (disable for better performance)",
    ),
];

pub static INPUT_TOOLTIPS: [(&str, &str); 24] = [
    ("input.emulate_3_button_mouse", "Emulate Middle Mouse with Option+Left Mouse"),
    ("input.emulate_3_button_modifier", "Hold this modifier to emulate the middle mouse button"),
    (
        "input.continuous_grab",
        "Let the mouse wrap around the view boundaries so mouse movements are not limited by the screen size",
    ),
    ("input.release_confirms", "Moving things with a mouse drag confirms when releasing the button"),
    (
        "input.motion_threshold",
        "Number of pixels to before the cursor is considered to have moved (used for cycling selected items on successive clicks)",
    ),
    (
        "input.multi_touch_gestures",
        "Use multi-touch gestures for navigation with touchpad, instead of scroll wheel emulation",
    ),
    ("input.pressure_threshold_max", "Raw input pressure value that is interpreted as 100%"),
    ("input.pressure_softness", "Adjusts softness of the low pressure response onset using a gamma curve"),
    ("input.double_click_speed", "Time/delay (in ms) for a double click"),
    (
        "input.mouse_drag_threshold",
        "Number of pixels to drag before a drag event is triggered for mouse/trackpad input",
    ),
    ("input.tablet_drag_threshold", "Number of pixels to drag before a drag event is triggered for tablet input"),
    ("input.drag_threshold", "Number of pixels to drag before a drag event is triggered for keyboard input"),
    ("ndof.navigation_mode", "3D Mouse Navigation Mode"),
    ("ndof.lock_horizon", "Lock Horizon forces the horizon to be kept leveled as it currently is"),
    (
        "ndof.auto_fly_speed",
        "Automatically adjusts fly navigation speed based on the distance of objects near the center of the viewport",
    ),
    ("ndof.orbit_center_auto", "Auto sets the orbit center dynamically"),
    (
        "ndof.orbit_center_selected",
        "Selected Item forces the orbit center to only take the currently selected objects into account",
    ),
    ("ndof.show_orbit_axis", "Display the center and axis during rotation"),
    ("ndof.show_orbit_center", "Display the orbit center during rotation"),
    ("ndof.pan_sensitivity", "Overall sensitivity of the 3D Mouse for translation"),
    ("ndof.orbit_sensitivity", "Overall sensitivity of the 3D Mouse for rotation"),
    ("ndof.deadzone", "Threshold of initial movement needed from the device's rest position"),
    ("ndof.zoom_direction", "Which axis of the 3D Mouse cap zooms the view"),
    ("ndof.pan_zoom_camera_view", "Pan/zoom the camera view instead of leaving the camera view when orbiting"),
];

pub static NAVIGATION_TOOLTIPS: [(&str, &str); 22] = [
    ("navigation.orbit_method", "Orbit method in the viewport"),
    ("navigation.turntable_sensitivity", "Rotation amount per pixel to control how fast the viewport orbits"),
    ("navigation.trackball_sensitivity", "Scale trackball orbit sensitivity"),
    ("navigation.orbit_around_selection", "Use selection as the pivot point"),
    (
        "navigation.auto_perspective",
        "Automatically switch between orthographic and perspective when changing from top/front/side views",
    ),
    ("navigation.auto_depth", "Use the depth under the mouse to improve view pan/rotate/zoom functionality"),
    ("navigation.smooth_view", "Time to animate the view in milliseconds, zero to disable"),
    ("navigation.rotation_angle", "Rotation step for numerical pad keys (2 4 6 8)"),
    ("navigation.zoom_method", "Which style to use for viewport scaling"),
    ("navigation.zoom_axis", "Axis of mouse movement to zoom in or out on"),
    ("navigation.invert_mouse_zoom_direction", "Invert the axis of mouse movement for zooming"),
    ("navigation.invert_wheel_zoom_direction", "Swap the Mouse Wheel zoom direction"),
    (
        "navigation.zoom_to_mouse_position",
        "Zoom in towards the mouse pointer's position in the 3D view, rather than the 2D window center",
    ),
    ("navigation.view_navigation", "Which method to use for viewport navigation"),
    ("navigation.reverse_mouse", "Reverse the vertical movement of the mouse"),
    ("navigation.mouse_sensitivity", "Speed factor for when looking around, high values mean faster mouse movement"),
    ("navigation.teleport_duration", "Interval of time warp when teleporting in navigation mode"),
    ("navigation.walk_speed", "Base speed for walking and flying"),
    ("navigation.speed_factor", "Multiplication factor when using the fast or slow modifiers"),
    ("navigation.view_height", "View distance from the floor when walking"),
    ("navigation.jump_height", "Maximum height of a jump"),
    ("navigation.gravity", "Walk with gravity, or free navigate"),
];

pub static NDOF_TOOLTIPS: [(&str, &str); 12] = [
    ("ndof.navigation_mode", "3D Mouse Navigation Mode"),
    ("ndof.lock_horizon", "Lock Horizon forces the horizon to be kept leveled as it currently is"),
    (
        "ndof.auto_fly_speed",
        "Automatically adjusts fly navigation speed based on the distance of objects near the center of the viewport",
    ),
    ("ndof.orbit_center_auto", "Auto sets the orbit center dynamically"),
    (
        "ndof.orbit_center_selected",
        "Selected Item forces the orbit center to only take the currently selected objects into account",
    ),
    ("ndof.show_orbit_axis", "Display the center and axis during rotation"),
    ("ndof.show_orbit_center", "Display the orbit center during rotation"),
    ("ndof.pan_sensitivity", "Overall sensitivity of the 3D Mouse for translation"),
    ("ndof.orbit_sensitivity", "Overall sensitivity of the 3D Mouse for rotation"),
    ("ndof.deadzone", "Threshold of initial movement needed from the device's rest position"),
    ("ndof.zoom_direction", "Which axis of the 3D Mouse cap zooms the view"),
    ("ndof.pan_zoom_camera_view", "Pan/zoom the camera view instead of leaving the camera view when orbiting"),
];

pub static SYSTEM_TOOLTIPS: [(&str, &str); 9] = [
    (
        "system.media_backend",
        "Which backend opens and writes movies and sounds: the FFmpeg driver you installed, or Melyth's built-in pure-Rust backend. A backend that cannot run here says why and is not chosen for you",
    ),
    ("system.undo_steps", "Number of undo steps available (smaller values conserve memory)"),
    ("system.undo_memory_limit", "Maximum memory usage in megabytes (0 means unlimited)"),
    (
        "system.global_undo",
        "Global undo works by keeping a full copy of the file itself in memory, so takes extra memory",
    ),
    (
        "system.geometry_nodes_stack_limit",
        "Approximate maximum size of the call stack used by Geometry Nodes. For example, this corresponds to the number of allowed nested node groups. Setting this too high can result in crashes caused by running out of stack memory",
    ),
    (
        "system.texture_time_out",
        "Time since last access of a GL texture in seconds after which it is freed (set to 0 to keep textures allocated)",
    ),
    ("system.texture_collection_rate", "Number of seconds between each run of the GL texture garbage collector"),
    (
        "system.vbo_time_out",
        "Time since last access of a GL vertex buffer object in seconds after which it is freed (set to 0 to keep VBO allocated)",
    ),
    (
        "system.vbo_collection_rate",
        "Number of seconds between each run of the GL vertex buffer object garbage collector",
    ),
];

pub static SAVE_AND_LOAD_TOOLTIPS: [(&str, &str); 19] = [
    (
        "save_and_load.auto_run_scripts",
        "Allow any project file to run scripts automatically, which is unsafe with files from a source you do not trust",
    ),
    ("save_and_load.excluded_auto_run_path.", "A folder whose projects never run their registered texts"),
    ("save_and_load.excluded_auto_run_glob.", "Enable wildcard globbing"),
    ("save_and_load.excluded_auto_run_path_add", "Add a path to exclude from auto-execution"),
    ("save_and_load.excluded_auto_run_path_remove.", "Remove this path from the excluded list"),
    ("save_and_load.save_prompt", "Ask for confirmation when quitting with unsaved changes"),
    ("save_and_load.save_modified_images", "How modified images should be handled when saving the file"),
    (
        "save_and_load.save_versions",
        "The number of old versions to maintain in the current directory, when manually saving",
    ),
    ("save_and_load.recent_files", "Maximum number of recently opened files to remember"),
    ("save_and_load.auto_saves", "Automatic saving of temporary files in temp directory, uses process ID"),
    ("save_and_load.timer_minutes", "Automatic saving of temporary files in temp directory, uses process ID"),
    ("save_and_load.file_preview_type", "What type of .melyth preview to create"),
    ("save_and_load.relative_paths", "Default relative path option for the file selector, when no path is defined yet"),
    ("save_and_load.compress_file", "Enable file compression when saving .melyth files"),
    ("save_and_load.load_ui", "Load user interface setup when loading .melyth files"),
    ("save_and_load.recent", "Show Recent locations list in the File Browser"),
    ("save_and_load.system", "Show System locations list in the File Browser"),
    ("save_and_load.filter_files", "Enable filtering of files in the File Browser"),
    ("save_and_load.show_hidden_files", "Show files and data-blocks that are normally hidden"),
];

pub static FILE_PATHS_TOOLTIPS: [(&str, &str); 19] = [
    ("file_paths.script_directory_name.", "Name of the script directory"),
    ("file_paths.script_directory_path.", "A folder searched for scripts, add-ons, presets and templates"),
    ("file_paths.script_directory_add", "Add a new script directory"),
    ("file_paths.script_directory_remove.", "Remove this script directory"),
    ("file_paths.animation_player_preset", "Preset configs for external animation players"),
    ("file_paths.fonts", "The default directory to search for loading fonts"),
    ("file_paths.choose.file_paths.fonts", "The default directory to search for loading fonts"),
    ("file_paths.textures", "The default directory to search for textures"),
    ("file_paths.choose.file_paths.textures", "The default directory to search for textures"),
    (
        "file_paths.temporary_files",
        "The directory for storing temporary save files. The path must reference an existing directory or it will be ignored",
    ),
    (
        "file_paths.choose.file_paths.temporary_files",
        "The directory for storing temporary save files. The path must reference an existing directory or it will be ignored",
    ),
    ("file_paths.render_output", "The default directory for rendering output, for new scenes"),
    ("file_paths.choose.file_paths.render_output", "The default directory for rendering output, for new scenes"),
    ("file_paths.render_cache", "Where to cache raw render results"),
    ("file_paths.choose.file_paths.render_cache", "Where to cache raw render results"),
    ("file_paths.image_editor", "Path to an image editor"),
    ("file_paths.choose.file_paths.image_editor", "Path to an image editor"),
    ("file_paths.animation_player", "Path to a custom animation/frame sequence player"),
    ("file_paths.choose.file_paths.animation_player", "Path to a custom animation/frame sequence player"),
];

pub static KEYMAP_TOOLTIPS: [(&str, &str); 3] = [
    ("keymap.restore.", "Restore this keymap's keys to their defaults"),
    ("keymap.record.", "Click, then press the new key. Esc cancels."),
    ("keymap.active.", "Whether this key runs its operator"),
];

pub static DRIVERS_TOOLTIPS: [(&str, &str); 8] = [
    ("drivers.refresh", "Look for every driver again at its chosen location, then in the standard places"),
    ("drivers.locate.", "Choose the program to use as this driver, checked to run and to be new enough"),
    ("drivers.remove.", "Forget the chosen location and look in the standard places again"),
    ("drivers.uninstall.", "Delete the copy of this driver that Melyth installed"),
    ("drivers.install.", "Download the pinned build, check its SHA-256 and install it in Melyth's own folder"),
    ("drivers.instructions.", "Open the driver's own download page"),
    ("drivers.source_url.", "The https address of the pinned build, on the page the driver is published from"),
    ("drivers.source_sha256.", "The SHA-256 of the pinned build, as 64 hexadecimal digits"),
];

pub static ADDONS_TOOLTIPS: [(&str, &str); 11] = [
    ("addons.support_official", "Officially supported"),
    ("addons.support_community", "Maintained by community developers"),
    ("addons.support_testing", "Newly contributed scripts, excluded from release builds"),
    ("addons.enabled_only", "Only show enabled add-ons. Un-check to see all installed add-ons."),
    ("addons.category_filter", "Filter add-ons by category"),
    ("addons.search", "Filter by add-on name, author and category"),
    ("addons.install", "Install an add-on from a .py file or a .zip of add-ons"),
    ("addons.refresh", "Scan the add-on folders again and read every add-on's own details"),
    ("addons.expand.", "Show or hide this add-on's details"),
    ("addons.remove.", "Disable this add-on and delete its files"),
    ("addons.install_python", "Open Settings ▸ Drivers, where the Python 3.13 driver is installed"),
];

pub static GET_EXTENSIONS_TOOLTIPS: [(&str, &str); 14] = [
    ("extensions.search", "Search Extensions"),
    ("extensions.type", "Show add-ons, themes or both"),
    ("extensions.use_filter", "Filter the listed extensions by their tags"),
    ("extensions.remote_url", "Repository URL"),
    ("extensions.access_token", "Personal access token for a repository that needs one"),
    ("extensions.use_sync_on_startup", "Allow Melyth to check for updates upon launch"),
    ("extensions.use_custom_directory", "Manually set the path for extensions to be stored"),
    ("extensions.custom_directory", "The directory where the repository's extensions are stored"),
    ("extensions.directory", "The directory where the repository's extensions are stored"),
    ("extensions.cleans_files_after_install", "Downloaded package files are deleted after installation"),
    ("extensions.source", "Select if the repository is in a user managed or system provided directory"),
    ("extensions.module", "Unique module identifier"),
    (OperatorId::EXTENSIONS_REPO_SYNC_ALL.idname(), "Download the listings of every enabled remote repository"),
    (OperatorId::EXTENSIONS_REPO_REFRESH_ALL.idname(), "Read every repository's installed extensions again"),
];
