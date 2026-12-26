use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_field::ImageField;
use crate::region::annotation_rows::is_annotation_row_path;
use crate::region::mask_panel_rows::MASK_PATH_PREFIX;
use crate::viewport_chrome::chrome_command::ChromeCommand;
use melyth_action_values::grease_pencil::tool::uv::UvSelectMode;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::rigging::preferences::defaults::local_unpacking;
use melyth_action_values::rigging::preferences::defaults::one_tile;
use melyth_actions::data::data_actions::data_action::DataAction;
use melyth_actions::media_action::MediaAction;
use melyth_actions::mesh::mesh_data_actions::mesh_data_action::MeshDataAction;
use melyth_actions::mesh::mesh_select_actions::mesh_select_action::MeshSelectAction;
use melyth_actions_core::uv::uv_action::UvAction;
use std::collections::BTreeSet;

use crate::hit_path::hit_list::HitList;
use crate::hit_path::region_event::{KeyModifiers, RegionCommand};
use crate::interface_widgets::hit_lookup::find_target_with_control;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::area_drag::{AreaDrag, AreaDragStep};
use melyth_interface_draw::point_rect::PointRect;

use crate::image_editor::engine_request::{ImageEditorCommand, RequestArgument};
use crate::image_editor::image_area_settings::{
    ImageAreaSettings, ScopeChannel, ShownChannels, SidebarTab, UvEdgeDisplay, ViewEditorTool,
};
use crate::image_editor::image_editor_controls::{
    GIZMO_MENU, ImageEditorPress, OVERLAY_MENU, PROPORTIONAL_MENU, SCULPT_OPTIONS, SNAP_MENU,
};
use crate::image_editor::image_editor_shown::{
    GeneratedKindShown, StereoFormatShown, StretchKindShown, WaveformModeShown,
};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::image_editor_snapshot::UvSelectModeShown;
use crate::image_editor::image_setting_change::{ImageSetting, image_settings_action};
use crate::image_editor::image_tool_field::ImageToolField;
use crate::image_editor::image_view_actions::{ImageViewAction, apply_view_action};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::mask_editor_tools::MaskEditorTool;
use crate::image_editor::mask_widget_commands::{mask_field_commands, mask_press_commands};
use crate::image_editor::paint_header_layout::paint_row_of;
use crate::image_editor::popover_layout::{NewImageDraft, OpenPopover, PopoverKind};
use crate::image_editor::sidebar_template_rows::uv_coordinate_scale;
use crate::image_editor::uv_editor_tools::{OneShotSelect, UvEditorTool};
use melyth_action_values::document::preferences::mapping_edits::{CurveMappingEdit, CurveMappingOwner};
use melyth_action_values::grease_pencil::image::data::GeneratedImageType;
use melyth_action_values::grease_pencil::image::views::ImageStereoFormat;
use melyth_action_values::grease_pencil::stereo_formats::Stereo3dDisplay;
use melyth_action_values::video_editing::media_driver_kind::DriverKind;
use melyth_actions::data::FileAction;
use melyth_actions::interface::InterfaceAction;
use melyth_actions::operator_ids::Action;
use melyth_actions_core::uv::uv_action::{UvSculptFalloff, UvSculptRelax};
use melyth_foundation::interface_draw_list::field_reflect::FieldReflect;
use melyth_foundation::mesh::ElementKind;
use melyth_screen_values::image_view_geometry::image_grid_lines::ImageGridShape;
use melyth_screen_values::image_view_geometry::image_grid_lines::{SUBDIVISION_LIMITS, TILE_LIMITS};
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

pub const WIDGET_GESTURE_BASE: u64 = 5 << 46;

pub struct WidgetCommandContext<'context> {
    pub settings: &'context mut ImageAreaSettings,
    pub snapshot: &'context ImageEditorSnapshot,
    pub closed_panels: &'context mut BTreeSet<String>,
    pub transform: &'context ImageViewTransform,
    pub uv_vertex_sent: &'context mut Option<(u64, usize, f64)>,
    pub popover: &'context mut Option<OpenPopover>,
    pub hits: &'context HitList,
    pub modifiers: KeyModifiers,
}

fn engine(command: ImageEditorCommand) -> Vec<RegionCommand> {
    vec![RegionCommand::RunOperator { operation: command.into() }]
}

fn apply(action: Action) -> Vec<RegionCommand> {
    engine(ImageEditorCommand::Apply(Box::new(action)))
}

fn file(action: FileAction) -> Vec<RegionCommand> {
    apply(Action::File(action))
}

fn interface(action: InterfaceAction) -> Vec<RegionCommand> {
    apply(Action::Interface(action))
}

