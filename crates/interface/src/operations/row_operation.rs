pub const TEMPLATE_PREFIX: &str = "template.";
pub const ARRIVING_PREFIX: &str = "arriving.";
pub const MENU_PREFIX: &str = "menu.";
pub const POPOVER_PREFIX: &str = "popover.";
pub const CONTENTS_PREFIX: &str = "contents.";
pub const RAMP_ADD_SUFFIX: &str = ".add_stop";
pub const RAMP_REMOVE_SUFFIX: &str = ".remove_stop";
pub const FAMILY_SEPARATOR: char = '.';
pub const TEMPLATE_FAMILY: &str = "template";
pub const ARRIVING_FAMILY: &str = "arriving";
pub const MENU_FAMILY: &str = "menu";
pub const POPOVER_FAMILY: &str = "popover";
pub const CONTENTS_FAMILY: &str = "contents";
pub const RAMP_ADD_WORD: &str = "add_stop";
pub const RAMP_REMOVE_WORD: &str = "remove_stop";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RampEdit {
    AddStop,
    RemoveStop,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyframeEdit {
    Insert,
    Delete,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PanelTemplate {
    Action,
    ActiveToolName,
    ActiveToolSettings,
    AssetShelfPopover,
    BoneCollectionTree,
    CacheFile,
    CacheFileLayers,
    CacheFileTimeSettings,
    CacheFileVelocity,
    CollectionExporters,
    CollectionImporter,
    Collections,
    ColorPicker,
    ColorRamp,
    ColormanagedViewSettings,
    ConstraintHeader,
    Constraints,
    CurveMapping,
    Curveprofile,
    CustomProperties,
    EditorType,
    GreasePencilLayerTree,
    Header3dMode,
    EditModeSelection,
    PopoverGroup,
    ToolModeSettings,
    Histogram,
    Icon,
    IconView,
    Id,
    IdPreview,
    IdTabs,
    Image,
    ImageLayers,
    ImageSettings,
    ImageStereo3d,
    ImageViews,
    InputStatus,
    KeymapLines,
    KeymapPresets,
    KeymapSettings,
    LightLinkingCollection,
    LineStyleModifiers,
    Marker,
    Matrix,
    Metadata,
    Modifiers,
    Movieclip,
    MovieclipInformation,
    NodeInputs,
    NodeOperatorAssetRootItems,
    NodeOperatorRegistrationErrors,
    NodeView,
    Palette,
    Physics,
    PhysicsButtons,
    Preview,
    ReportsBanner,
    RigidBodyWorld,
    RunningJobs,
    Search,
    ShaderEffects,
    ShapeKeyTree,
    StatusInfo,
    StudioLights,
    StyleModules,
    TextureUser,
    Track,
    Transform,
    UvVertex,
    Vectorscope,
    VertexWeights,
    Waveform,
}

const TEMPLATES: [(PanelTemplate, &str); 73] = [
    (PanelTemplate::Id, "ID"),
    (PanelTemplate::IdPreview, "ID_preview"),
    (PanelTemplate::Action, "action"),
    (PanelTemplate::ActiveToolName, "active_tool_name"),
    (PanelTemplate::ActiveToolSettings, "active_tool_settings"),
    (PanelTemplate::PopoverGroup, "popover_group"),
    (PanelTemplate::ToolModeSettings, "tool_mode_settings"),
    (PanelTemplate::AssetShelfPopover, "asset_shelf_popover"),
    (PanelTemplate::BoneCollectionTree, "bone_collection_tree"),
    (PanelTemplate::CacheFile, "cache_file"),
    (PanelTemplate::CacheFileLayers, "cache_file_layers"),
    (PanelTemplate::CacheFileTimeSettings, "cache_file_time_settings"),
    (PanelTemplate::CacheFileVelocity, "cache_file_velocity"),
    (PanelTemplate::CollectionExporters, "collection_exporters"),
    (PanelTemplate::CollectionImporter, "collection_importer"),
    (PanelTemplate::Collections, "collections"),
    (PanelTemplate::ColorPicker, "color_picker"),
    (PanelTemplate::ColorRamp, "color_ramp"),
    (PanelTemplate::ColormanagedViewSettings, "colormanaged_view_settings"),
    (PanelTemplate::ConstraintHeader, "constraint_header"),
    (PanelTemplate::Constraints, "constraints"),
    (PanelTemplate::CurveMapping, "curve_mapping"),
    (PanelTemplate::Curveprofile, "curveprofile"),
    (PanelTemplate::CustomProperties, "custom_properties"),
    (PanelTemplate::GreasePencilLayerTree, "grease_pencil_layer_tree"),
    (PanelTemplate::EditModeSelection, "edit_mode_selection"),
    (PanelTemplate::Histogram, "histogram"),
    (PanelTemplate::Icon, "icon"),
    (PanelTemplate::IconView, "icon_view"),
    (PanelTemplate::Image, "image"),
    (PanelTemplate::ImageLayers, "image_layers"),
    (PanelTemplate::ImageSettings, "image_settings"),
    (PanelTemplate::ImageStereo3d, "image_stereo_3d"),
    (PanelTemplate::ImageViews, "image_views"),
    (PanelTemplate::KeymapLines, "keymap_lines"),
    (PanelTemplate::KeymapPresets, "keymap_presets"),
    (PanelTemplate::KeymapSettings, "keymap_settings"),
    (PanelTemplate::LightLinkingCollection, "light_linking_collection"),
    (PanelTemplate::LineStyleModifiers, "line_style_modifiers"),
    (PanelTemplate::Marker, "marker"),
    (PanelTemplate::Matrix, "matrix"),
    (PanelTemplate::Modifiers, "modifiers"),
    (PanelTemplate::Movieclip, "movieclip"),
    (PanelTemplate::MovieclipInformation, "movieclip_information"),
    (PanelTemplate::NodeInputs, "node_inputs"),
    (PanelTemplate::NodeOperatorAssetRootItems, "node_operator_asset_root_items"),
    (PanelTemplate::NodeOperatorRegistrationErrors, "node_operator_registration_errors"),
    (PanelTemplate::NodeView, "node_view"),
    (PanelTemplate::Palette, "palette"),
    (PanelTemplate::Physics, "physics"),
    (PanelTemplate::PhysicsButtons, "physics_buttons"),
    (PanelTemplate::Preview, "preview"),
    (PanelTemplate::RigidBodyWorld, "rigid_body_world"),
    (PanelTemplate::Search, "search"),
    (PanelTemplate::ShaderEffects, "shaderfx"),
    (PanelTemplate::ShapeKeyTree, "shape_key_tree"),
    (PanelTemplate::StudioLights, "studio_lights"),
    (PanelTemplate::StyleModules, "style_modules"),
    (PanelTemplate::TextureUser, "texture_user"),
    (PanelTemplate::Track, "track"),
    (PanelTemplate::Transform, "transform"),
    (PanelTemplate::UvVertex, "uv_vertex"),
    (PanelTemplate::Metadata, "metadata"),
    (PanelTemplate::Vectorscope, "vectorscope"),
    (PanelTemplate::VertexWeights, "vertex_weights"),
    (PanelTemplate::Waveform, "waveform"),
    (PanelTemplate::EditorType, "header"),
    (PanelTemplate::Header3dMode, "header_3D_mode"),
    (PanelTemplate::IdTabs, "ID_tabs"),
    (PanelTemplate::InputStatus, "input_status"),
    (PanelTemplate::ReportsBanner, "reports_banner"),
    (PanelTemplate::RunningJobs, "running_jobs"),
    (PanelTemplate::StatusInfo, "status_info"),
];

const ARRIVING_TEMPLATES: [(PanelTemplate, &str); 5] = [
    (PanelTemplate::CollectionImporter, "#2300"),
    (PanelTemplate::Icon, "#2300"),
    (PanelTemplate::ImageStereo3d, "#2300"),
    (PanelTemplate::LightLinkingCollection, "#2300"),
    (PanelTemplate::NodeOperatorRegistrationErrors, "#156"),
];

impl PanelTemplate {
    pub fn arrival(self) -> Option<&'static str> {
        ARRIVING_TEMPLATES.iter().find(|(template, _)| *template == self).map(|(_, arrival)| *arrival)
    }

    pub fn name(self) -> &'static str {
        TEMPLATES.iter().find(|(template, _)| *template == self).map_or("", |(_, name)| name)
    }

    pub fn named(name: &str) -> Option<PanelTemplate> {
        TEMPLATES.iter().find(|(_, listed)| *listed == name).map(|(template, _)| *template)
    }
}

