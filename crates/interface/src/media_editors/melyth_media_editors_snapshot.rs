use crate::region::frame_clock::FrameClock;
use std::iter;

use crate::media_editors::cache_marks::CacheMarks;
use crate::media_editors::media_area_settings::{MediaAreaFlag, MediaAreaSettings};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{
    ContentNotice, FrameTiming, MediaContent, MediaEditorSnapshot, MediaHeaderShown, ShownRegions, SidebarTab,
    ToolButton,
};
use crate::media_editors::melyth_media_editors_clip_commands::clip_header_action;
use crate::media_editors::melyth_media_editors_clip_content::{clip_canvas_of, shown_view};
use crate::media_editors::melyth_media_editors_poll_reads::{
    ClipPollFacts, MediaPollFacts, SequencerPollFacts, display_mode_identifier, preview_channels_identifier,
};
use crate::media_editors::melyth_media_editors_preview_content::{preview_content_of, sequencer_view_shown};
use crate::media_editors::melyth_media_editors_sequencer_content::{
    drawn_channels, drawn_strips, selected_handle_limits, strip_named_by_id,
};
use crate::media_editors::melyth_media_editors_sidebar::{
    clip_sidebar_tabs, clip_toolbar_tabs, sequencer_sidebar_tabs, shows_the_editors_clip, shows_the_sequencer_picture,
};
use crate::region::property_press::property_action_of;
use crate::timeline::playback_state::playback_state_of;
use crate::timeline::scene_markers::scene_markers_of;
use melyth_action_values::animation_core_values::marker_operations::MarkerOperation;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::sequencer::strip::view::OverlayFrameType;
use melyth_action_values::sequencer::strip::view::PreviewChannels;
use melyth_action_values::sequencer::strip::view::PreviewDisplayMode;
use melyth_action_values::sequencer::strip::view::ProxyRenderSize;
use melyth_action_values::sequencer::strip::view::SequencerViewType;
use melyth_action_values::video_editing::clip_editor_kinds::{ClipEditorMode, ClipEditorViewType};
use melyth_action_values::video_editing::strip_side::StripSide;
use melyth_actions::actions_animation::AnimationAction;
use melyth_actions::actions_sequencer::sequencer_action::SequencerAction;
use melyth_actions::actions_sequencer::sequencer_select_action::SequencerSelectAction;
use melyth_actions::actions_sequencer::sequencer_text_action::SequencerTextAction;
use melyth_actions::data::DataAction;
use melyth_actions::mask::mask_action::MaskAction;
use melyth_actions::operator_ids::Action;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::data_block_store::Store;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_screen_values::screen_layout::editor_tool::EditorTool;
use melyth_screen_values::screen_layout::other_editor::OtherEditor;

const DISPLAY_MODE_PATH: &str = "scene.sequence_editor.view.display_mode";
const PREVIEW_CHANNELS_PATH: &str = "scene.sequence_editor.view.preview_channels";
const SHOW_OVERLAYS_PATH: &str = "scene.sequence_editor.view.show_overlays";

pub fn is_media_editor(editor: OtherEditor) -> bool {
    matches!(editor, OtherEditor::Sequencer | OtherEditor::Clip)
}

pub fn editor_icon_of(editor: OtherEditor) -> &'static str {
    match editor {
        OtherEditor::Clip => "TRACKER",
        _ => "SEQUENCE",
    }
}

pub fn tool_icon_of(title: &str) -> &'static str {
    match title {
        "Select Box" => "ops.generic.select_box",
        "Select Circle" => "ops.generic.select_circle",
        "Select Lasso" => "ops.generic.select_lasso",
        "Blade" => "ops.sequencer.blade",
        "Slip" => "ops.sequencer.slip",
        _ => "DOT",
    }
}