fn chosen_value<Chosen: FieldReflect>(identifier: &str) -> Option<Chosen> {
    Chosen::from_shown(&ShownValue::Choice(identifier.to_owned()))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum SculptSetting {
    Size(u32),
    Strength(f32),
    Falloff(UvSculptFalloff),
    RelaxMethod(UvSculptRelax),
    LockBorders(bool),
    AllIslands(bool),
}

fn tool_setting(field: ImageToolField, setting: impl Into<RequestArgument>) -> Vec<RegionCommand> {
    engine(ImageEditorCommand::SetToolSetting { field, setting: setting.into() })
}

fn uv_select_mode_of(mode: UvSelectModeShown) -> UvSelectMode {
    match mode {
        UvSelectModeShown::Vertex => UvSelectMode::Vertex,
        UvSelectModeShown::Edge => UvSelectMode::Edge,
        UvSelectModeShown::Face => UvSelectMode::Face,
    }
}

fn element_kind_of(mode: UvSelectModeShown) -> ElementKind {
    match mode {
        UvSelectModeShown::Vertex => ElementKind::Vertex,
        UvSelectModeShown::Edge => ElementKind::Edge,
        UvSelectModeShown::Face => ElementKind::Face,
    }
}

fn widget_gesture(gesture: Option<u64>) -> Option<u64> {
    gesture.map(|gesture| WIDGET_GESTURE_BASE + gesture)
}

fn image_settings(context: &WidgetCommandContext<'_>, setting: ImageSetting) -> Vec<RegionCommand> {
    let Some(image) = context.settings.image else { return Vec::new() };

    file(image_settings_action(image, setting))
}

fn chosen_image_settings<Chosen: FieldReflect>(
    context: &WidgetCommandContext<'_>,
    identifier: &str,
    setting: impl FnOnce(Chosen) -> ImageSetting,
) -> Vec<RegionCommand> {
    chosen_value(identifier).map_or_else(Vec::new, |chosen| image_settings(context, setting(chosen)))
}

fn sculpt_setting(setting: SculptSetting, gesture: Option<u64>) -> Vec<RegionCommand> {
    let (mut size, mut strength, mut falloff, mut relax_method, mut lock_borders, mut all_islands) =
        (None, None, None, None, None, None);

    match setting {
        SculptSetting::Size(chosen) => size = Some(chosen),
        SculptSetting::Strength(chosen) => strength = Some(chosen),
        SculptSetting::Falloff(chosen) => falloff = Some(chosen),
        SculptSetting::RelaxMethod(chosen) => relax_method = Some(chosen),
        SculptSetting::LockBorders(chosen) => lock_borders = Some(chosen),
        SculptSetting::AllIslands(chosen) => all_islands = Some(chosen),
    }

    let gesture = widget_gesture(gesture);

    apply(Action::Uv(UvAction::SetSculptSettings {
        size,
        strength,
        falloff,
        lock_borders,
        all_islands,
        relax_method,
        laplacian: None,
        gesture,
    }))
}

fn open_popover(context: &mut WidgetCommandContext<'_>, kind: PopoverKind, control_id: &str) {
    let anchor = find_target_with_control(context.hits, control_id)
        .map_or(PointRect::new(0.0, 0.0, 0.0, 0.0), |target| target.rect);

    *context.popover = match context.popover.take() {
        Some(open) if open.kind == kind => None,
        _ => Some(OpenPopover { kind, anchor }),
    };
}

pub fn open_new_image_dialog(popover: &mut Option<OpenPopover>) {
    *popover = Some(OpenPopover {
        kind: PopoverKind::NewImage(NewImageDraft::default()),
        anchor: PointRect::new(0.0, 0.0, 0.0, 0.0),
    });
}

pub fn open_resize_dialog(popover: &mut Option<OpenPopover>, snapshot: &ImageEditorSnapshot) {
    let Some(picture) = &snapshot.picture else { return };

    *popover = Some(OpenPopover {
        kind: PopoverKind::ResizeImage {
            image: picture.image,
            size_pixels: [picture.width_pixels, picture.height_pixels],
        },
        anchor: PointRect::new(0.0, 0.0, 0.0, 0.0),
    });
}

fn draft_of(popover: &mut Option<OpenPopover>) -> Option<&mut NewImageDraft> {
    match popover {
        Some(OpenPopover { kind: PopoverKind::NewImage(draft), .. }) => Some(draft),
        _ => None,
    }
}

fn confirm_dialog(context: &mut WidgetCommandContext<'_>) -> Vec<RegionCommand> {
    let Some(open) = context.popover.take() else { return Vec::new() };

    match open.kind {
        PopoverKind::NewImage(draft) => {
            let Some(generated_type) = chosen_value::<GeneratedImageType>(draft.kind.identifier()) else {
                return Vec::new();
            };

            file(FileAction::NewImage {
                name: Some(draft.name),
                width: draft.width_pixels,
                height: draft.height_pixels,
                color: draft.colour,
                alpha: draft.has_alpha,
                generated_type,
                float: draft.is_float,
                tiled: draft.is_tiled,
            })
        }
        PopoverKind::ResizeImage { image, size_pixels } => file(FileAction::ResizeImage { image, size: size_pixels }),
        _ => Vec::new(),
    }
}

fn translate_uv_vertex(
    context: &mut WidgetCommandContext<'_>,
    axis: usize,
    wanted: f64,
    gesture: Option<u64>,
) -> Vec<RegionCommand> {
    let Some(median) = context.snapshot.selected_uv_median() else { return Vec::new() };

    let scale = uv_coordinate_scale(context.snapshot, context.settings)[axis];
    let shown = f64::from(median[axis]) * scale;
    let previous = match (*context.uv_vertex_sent, gesture) {
        (Some((sent_gesture, sent_axis, sent)), Some(gesture)) if sent_gesture == gesture && sent_axis == axis => sent,
        _ => shown,
    };
    let step = (wanted - previous) / scale;

    *context.uv_vertex_sent = gesture.map(|gesture| (gesture, axis, wanted));

    let offset = if axis == 0 { [step as f32, 0.0] } else { [0.0, step as f32] };
    let gesture = widget_gesture(gesture);

    apply(Action::Uv(UvAction::Transform {
        translate: Some(offset),
        rotate: None,
        scale: None,
        shear: None,
        clip_to_bounds: None,
        live_unwrap: None,
        pivot: None,
        gesture,
    }))
}

fn set_display_aspect(context: &WidgetCommandContext<'_>, axis: usize, wanted: f64) -> Vec<RegionCommand> {
    let Some(picture) = context.snapshot.picture.as_ref() else { return Vec::new() };

    let mut aspect = picture.display_aspect;

    aspect[axis] = wanted as f32;

    file(image_settings_action(picture.image, ImageSetting::DisplayAspect(aspect)))
}

fn real_of(shown: &ShownValue) -> Option<f64> {
    match shown {
        ShownValue::Real(real) => Some(*real),
        ShownValue::Whole(whole) => Some(*whole as f64),
        _ => None,
    }
}

fn whole_in(wanted: f64, limits: (i64, i64)) -> i64 {
    (wanted.round() as i64).clamp(limits.0, limits.1)
}

fn stereo_request(
    context: &WidgetCommandContext<'_>,
    change: impl FnOnce(&mut StereoFormatShown),
) -> Vec<RegionCommand> {
    let (Some(image), Some(details)) = (context.settings.image, context.snapshot.details.as_ref()) else {
        return Vec::new();
    };

    let mut stereo = details.multiview.stereo.clone();

    change(&mut stereo);

    let (Some(display_mode), Some(anaglyph_type), Some(interlace_type)) =
        (chosen_value(&stereo.display_mode), chosen_value(&stereo.anaglyph_type), chosen_value(&stereo.interlace_type))
    else {
        return Vec::new();
    };

    let format = ImageStereoFormat {
        display: Stereo3dDisplay {
            display_mode,
            anaglyph_type,
            interlace_type,
            use_interlace_swap: stereo.uses_interlace_swap,
            use_sidebyside_crosseyed: stereo.uses_crosseyed,
        },
        use_squeezed_frame: stereo.uses_squeezed_frame,
    };

    file(image_settings_action(image, ImageSetting::Stereo3dFormat(format)))
}

fn multiview_choice(
    context: &WidgetCommandContext<'_>,
    field: ImageField,
    identifier: &str,
) -> Option<Vec<RegionCommand>> {
    let chosen = identifier.to_owned();
    let commands = match field {
        ImageField::ViewsFormat => chosen_image_settings(context, &chosen, ImageSetting::ViewsFormat),
        ImageField::StereoDisplayMode => stereo_request(context, |stereo| stereo.display_mode = chosen),
        ImageField::StereoAnaglyph => stereo_request(context, |stereo| stereo.anaglyph_type = chosen),
        ImageField::StereoInterlace => stereo_request(context, |stereo| stereo.interlace_type = chosen),
        _ => return None,
    };

    Some(commands)
}

fn multiview_flag(context: &WidgetCommandContext<'_>, field: ImageField, flag: bool) -> Option<Vec<RegionCommand>> {
    let commands = match field {
        ImageField::UseMultiview => image_settings(context, ImageSetting::UseMultiview(flag)),
        ImageField::StereoInterlaceSwap => stereo_request(context, |stereo| stereo.uses_interlace_swap = flag),
        ImageField::StereoCrosseyed => stereo_request(context, |stereo| stereo.uses_crosseyed = flag),
        ImageField::StereoSqueezed => stereo_request(context, |stereo| stereo.uses_squeezed_frame = flag),
        _ => return None,
    };

    Some(commands)
}

fn local_choice(settings: &mut ImageAreaSettings, field: ImageField, identifier: &str) -> bool {
    match field {
        ImageField::ModeMenu => {
            settings.chosen_mode = ImageEditorMode::from_identifier(identifier).or(settings.chosen_mode)
        }
        ImageField::DisplayChannels => {
            settings.channels = ShownChannels::from_identifier(identifier).unwrap_or(settings.channels)
        }
        ImageField::SidebarTab => {
            settings.sidebar_tab = SidebarTab::from_identifier(identifier).or(settings.sidebar_tab)
        }
        ImageField::OverlayGridShape => {
            settings.grid_shape = ImageGridShape::from_identifier(identifier).unwrap_or(settings.grid_shape)
        }
        ImageField::OverlayEdgeDisplay => {
            settings.edge_display = UvEdgeDisplay::from_identifier(identifier).unwrap_or(settings.edge_display)
        }
        ImageField::OverlayStretchKind => {
            settings.stretch_kind = if identifier == StretchKindShown::Area.identifier() {
                StretchKindShown::Area
            } else {
                StretchKindShown::Angle
            };
        }
        ImageField::ToolSelectMode => {
            settings.uv_tool_select_mode = chosen_value(identifier).unwrap_or(settings.uv_tool_select_mode);
        }
        ImageField::HistogramMode => {
            settings.histogram_mode = ScopeChannel::from_identifier(identifier).unwrap_or(settings.histogram_mode)
        }
        ImageField::SampleLineMode => {
            settings.sample_line_mode = ScopeChannel::from_identifier(identifier).unwrap_or(settings.sample_line_mode)
        }
        ImageField::WaveformMode => {
            settings.waveform_mode = WaveformModeShown::from_identifier(identifier).unwrap_or(settings.waveform_mode)
        }
        _ => return false,
    }

    true
}

fn pick_tool(context: &mut WidgetCommandContext<'_>, title: &str) -> Vec<RegionCommand> {
    let snapshot = context.snapshot;

    if snapshot.is_uv_editor {
        if let Some(tool) = UvEditorTool::from_title(title) {
            context.settings.uv_tool = tool;
            context.settings.one_shot_select = OneShotSelect::None;
        }

        return Vec::new();
    }

    match context.settings.mode(snapshot.in_texture_paint) {
        ImageEditorMode::Paint => vec![RegionCommand::RunOperator {
            operation: ChromeCommand::ActivateTool { title: title.to_owned() }.into(),
        }],
        ImageEditorMode::Mask => {
            if let Some(tool) = MaskEditorTool::from_title(title) {
                context.settings.mask_tool = tool;
            }

            Vec::new()
        }
        ImageEditorMode::View => {
            if let Some(tool) = ViewEditorTool::from_title(title) {
                context.settings.view_tool = tool;
            }

            Vec::new()
        }
    }
}

fn pick_from_group(context: &mut WidgetCommandContext<'_>, head: &str, title: &str) -> Vec<RegionCommand> {
    let remembered = &mut context.settings.remembered_tools;

    remembered.retain(|(group, _)| group != head);
    remembered.push((head.to_owned(), title.to_owned()));

    pick_tool(context, title)
}

fn translate_choice(context: &mut WidgetCommandContext<'_>, field: ImageField, identifier: &str) -> Vec<RegionCommand> {
    if local_choice(context.settings, field, identifier) {
        return Vec::new();
    }
    if let Some(commands) = multiview_choice(context, field, identifier) {
        return commands;
    }

    match field {
        ImageField::ImageBrowse => {
            let image = identifier.parse::<u64>().ok().filter(|image| context.snapshot.image_named(*image).is_some());

            if image.is_some() {
                context.settings.show_image(image);
            }

            Vec::new()
        }
        ImageField::UvSelectMode => UvSelectModeShown::from_identifier(identifier).map_or_else(Vec::new, |shown| {
            apply(Action::Uv(UvAction::SetSelectMode { mode: uv_select_mode_of(shown) }))
        }),
        ImageField::StickySelect => tool_setting(ImageToolField::UvSticky, identifier),
        ImageField::PivotPoint => tool_setting(ImageToolField::PivotPoint, identifier),
        ImageField::ProportionalFalloff => tool_setting(ImageToolField::ProportionalEditFalloff, identifier),
        ImageField::SnapBase => tool_setting(ImageToolField::SnapTarget, identifier),
        ImageField::UvMap => {
            apply(Action::MeshData(MeshDataAction::SetUvMap { part: None, name: identifier.to_owned(), render: false }))
        }
        ImageField::SculptFalloff => chosen_value(identifier)
            .map_or_else(Vec::new, |falloff| sculpt_setting(SculptSetting::Falloff(falloff), None)),
        ImageField::SculptRelaxMethod => chosen_value(identifier)
            .map_or_else(Vec::new, |relax| sculpt_setting(SculptSetting::RelaxMethod(relax), None)),
        ImageField::NewImageKind => {
            if let (Some(draft), Some(kind)) =
                (draft_of(context.popover), GeneratedKindShown::from_identifier(identifier))
            {
                draft.kind = kind;
            }

            Vec::new()
        }
        ImageField::ImageSource => chosen_image_settings(context, identifier, ImageSetting::Source),
        ImageField::GeneratedKind => chosen_image_settings(context, identifier, ImageSetting::GeneratedType),
        ImageField::ColourSpace => image_settings(context, ImageSetting::ColourSpace(identifier.to_owned())),
        ImageField::AlphaMode => chosen_image_settings(context, identifier, ImageSetting::AlphaMode),
        ImageField::RenderSlotMenu => identifier
            .parse::<usize>()
            .map_or_else(|_| Vec::new(), |index| interface(InterfaceAction::SetRenderSlot { index, name: None })),
        ImageField::RenderPassMenu => interface(InterfaceAction::SetRenderPass { name: identifier.to_owned() }),
        ImageField::RenderViewMenu => {
            interface(InterfaceAction::ShowRenderView { view: identifier.to_owned(), stereo_3d: false, image: None })
        }
        ImageField::ImageViewMenu => interface(InterfaceAction::ShowRenderView {
            view: identifier.to_owned(),
            stereo_3d: false,
            image: context.settings.image,
        }),
        _ => Vec::new(),
    }
}

fn local_flag(settings: &mut ImageAreaSettings, field: ImageField, flag: bool) -> bool {
    match field {
        ImageField::Pin => settings.is_pinned = flag,
        ImageField::ShowGizmo => settings.shows_gizmo = flag,
        ImageField::ShowOverlays => settings.shows_overlays = flag,
        ImageField::ShowRepeat => settings.shows_repeat = flag,
        ImageField::ShowPixelCoordinates => settings.shows_pixel_coordinates = flag,
        ImageField::OverlayShowGrid => settings.shows_grid = flag,
        ImageField::OverlayShowGridOverImage => settings.grid_over_image = flag,
        ImageField::OverlayShowFaces => settings.shows_faces = flag,
        ImageField::OverlayShowModifiedEdges => settings.shows_modified_edges = flag,
        ImageField::OverlayShowStretch => settings.shows_stretch = flag,
        ImageField::OverlayShowUv => settings.shows_uv = flag,
        ImageField::OverlayShowMetadata => settings.shows_metadata = flag,
        ImageField::OverlayShowTextInfo => settings.shows_text_info = flag,
        ImageField::OverlayShowRenderRegion => settings.shows_render_region = flag,
        ImageField::GizmoShowNavigate => settings.shows_navigate_gizmo = flag,
        ImageField::GizmoShowActiveNode => settings.shows_active_node_gizmo = flag,
        ImageField::HistogramLine => settings.shows_histogram_line = flag,
        ImageField::SampleLineLine => settings.shows_sample_line_line = flag,
        ImageField::ScopeFullSample => settings.scopes_full_resolution = flag,
        _ => return false,
    }

    true
}

fn translate_flag(context: &mut WidgetCommandContext<'_>, field: ImageField, flag: bool) -> Vec<RegionCommand> {
    if local_flag(context.settings, field, flag) {
        return Vec::new();
    }
    if let Some(commands) = multiview_flag(context, field, flag) {
        return commands;
    }

    match field {
        ImageField::SyncSelect => tool_setting(ImageToolField::UvSyncSelect, flag),
        ImageField::SelectIsland => tool_setting(ImageToolField::UvSelectIsland, flag),
        ImageField::UseSnap => tool_setting(ImageToolField::UvUseSnap, flag),
        ImageField::ProportionalEdit => tool_setting(ImageToolField::UseProportionalEdit, flag),
        ImageField::ProportionalConnected => tool_setting(ImageToolField::UseProportionalConnected, flag),
        ImageField::SnapTargetIncrement | ImageField::SnapTargetGrid => {
            let (own, other) = if field == ImageField::SnapTargetIncrement {
                (ImageToolField::UvSnapIncrement, ImageToolField::UvSnapGrid)
            } else {
                (ImageToolField::UvSnapGrid, ImageToolField::UvSnapIncrement)
            };
            let mut commands = tool_setting(own, flag);

            if flag {
                commands.extend(tool_setting(other, false));
            }

            commands
        }
        ImageField::SnapTargetVertex => tool_setting(ImageToolField::UvSnapVertex, flag),
        ImageField::SnapAffectMove => tool_setting(ImageToolField::UseSnapTranslate, flag),
        ImageField::SnapAffectRotate => tool_setting(ImageToolField::UseSnapRotate, flag),
        ImageField::SnapAffectScale => tool_setting(ImageToolField::UseSnapScale, flag),
        ImageField::SculptLockBorders => sculpt_setting(SculptSetting::LockBorders(flag), None),
        ImageField::SculptAllIslands => sculpt_setting(SculptSetting::AllIslands(flag), None),
        ImageField::NewImageAlpha | ImageField::NewImageFloat | ImageField::NewImageTiled => {
            if let Some(draft) = draft_of(context.popover) {
                match field {
                    ImageField::NewImageAlpha => draft.has_alpha = flag,
                    ImageField::NewImageFloat => draft.is_float = flag,
                    _ => draft.is_tiled = flag,
                }
            }

            Vec::new()
        }
        ImageField::GeneratedFloat => image_settings(context, ImageSetting::GeneratedFloat(flag)),
        ImageField::AnimatedCyclic => image_settings(context, ImageSetting::UseCyclic(flag)),
        ImageField::AnimatedAutoRefresh => image_settings(context, ImageSetting::UseAutoRefresh(flag)),
        ImageField::AnimatedDeinterlace => image_settings(context, ImageSetting::UseDeinterlace(flag)),
        ImageField::HalfPrecision => image_settings(context, ImageSetting::UseHalfPrecision(flag)),
        ImageField::ViewAsRender => image_settings(context, ImageSetting::UseViewAsRender(flag)),
        _ => Vec::new(),
    }
}

fn local_number(settings: &mut ImageAreaSettings, field: ImageField, wanted: f64) -> bool {
    let factor = wanted.clamp(0.0, 1.0) as f32;

    match field {
        ImageField::OverlaySubdivisionsX => settings.grid_subdivisions[0] = whole_in(wanted, SUBDIVISION_LIMITS),
        ImageField::OverlaySubdivisionsY => settings.grid_subdivisions[1] = whole_in(wanted, SUBDIVISION_LIMITS),
        ImageField::OverlayTilesX => settings.tile_grid[0] = whole_in(wanted, TILE_LIMITS),
        ImageField::OverlayTilesY => settings.tile_grid[1] = whole_in(wanted, TILE_LIMITS),
        ImageField::OverlayStretchOpacity => settings.stretch_opacity = factor,
        ImageField::OverlayPassepartout => settings.passepartout_alpha = factor,
        ImageField::OverlayUvOpacity => settings.uv_opacity = factor,
        ImageField::OverlayUvFaceOpacity => settings.uv_face_opacity = factor,
        ImageField::OverlayUvEdgeOpacity => settings.uv_edge_opacity = factor,
        ImageField::ToolCircleRadius => settings.uv_circle_radius_pixels = wanted.round().max(1.0),
        ImageField::WaveformAlpha => settings.waveform_alpha = factor,
        ImageField::VectorscopeAlpha => settings.vectorscope_alpha = factor,
        ImageField::ScopeAccuracy => settings.scope_accuracy_percent = wanted.clamp(0.0, 100.0) as f32,
        ImageField::SampleSize => settings.sample_size = wanted.round().clamp(1.0, 128.0) as u32,
        _ => return false,
    }

    true
}

fn set_dialog_size(popover: &mut Option<OpenPopover>, field: ImageField, wanted: f64) {
    let pixels = wanted.round().max(1.0) as u32;

    match popover {
        Some(OpenPopover { kind: PopoverKind::NewImage(draft), .. }) => match field {
            ImageField::NewImageWidth => draft.width_pixels = pixels,
            ImageField::NewImageHeight => draft.height_pixels = pixels,
            _ => {}
        },
        Some(OpenPopover { kind: PopoverKind::ResizeImage { size_pixels, .. }, .. }) => match field {
            ImageField::ResizeWidth => size_pixels[0] = pixels,
            ImageField::ResizeHeight => size_pixels[1] = pixels,
            _ => {}
        },
        _ => {}
    }
}

fn translate_number(
    context: &mut WidgetCommandContext<'_>,
    field: ImageField,
    wanted: f64,
    gesture: Option<u64>,
) -> Vec<RegionCommand> {
    if local_number(context.settings, field, wanted) {
        return Vec::new();
    }

    let scale = uv_coordinate_scale(context.snapshot, context.settings);
    let whole = wanted.round().max(0.0) as u32;
    let signed = i32::try_from(whole).unwrap_or(i32::MAX);

    match field {
        ImageField::UvVertexX => translate_uv_vertex(context, 0, wanted, gesture),
        ImageField::UvVertexY => translate_uv_vertex(context, 1, wanted, gesture),
        ImageField::UvCursorX => {
            context.settings.uv_cursor[0] = (wanted / scale[0]) as f32;
            Vec::new()
        }
        ImageField::UvCursorY => {
            context.settings.uv_cursor[1] = (wanted / scale[1]) as f32;
            Vec::new()
        }
        ImageField::DisplayAspectX => set_display_aspect(context, 0, wanted),
        ImageField::DisplayAspectY => set_display_aspect(context, 1, wanted),
        ImageField::SculptSize => sculpt_setting(SculptSetting::Size(wanted.round().max(1.0) as u32), gesture),
        ImageField::SculptStrength => sculpt_setting(SculptSetting::Strength(wanted.clamp(0.0, 1.0) as f32), gesture),
        ImageField::NewImageWidth | ImageField::NewImageHeight | ImageField::ResizeWidth | ImageField::ResizeHeight => {
            set_dialog_size(context.popover, field, wanted);
            Vec::new()
        }
        ImageField::GeneratedWidth => image_settings(context, ImageSetting::GeneratedWidth(whole.max(1))),
        ImageField::GeneratedHeight => image_settings(context, ImageSetting::GeneratedHeight(whole.max(1))),
        ImageField::SeamMargin => image_settings(context, ImageSetting::SeamMargin(signed)),
        ImageField::AnimatedFrames => image_settings(context, ImageSetting::FrameDuration(signed)),
        ImageField::AnimatedStart => image_settings(context, ImageSetting::FrameStart(signed)),
        ImageField::AnimatedOffset => image_settings(context, ImageSetting::FrameOffset(signed)),
        ImageField::SnapRotationIncrement => tool_setting(ImageToolField::UvSnapRotationIncrementDegrees, whole.max(1)),
        ImageField::SnapRotationPrecision => tool_setting(ImageToolField::UvSnapRotationPrecisionDegrees, whole.max(1)),
        ImageField::ProportionalSize => {
            let (smallest, largest) = PROPORTIONAL_SIZE_LIMITS;

            tool_setting(ImageToolField::ProportionalSize, wanted.clamp(smallest, largest))
        }
        _ => Vec::new(),
    }
}

fn translate_text(context: &mut WidgetCommandContext<'_>, field: ImageField, text: String) -> Vec<RegionCommand> {
    match field {
        ImageField::ImageName => image_settings(context, ImageSetting::Name(text)),
        ImageField::ImageFilepath => image_settings(context, ImageSetting::Filepath(text)),
        ImageField::NewImageName => {
            if let Some(draft) = draft_of(context.popover) {
                draft.name = text;
            }

            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn image_operator(context: &mut WidgetCommandContext<'_>, press: &ImageEditorPress) -> Option<Vec<RegionCommand>> {
    let image = context.settings.image?;
    let details = context.snapshot.details.as_ref();

    let commands = match press {
        ImageEditorPress::TileRow(index) => {
            let index = usize::try_from(*index).unwrap_or(usize::MAX);

            file(FileAction::SetActiveImageTile { image, index, label: None })
        }
        ImageEditorPress::PackToggle if details.is_some_and(|found| found.is_packed) => {
            file(FileAction::UnpackImage { image, method: local_unpacking() })
        }
        ImageEditorPress::PackToggle => file(FileAction::PackImage { image }),
        ImageEditorPress::Reload => file(FileAction::ReloadImage { image }),
        ImageEditorPress::Save => file(FileAction::SaveImage { image }),
        ImageEditorPress::MatchMovieLength => {
            let frames = details.map_or(0, |found| found.animated.movie_frame_count);

            file(image_settings_action(image, ImageSetting::FrameDuration(i32::try_from(frames).unwrap_or(i32::MAX))))
        }
        ImageEditorPress::MovieDriverInstall => {
            apply(Action::Media(MediaAction::DriverInstall { driver: DriverKind::Ffmpeg, archive_path: String::new() }))
        }
        ImageEditorPress::TileAdd => {
            file(FileAction::AddImageTile { image, number: None, count: one_tile(), label: String::new(), fill: false })
        }
        ImageEditorPress::TileRemove => file(FileAction::RemoveImageTile { image }),
        ImageEditorPress::TileFill => file(FileAction::FillImageTile { image }),
        ImageEditorPress::ImageStereo => interface(InterfaceAction::ShowRenderView {
            view: String::new(),
            stereo_3d: !context.snapshot.views.shows_stereo,
            image: Some(image),
        }),
        _ => return None,
    };

    Some(commands)
}

fn edit_falloff_curve(context: &WidgetCommandContext<'_>, drag: &AreaDrag) -> Vec<RegionCommand> {
    let [x_min, y_min, x_max, y_max] = context.snapshot.uv_sculpt.falloff_view;
    let (width_units, height_units) = ((x_max - x_min).max(f32::EPSILON), (y_max - y_min).max(f32::EPSILON));
    let modifiers = context.modifiers;
    let edit = match drag.step {
        AreaDragStep::Press => CurveMappingEdit::Click {
            x: x_min + drag.x * width_units,
            y: y_max - drag.y * height_units,
            pixels_per_unit: [drag.width_points / width_units, drag.height_points / height_units],
            interface_scale: 1.0,
            inserts: modifiers.control || modifiers.command,
            extends: modifiers.shift,
        },
        AreaDragStep::Drag => CurveMappingEdit::DragSelection {
            x: (drag.x - drag.from_x) * width_units,
            y: -(drag.y - drag.from_y) * height_units,
            snaps: modifiers.control || modifiers.command,
            precise: modifiers.shift,
        },
        AreaDragStep::Release => return Vec::new(),
    };
    let gesture = Some(WIDGET_GESTURE_BASE + drag.gesture);

    apply(Action::Data(DataAction::EditCurveMapping { owner: CurveMappingOwner::UvSculpt, edit, gesture }))
}

fn translate_press(context: &mut WidgetCommandContext<'_>, operation: PressedOperation) -> Vec<RegionCommand> {
    let press = match operation {
        PressedOperation::AreaDrag(drag) => {
            return edit_falloff_curve(context, &drag);
        }
        PressedOperation::ImagePress(press) => press,
        PressedOperation::Operator { operator: OperatorId::IMAGE_NEW, choice } if choice.is_empty() => {
            ImageEditorPress::NewImage
        }
        other => return vec![RegionCommand::RunOperator { operation: other }],
    };

    if let Some(commands) = image_operator(context, &press) {
        return commands;
    }

    match press {
        ImageEditorPress::MeshSelectMode(mode) => {
            return apply(Action::MeshSelect(MeshSelectAction::SetMeshSelectMode {
                kind: element_kind_of(mode),
                extend: None,
                expand: None,
            }));
        }
        ImageEditorPress::Tool { title } => return pick_tool(context, &title),
        ImageEditorPress::Mask(mask_press) => return mask_press_commands(mask_press),
        ImageEditorPress::GroupTool { head, title } => return pick_from_group(context, &head, &title),
        ImageEditorPress::SlotRow(index) => {
            let index = usize::try_from(index).unwrap_or(usize::MAX);

            return interface(InterfaceAction::SetRenderSlot { index, name: None });
        }
        ImageEditorPress::PaintFlag { path } => {
            let Some(ShownValue::Flag(on)) = paint_row_of(context.snapshot, &path).map(|row| row.value.clone()) else {
                return Vec::new();
            };

            return vec![RegionCommand::SetProperty {
                field: path.into(),
                value: ShownValue::Flag(!on),
                gesture: None,
            }];
        }
        ImageEditorPress::PaintPopover { panel } => {
            let control_id = ImageEditorPress::PaintPopover { panel }.operator_id();
            let below = find_target_with_control(context.hits, &control_id)
                .map_or(PointRect::new(0.0, 0.0, 0.0, 0.0), |target| target.rect);

            return vec![RegionCommand::OpenMenu { control_id, options: Vec::new(), below }];
        }
        ImageEditorPress::ImageUnlink => context.settings.show_image(None),
        ImageEditorPress::NewImage => open_new_image_dialog(context.popover),
        ImageEditorPress::GizmoZoom => {
            apply_view_action(context.settings, context.snapshot, context.transform, ImageViewAction::ZoomIn, None);
        }
        ImageEditorPress::GizmoViewAll => {
            apply_view_action(context.settings, context.snapshot, context.transform, ImageViewAction::FrameAll, None);
        }
        ImageEditorPress::GizmoMenu => open_popover(context, PopoverKind::Gizmos, GIZMO_MENU),
        ImageEditorPress::OverlayMenu => open_popover(context, PopoverKind::Overlays, OVERLAY_MENU),
        ImageEditorPress::SnapMenu => open_popover(context, PopoverKind::Snapping, SNAP_MENU),
        ImageEditorPress::ProportionalMenu => open_popover(context, PopoverKind::Proportional, PROPORTIONAL_MENU),
        ImageEditorPress::SculptOptions => open_popover(context, PopoverKind::SculptOptions, SCULPT_OPTIONS),
        ImageEditorPress::DialogCancel => *context.popover = None,
        ImageEditorPress::DialogConfirm => return confirm_dialog(context),
        ImageEditorPress::SlotAdd => return interface(InterfaceAction::AddRenderSlot),
        ImageEditorPress::SlotRemove => return interface(InterfaceAction::RemoveRenderSlot),
        ImageEditorPress::RenderStereo => {
            return interface(InterfaceAction::ShowRenderView {
                view: String::new(),
                stereo_3d: !context.snapshot.render_slots.shows_stereo,
                image: None,
            });
        }
        ImageEditorPress::SampleLineStart => context.settings.draws_sample_line = true,
        ImageEditorPress::ShowSidebarTab(tab) => context.settings.sidebar_tab = Some(tab),
        ImageEditorPress::OpenMenu(_) | ImageEditorPress::MenuItem(_) => {}
        ImageEditorPress::PackToggle
        | ImageEditorPress::Reload
        | ImageEditorPress::Save
        | ImageEditorPress::MatchMovieLength
        | ImageEditorPress::MovieDriverInstall
        | ImageEditorPress::TileAdd
        | ImageEditorPress::TileRemove
        | ImageEditorPress::TileFill
        | ImageEditorPress::TileRow(_)
        | ImageEditorPress::ImageStereo => {}
    }

    Vec::new()
}

fn translate_field(
    context: &mut WidgetCommandContext<'_>,
    field: ImageField,
    shown_value: ShownValue,
    gesture: Option<u64>,
) -> Vec<RegionCommand> {
    if let Some(commands) = mask_field_commands(&context.snapshot.mask, field, &shown_value) {
        return commands;
    }

    match shown_value {
        ShownValue::Choice(identifier) => translate_choice(context, field, &identifier),
        ShownValue::Flag(flag) => translate_flag(context, field, flag),
        ShownValue::Text(text) => translate_text(context, field, text),
        shown => real_of(&shown).map_or_else(Vec::new, |wanted| translate_number(context, field, wanted, gesture)),
    }
}

pub fn translate_widget_command(context: &mut WidgetCommandContext<'_>, command: RegionCommand) -> Vec<RegionCommand> {
    match command {
        RegionCommand::SetProperty { field: path, value: set_to, gesture }
            if paint_row_of(context.snapshot, &path).is_some()
                || is_annotation_row_path(path.path())
                || path.path().starts_with(MASK_PATH_PREFIX) =>
        {
            vec![RegionCommand::SetProperty { field: path, value: set_to, gesture: widget_gesture(gesture) }]
        }
        RegionCommand::SetProperty { field, value: shown_value, gesture } => match ImageField::of_key(field.key()) {
            Some(image_field) => translate_field(context, image_field, shown_value, gesture),
            None => Vec::new(),
        },
        RegionCommand::RunOperator { operation } => translate_press(context, operation),
        RegionCommand::TogglePanel { id } => {
            if !context.closed_panels.remove(&id) {
                context.closed_panels.insert(id);
            }

            Vec::new()
        }
        other => vec![other],
    }
}