const APP_WINDOW_OPERATIONS: [&str; 86] = [
    "about.copy_version",
    "addons.disable",
    "addons.documentation",
    "addons.duplicate_first_folder",
    "addons.duplicate_second_folder",
    "addons.enable",
    "addons.expand",
    "addons.install",
    "addons.install_python",
    "addons.refresh",
    "addons.remove",
    "addons.tracker",
    "banner.open_info_log",
    "check.again",
    "check.done",
    "check.stop",
    "dialog.cancel",
    "dialog.confirm",
    "drivers.install",
    "drivers.install_cancelled",
    "drivers.install_confirmed",
    "drivers.instructions",
    "drivers.locate",
    "drivers.refresh",
    "drivers.remove",
    "drivers.uninstall",
    "extensions.continue_offline",
    "extensions.package_details",
    "extensions.package_hide",
    "extensions.package_mark",
    "extensions.package_show",
    "extensions.package_theme_clear",
    "extensions.package_theme_set",
    "extensions.package_unmark",
    "extensions.package_website",
    "extensions.repository_activate",
    "extensions.repository_add_local",
    "extensions.repository_add_remote",
    "extensions.repository_remove",
    "extensions.repository_remove_with_files",
    "extensions.visit_platform",
    "file_paths.choose.file_paths.animation_player",
    "file_paths.choose.file_paths.fonts",
    "file_paths.choose.file_paths.image_editor",
    "file_paths.choose.file_paths.render_cache",
    "file_paths.choose.file_paths.render_output",
    "file_paths.choose.file_paths.temporary_files",
    "file_paths.choose.file_paths.textures",
    "file_paths.script_directory_add",
    "file_paths.script_directory_remove",
    "general.client.allow",
    "general.client.disconnect",
    "general.copy.claude_code",
    "general.copy.mcp_config",
    "general.new_token",
    "general.show_log_in_finder",
    "general.show_token_in_finder",
    "gltf.install_gltfpack",
    "interface.clear_recent_searches",
    "keymap.export",
    "keymap.import",
    "keymap.open",
    "keymap.record",
    "keymap.reset_all",
    "keymap.restore",
    "lights.save_as_studio_light",
    "player.key",
    "player.key.shift",
    "preferences.save",
    "preferences.section",
    "proposal.add",
    "proposal.dismiss",
    "quadriflow.cancel",
    "quadriflow.confirm",
    "question.allow",
    "question.deny",
    "save_and_load.excluded_auto_run_path_add",
    "save_and_load.excluded_auto_run_path_remove",
    "search.result",
    "studio_light.choose",
    "studio_light.open",
    "welcome.new",
    "welcome.open",
    "welcome.recent",
    "welcome.recover",
    "window.close",
];

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AppWindowOperation {
    index: u16,
    argument: Option<String>,
}