pub fn preview_region_shown(engine: &dyn SnapshotReads, editor: OtherEditor) -> bool {
    match editor {
        OtherEditor::Clip => {
            matches!(engine.clip_editor().view_type, ClipEditorViewType::Graph | ClipEditorViewType::DopeSheet)
        }
        _ => engine.sequence_editor().map_or_else(Default::default, |editor| editor.view).view_type.shows_preview(),
    }
}

fn offered_masks(engine: &dyn SnapshotReads, masks_the_clip: bool) -> Vec<(u64, String)> {
    if !masks_the_clip {
        return Vec::new();
    }

    engine.masks().into_iter().map(|mask| (mask.id.0, mask.name.clone())).collect()
}

pub fn header_shown_of(
    engine: &dyn SnapshotReads,
    editor: OtherEditor,
    settings: &MediaAreaSettings<'_>,
) -> MediaHeaderShown {
    let view = engine.sequence_editor().map_or_else(Default::default, |editor| editor.view);
    let clip_editor = engine.clip_editor();
    let masks_the_clip = editor == OtherEditor::Clip && clip_editor.mode == ClipEditorMode::Mask;
    let shows_overlays = match editor {
        OtherEditor::Clip => settings.shows(MediaAreaFlag::ClipOverlays),
        _ => view.shows_overlay,
    };

    MediaHeaderShown {
        arrives: editor.arrives().to_owned(),
        has_a_sequencer_scene: engine.sequence_editor().is_some(),
        shows_markers: view.shows_markers,
        snaps: engine.tool_settings().snap,
        masks_the_clip,
        clip_view: shown_view(clip_editor.view_type),
        clip_pivot: settings.pivot(),
        shows_overlays,
        display_mode: display_mode_identifier(view.display_mode),
        preview_channels: preview_channels_identifier(view.preview_channels),
        masks: offered_masks(engine, masks_the_clip),
        active_mask: engine.edited_mask().map(|mask| mask.id.0),
    }
}

pub fn sequencer_view_type_of(engine: &dyn SnapshotReads) -> SequencerViewType {
    engine.sequence_editor().map_or_else(Default::default, |editor| editor.view.view_type)
}

fn tool_button(title: &str, arrives: Option<&str>) -> ToolButton {
    ToolButton { icon: tool_icon_of(title).to_owned(), title: title.to_owned(), arrives: arrives.map(str::to_owned) }
}

fn tool_buttons_of(tool: &EditorTool) -> Vec<ToolButton> {
    let working_members =
        tool.members.iter().filter(|member| member.arrives.is_none() && member.title != tool.head.title);

    iter::once(tool_button(tool.title(), tool.arrives()))
        .chain(working_members.map(|member| tool_button(&member.title, None)))
        .collect()
}

pub fn tools_of(engine: &dyn SnapshotReads, editor: OtherEditor) -> Vec<ToolButton> {
    let view_type = sequencer_view_type_of(engine);

    editor
        .media_tools(view_type.shows_timeline(), view_type.shows_preview())
        .into_iter()
        .flatten()
        .flat_map(|tool| tool_buttons_of(&tool))
        .collect()
}

pub fn sidebar_tabs_of(engine: &dyn SnapshotReads, editor: OtherEditor, content: &MediaContent) -> Vec<SidebarTab> {
    match (editor, content) {
        (OtherEditor::Sequencer, MediaContent::Sequencer { .. }) => {
            let shown = engine.sequence_editor();
            let view = shown.map_or_else(Default::default, |shown| shown.view);
            let edits_strips = shown.is_some() && view.view_type.shows_timeline();

            sequencer_sidebar_tabs(edits_strips, shows_the_sequencer_picture(view.view_type, view.display_mode))
        }
        (OtherEditor::Clip, _) => clip_sidebar_tabs(engine),
        _ => Vec::new(),
    }
}

pub fn toolbar_tabs_of(engine: &dyn SnapshotReads, editor: OtherEditor) -> Vec<SidebarTab> {
    match editor {
        OtherEditor::Clip => clip_toolbar_tabs(engine),
        _ => Vec::new(),
    }
}

pub fn media_poll_facts_of(
    engine: &dyn SnapshotReads,
    editor: OtherEditor,
    settings: &MediaAreaSettings<'_>,
) -> MediaPollFacts {
    match editor {
        OtherEditor::Clip => {
            let clip_editor = engine.clip_editor();

            MediaPollFacts::Clip(ClipPollFacts {
                shows_a_clip: shows_the_editors_clip(engine),
                shows_a_mask: engine.edited_mask().is_some(),
                view_type: clip_editor.view_type,
                mode: clip_editor.mode,
                pivot: settings.pivot(),
            })
        }
        _ => {
            let shown = engine.sequence_editor();
            let view = shown.map_or_else(Default::default, |shown| shown.view);
            let active_strip = shown.and_then(|shown| shown.active_strip.and_then(|id| shown.strips.by_id(id)));

            MediaPollFacts::Sequencer(SequencerPollFacts {
                view_type: view.view_type,
                display_mode: view.display_mode,
                has_scene: engine.active_scene_id().is_some(),
                has_sequence_editor: shown.is_some(),
                active_strip: active_strip.map(|strip| strip.kind),
            })
        }
    }
}

pub fn frame_timing_of(engine: &dyn SnapshotReads, settings: &MediaAreaSettings<'_>) -> FrameTiming {
    let Some(timing) = engine.sequencer_timing() else { return FrameTiming::default() };

    let (frame_start, frame_end) = if timing.use_preview_range {
        (timing.preview_start, timing.preview_end)
    } else {
        (timing.frame_start, timing.frame_end)
    };
    let frames_per_second = if timing.fps_base > 0.0 { timing.fps as f32 / timing.fps_base } else { timing.fps as f32 };

    FrameTiming {
        clock: FrameClock::of_scene(engine, settings.shows(MediaAreaFlag::SequencerTimecode)),
        locks_time: settings.shows(MediaAreaFlag::LockedTime),
        clamps_view: settings.shows(MediaAreaFlag::ClampedView),
        current_frame: timing.frame(),
        frame_start,
        frame_end,
        frames_per_second,
        use_preview_range: timing.use_preview_range,
        shows_scrubbing_region: settings.shows(MediaAreaFlag::ScrubbingRegion),
    }
}

pub fn sequencer_content_of(
    engine: &dyn SnapshotReads,
    settings: &MediaAreaSettings<'_>,
) -> (MediaContent, Option<ContentNotice>) {
    let view = sequencer_view_shown(sequencer_view_type_of(engine));
    let preview = preview_content_of(engine).map(|content| content.shown);
    let timing = frame_timing_of(engine, settings);
    let playback = playback_state_of(engine);
    let Some(editor) = engine.sequence_editor() else {
        return (
            MediaContent::Sequencer {
                timing,
                playback,
                strips: Store::new(),
                channels: Vec::new(),
                channel_edits_arrive: None,
                view,
                preview: None,
            },
            Some(ContentNotice {
                title: None,
                body: "This scene has no sequencer. Add \u{25b8} New Sequencer.".to_owned(),
            }),
        );
    };

    (
        MediaContent::Sequencer {
            timing,
            playback,
            strips: drawn_strips(engine, editor).into(),
            channels: drawn_channels(editor),
            channel_edits_arrive: None,
            view,
            preview,
        },
        None,
    )
}

pub fn clip_content_of(
    engine: &dyn SnapshotReads,
    settings: &MediaAreaSettings<'_>,
) -> (MediaContent, Option<ContentNotice>) {
    let (clip, notice) = clip_canvas_of(engine, settings);

    (MediaContent::Clip { clip }, notice)
}

pub fn content_of(
    engine: &dyn SnapshotReads,
    editor: OtherEditor,
    settings: &MediaAreaSettings<'_>,
) -> (MediaContent, Option<ContentNotice>) {
    match editor {
        OtherEditor::Clip => clip_content_of(engine, settings),
        _ => sequencer_content_of(engine, settings),
    }
}