const fn operation_index(name: &'static str) -> u16 {
    let mut index = 0;

    while index < APP_WINDOW_OPERATIONS.len() {
        if same_text(APP_WINDOW_OPERATIONS[index], name) {
            return index as u16;
        }

        index += 1;
    }

    panic!("an app-window operation is named in APP_WINDOW_OPERATIONS");
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AppWindowOperationName {
    index: u16,
}

impl AppWindowOperationName {
    pub const fn of(name: &'static str) -> AppWindowOperationName {
        AppWindowOperationName { index: operation_index(name) }
    }

    pub fn operation(self) -> AppWindowOperation {
        AppWindowOperation { index: self.index, argument: None }
    }

    pub fn with_argument(self, argument: impl Into<String>) -> AppWindowOperation {
        AppWindowOperation { index: self.index, argument: Some(argument.into()) }
    }
}

impl AppWindowOperation {
    pub const fn constant(name: &'static str) -> AppWindowOperation {
        AppWindowOperation { index: operation_index(name), argument: None }
    }

    pub fn with_argument(&self, argument: impl Into<String>) -> AppWindowOperation {
        AppWindowOperation { index: self.index, argument: Some(argument.into()) }
    }

    pub fn named(control_id: &str) -> Option<AppWindowOperation> {
        let mut end = control_id.len();

        loop {
            let candidate = &control_id[..end];

            if let Ok(index) = APP_WINDOW_OPERATIONS.binary_search(&candidate) {
                let rest = control_id[end..].strip_prefix('.').unwrap_or_default();
                let argument = (!rest.is_empty()).then(|| rest.to_owned());

                return Some(AppWindowOperation { index: u16::try_from(index).ok()?, argument });
            }

            end = candidate.rfind('.')?;
        }
    }

    pub fn name(&self) -> &'static str {
        APP_WINDOW_OPERATIONS.get(usize::from(self.index)).copied().unwrap_or_default()
    }

    pub fn argument(&self) -> Option<&str> {
        self.argument.as_deref()
    }

    pub fn is(&self, name: AppWindowOperationName) -> bool {
        self.index == name.index
    }
}

const fn same_text(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());

    if left.len() != right.len() {
        return false;
    }

    let mut index = 0;

    while index < left.len() {
        if left[index] != right[index] {
            return false;
        }

        index += 1;
    }

    true
}