pub fn media_editor_snapshot(
    engine: &dyn SnapshotReads,
    editor: OtherEditor,
    regions: ShownRegions,
    area: &str,
) -> Option<MediaEditorSnapshot> {
    if !is_media_editor(editor) {
        return None;
    }

    let settings = MediaAreaSettings::of(engine, area);
    let (content, notice) = content_of(engine, editor, &settings);
    let header = header_shown_of(engine, editor, &settings);
    let timeline_overlays = settings.timeline_overlays(header.shows_overlays);
    let handle_limits = selected_handle_limits(engine);
    let markers = engine
        .sequencer_timing()
        .filter(|_| editor != OtherEditor::Clip && header.shows_markers)
        .map(|timing| scene_markers_of(engine, timing))
        .unwrap_or_default();
    let cache_marks = CacheMarks::of(engine.sequencer_cached_frames(), &settings, header.shows_overlays);

    Some(MediaEditorSnapshot {
        regions,
        editor_icon: editor_icon_of(editor).to_owned(),
        header,
        tools: tools_of(engine, editor),
        sidebar_tabs: sidebar_tabs_of(engine, editor, &content),
        toolbar_tabs: toolbar_tabs_of(engine, editor),
        notice,
        content,
        timeline_overlays,
        cache_marks,
        markers,
        handle_limits,
    })
}

fn clicked_strip(strip: Option<String>, retiming_key_frame: Option<i32>, extend: bool) -> SequencerSelectAction {
    SequencerSelectAction::Select {
        strip,
        handle: None,
        with_neighbour: None,
        pointer_frame: None,
        retiming_key_frame,
        extend: None,
        deselect: None,
        toggle: extend.then_some(true),
        deselect_all: (!extend).then_some(true),
        linked_handle: None,
        linked_time: None,
        side_of_frame: None,
        ignore_connections: None,
    }
}

fn clicked_handle(strip: String, side: StripSide, with_neighbour: bool, extend: bool) -> SequencerSelectAction {
    let mut clicked = clicked_strip(Some(strip), None, extend);

    if let SequencerSelectAction::Select { handle, with_neighbour: takes_neighbour, .. } = &mut clicked {
        *handle = Some(side);
        *takes_neighbour = Some(with_neighbour);
    }

    clicked
}

pub fn sequencer_action_of(engine: &dyn SnapshotReads, operator: MediaEditorOperator) -> Option<Action> {
    let select = |action: SequencerSelectAction| Some(Action::SequencerSelect(action));
    let edit = |action: SequencerAction| Some(Action::Sequencer(action));

    match operator {
        MediaEditorOperator::SelectStrip { strip, extend } => {
            let named = strip_named_by_id(engine.sequence_editor()?, &strip)?;

            select(clicked_strip(Some(named), None, extend))
        }
        MediaEditorOperator::SelectHandle { strip, side, with_neighbour, extend } => {
            let named = strip_named_by_id(engine.sequence_editor()?, &strip)?;

            select(clicked_handle(named, side, with_neighbour, extend))
        }
        MediaEditorOperator::DeselectAllStrips => select(clicked_strip(None, None, false)),
        MediaEditorOperator::SelectRetimingKey { strip, frame, extend } => {
            let named = strip_named_by_id(engine.sequence_editor()?, &strip)?;

            select(clicked_strip(Some(named), Some(frame), extend))
        }
        MediaEditorOperator::MoveRetimingKeys { frames } => {
            edit(SequencerAction::RetimingKeyMove { frames: frames as i32 })
        }
        MediaEditorOperator::MoveStrips { frames, channels } => edit(SequencerAction::StripsMove {
            frames: Some(frames as i32),
            channels: Some(channels as i32),
            extend_side: None,
        }),
        MediaEditorOperator::SetChannelMute { channel, muted } => {
            edit(SequencerAction::SetChannelFlags { channel: channel as i32, lock: None, mute: Some(muted) })
        }
        MediaEditorOperator::SetChannelLock { channel, locked } => {
            edit(SequencerAction::SetChannelFlags { channel: channel as i32, lock: Some(locked), mute: None })
        }
        MediaEditorOperator::SetViewType { view_type } => edit(SequencerAction::SetViewSettings {
            view_type: Some(view_type),
            display_mode: None,
            proxy_render_size: None,
            uses_proxies: None,
            displayed_channel: None,
            overexposed_percent: None,
            preview_channels: None,
            overlay_frame_type: None,
            shows_overlay: None,
            shows_markers: None,
            zooms_to_fit: None,
            shows_gizmos: None,
            shows_navigate_gizmo: None,
            shows_context_gizmo: None,
            shows_tool_gizmo: None,
        }),
        MediaEditorOperator::SetPreviewTextCursor { location } => {
            Some(Action::SequencerText(SequencerTextAction::TextCursorSet {
                offset: None,
                location: Some(location),
                select_text: None,
            }))
        }
        MediaEditorOperator::Annotate { action } | MediaEditorOperator::EditCanvas { action } => Some(*action),
        MediaEditorOperator::ViewGhostBorder { region } => edit(SequencerAction::ViewGhostBorder { region }),
        MediaEditorOperator::ToggleSnapPlayhead => {
            let mut settings = engine.tool_settings().clone();

            settings.keyframing.snap_playhead = !settings.keyframing.snap_playhead;

            Some(Action::Data(DataAction::SetToolSettings { settings: Box::new(settings) }))
        }
        MediaEditorOperator::ToggleSnapSequencer => {
            let mut settings = engine.tool_settings().clone();

            settings.snap = !settings.snap;

            Some(Action::Data(DataAction::SetToolSettings { settings: Box::new(settings) }))
        }
        MediaEditorOperator::ToggleShowOverlayFrame => {
            let editor = engine.sequence_editor()?;

            edit(SequencerAction::SetEditorSettings {
                overlap_mode: None,
                use_cache_raw: None,
                use_cache_final: None,
                use_prefetch: None,
                proxy_storage: None,
                proxy_directory: None,
                show_overlay_frame: Some(!editor.show_overlay_frame),
                show_missing_media: None,
            })
        }
        MediaEditorOperator::ResetOverlayFrame => {
            let editor = engine.sequence_editor()?;

            edit(SequencerAction::SetEditorSettings {
                overlap_mode: None,
                use_cache_raw: None,
                use_cache_final: None,
                use_prefetch: None,
                proxy_storage: None,
                proxy_directory: None,
                show_overlay_frame: Some(editor.show_overlay_frame),
                show_missing_media: None,
            })
        }
        MediaEditorOperator::AddMarker => Some(Action::Animation(AnimationAction::EditMarkers {
            operation: MarkerOperation::Add,
            pose_markers_of: None,
        })),
        MediaEditorOperator::ClipHeader(operation) => Some(clip_header_action(operation)),
        MediaEditorOperator::SetDisplayMode { mode } => {
            property_action_of(engine, DISPLAY_MODE_PATH, &ShownValue::Choice(mode.to_owned()), None)
        }
        MediaEditorOperator::SetPreviewChannels { channels } => {
            property_action_of(engine, PREVIEW_CHANNELS_PATH, &ShownValue::Choice(channels.to_owned()), None)
        }
        MediaEditorOperator::ShowSequencerOverlays { shown } => {
            property_action_of(engine, SHOW_OVERLAYS_PATH, &ShownValue::Flag(shown), None)
        }
        MediaEditorOperator::EditMask { mask } => Some(Action::Mask(MaskAction::SetActiveMask { mask: Some(mask) })),
        MediaEditorOperator::NewMask => Some(Action::Mask(MaskAction::New { name: None })),
        MediaEditorOperator::OpenMenu { .. }
        | MediaEditorOperator::SetClipPivot { .. }
        | MediaEditorOperator::SetAreaFlag { .. }
        | MediaEditorOperator::RenameChannel { .. }
        | MediaEditorOperator::PreviewHandles { .. } => None,
    }
}

pub const VIEW_PROPERTIES: &str = "sequencer.view_properties";

pub const PREVIEW_OVERLAY_PROPERTIES: &str = "sequencer.preview_overlay_properties";

pub const VIEW_GHOST_BORDER: &str = OperatorId::SEQUENCER_VIEW_GHOST_BORDER.idname();

pub const TEXT_CURSOR_SET: &str = OperatorId::SEQUENCER_TEXT_CURSOR_SET.idname();

pub fn named_value(id: &str, prefix: &str) -> Option<(String, String)> {
    let rest = id.strip_prefix(prefix)?.strip_prefix(':')?;
    let (name, chosen) = rest.split_once('=')?;

    Some((name.to_owned(), chosen.to_owned()))
}

pub fn flag_of(chosen: &str) -> Option<bool> {
    match chosen {
        "true" => Some(true),
        "false" => Some(false),
        _ => None,
    }
}

pub fn view_type_of(chosen: &str) -> Option<SequencerViewType> {
    match chosen {
        "SEQUENCER" => Some(SequencerViewType::Sequencer),
        "PREVIEW" => Some(SequencerViewType::Preview),
        "SEQUENCER_PREVIEW" => Some(SequencerViewType::SequencerPreview),
        _ => None,
    }
}

pub fn display_mode_of(chosen: &str) -> Option<PreviewDisplayMode> {
    match chosen {
        "IMAGE" => Some(PreviewDisplayMode::Image),
        "WAVEFORM" => Some(PreviewDisplayMode::Waveform),
        "RGB_PARADE" => Some(PreviewDisplayMode::RgbParade),
        "VECTOR_SCOPE" => Some(PreviewDisplayMode::VectorScope),
        "HISTOGRAM" => Some(PreviewDisplayMode::Histogram),
        _ => None,
    }
}

pub fn proxy_render_size_of(chosen: &str) -> Option<ProxyRenderSize> {
    match chosen {
        "NONE" => Some(ProxyRenderSize::NoDisplay),
        "SCENE" => Some(ProxyRenderSize::Scene),
        "PROXY_25" => Some(ProxyRenderSize::Proxy25),
        "PROXY_50" => Some(ProxyRenderSize::Proxy50),
        "PROXY_75" => Some(ProxyRenderSize::Proxy75),
        "PROXY_100" => Some(ProxyRenderSize::Proxy100),
        _ => None,
    }
}

pub fn view_settings_action(name: &str, chosen: &str) -> Option<SequencerAction> {
    let mut view_type = None;
    let mut display_mode = None;
    let mut proxy_render_size = None;
    let mut uses_proxies = None;
    let mut displayed_channel = None;
    let mut overexposed_percent = None;
    let mut preview_channels = None;
    let mut overlay_frame_type = None;
    let mut shows_overlay = None;
    let mut shows_markers = None;
    let mut zooms_to_fit = None;
    let mut shows_gizmos = None;
    let mut shows_navigate_gizmo = None;
    let mut shows_context_gizmo = None;
    let mut shows_tool_gizmo = None;

    match name {
        "view_type" => view_type = Some(view_type_of(chosen)?),
        "display_mode" => display_mode = Some(display_mode_of(chosen)?),
        "proxy_render_size" => proxy_render_size = Some(proxy_render_size_of(chosen)?),
        "uses_proxies" => uses_proxies = Some(flag_of(chosen)?),
        "displayed_channel" => displayed_channel = Some(chosen.parse().ok()?),
        "overexposed_percent" => overexposed_percent = Some(chosen.parse().ok()?),
        "preview_channels" => {
            preview_channels = Some(match chosen {
                "COLOR" => PreviewChannels::Color,
                "COLOR_ALPHA" => PreviewChannels::ColorAlpha,
                _ => return None,
            })
        }
        "overlay_frame_type" => {
            overlay_frame_type = Some(match chosen {
                "RECTANGLE" => OverlayFrameType::Rectangle,
                "REFERENCE" => OverlayFrameType::Reference,
                "CURRENT" => OverlayFrameType::Current,
                _ => return None,
            })
        }
        "shows_overlay" => shows_overlay = Some(flag_of(chosen)?),
        "shows_markers" => shows_markers = Some(flag_of(chosen)?),
        "zooms_to_fit" => zooms_to_fit = Some(flag_of(chosen)?),
        "shows_gizmos" => shows_gizmos = Some(flag_of(chosen)?),
        "shows_navigate_gizmo" => shows_navigate_gizmo = Some(flag_of(chosen)?),
        "shows_context_gizmo" => shows_context_gizmo = Some(flag_of(chosen)?),
        "shows_tool_gizmo" => shows_tool_gizmo = Some(flag_of(chosen)?),
        _ => return None,
    }

    Some(SequencerAction::SetViewSettings {
        view_type,
        display_mode,
        proxy_render_size,
        uses_proxies,
        displayed_channel,
        overexposed_percent,
        preview_channels,
        overlay_frame_type,
        shows_overlay,
        shows_markers,
        zooms_to_fit,
        shows_gizmos,
        shows_navigate_gizmo,
        shows_context_gizmo,
        shows_tool_gizmo,
    })
}

pub fn preview_overlay_action(name: &str, chosen: &str) -> Option<SequencerAction> {
    let overlay = |setting: &str, on: bool| SequencerAction::SetPreviewOverlaySettings {
        shows_2d_cursor: (setting == "shows_2d_cursor").then_some(on),
        shows_selected_outline: (setting == "shows_selected_outline").then_some(on),
        shows_safe_margins: (setting == "shows_safe_margins").then_some(on),
        shows_safe_center: (setting == "shows_safe_center").then_some(on),
        shows_metadata: (setting == "shows_metadata").then_some(on),
        shows_annotations: (setting == "shows_annotations").then_some(on),
        shows_composition_guides: (setting == "shows_composition_guides").then_some(on),
        composition_guides: None,
        composition_guide_color: None,
    };
    let on = flag_of(chosen)?;

    match name {
        "shows_2d_cursor"
        | "shows_selected_outline"
        | "shows_safe_margins"
        | "shows_safe_center"
        | "shows_metadata"
        | "shows_annotations"
        | "shows_composition_guides" => Some(overlay(name, on)),
        _ => None,
    }
}

pub fn numbers_after(id: &str, prefix: &str) -> Option<Vec<f32>> {
    let rest = id.strip_prefix(prefix)?.strip_prefix(':')?;

    rest.split(':').map(|part| part.parse().ok()).collect()
}

pub fn parse_sequencer_preview_action(id: &str) -> Option<Action> {
    let edit = |action: SequencerAction| Some(Action::Sequencer(action));

    if let Some((name, chosen)) = named_value(id, VIEW_PROPERTIES) {
        return view_settings_action(&name, &chosen).and_then(edit);
    }

    if let Some((name, chosen)) = named_value(id, PREVIEW_OVERLAY_PROPERTIES) {
        return preview_overlay_action(&name, &chosen).and_then(edit);
    }

    if let Some(numbers) = numbers_after(id, VIEW_GHOST_BORDER) {
        let [left, bottom, right, top] = numbers[..] else { return None };

        return edit(SequencerAction::ViewGhostBorder { region: [left, bottom, right, top] });
    }

    if let Some(numbers) = numbers_after(id, TEXT_CURSOR_SET) {
        let [x, y] = numbers[..] else { return None };

        return Some(Action::SequencerText(SequencerTextAction::TextCursorSet {
            offset: None,
            location: Some([x, y]),
            select_text: None,
        }));
    }

    None
}
