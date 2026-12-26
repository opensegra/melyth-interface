use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_snapshot::{
    ActionChoice, ChannelLine, ChannelLineKind, CurveKeyPoint, CurveLine, DiamondKey, HeaderFacts, KeyHandle, KeyKind,
    KeyframeInterpolation, SnapshotRequest, StripBox, StripLook, StripTweak,
};
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, KeySliderFacts, MarkerFlag};
use crate::animation_editors::animation_snapshot::{ChannelSlider, DisplayFacts, FrameRange, GhostLine};
use crate::animation_editors::editor_property::dope_sheet_mode_options;
use crate::animation_editors::key_extremes::KeyExtreme;
use crate::animation_editors::melyth_animation_editors_engine::action_identifier;
use crate::animation_editors::melyth_animation_editors_engine::action_options;
use crate::animation_editors::melyth_animation_editors_engine::animation_editor_of;
use crate::animation_editors::melyth_animation_editors_engine::channel_key_at;
use crate::animation_editors::melyth_animation_editors_engine::curves_of_row;
use crate::animation_editors::melyth_animation_editors_engine::marker_target_of;
use crate::animation_editors::melyth_animation_editors_engine::other_editor_of;
use crate::animation_editors::melyth_animation_editors_engine::rgba_of;
use crate::animation_editors::melyth_animation_editors_engine::serde_name_of;
use crate::animation_editors::melyth_animation_editors_sidebar::sidebar_of;
use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::panels::header_menu::HeaderMenu;
use crate::region::frame_clock::FrameClock;
use crate::timeline::melyth_editor_cache_strips::{active_object_cache_strips, cache_display_in};
use crate::timeline::playback_state::playback_state_of;
use melyth_action_values::animation_core_values::animation_channels::AnimationChannelKind;
use melyth_action_values::animation_core_values::animation_channels::shown_rows_of;
use melyth_action_values::animation_core_values::animation_channels::{
    AnimationEditorMode, ChannelFilter, ChannelRow, CurveRef,
};
use melyth_action_values::document::keyframe::Interpolation;
use melyth_action_values::document::keyframe::Keyframe;
use melyth_action_values::preference_values::animation_display_preferences::{
    only_selected_curve_keyframes, unselected_opacity,
};
use melyth_action_values::rigging::anim_data::{NlaStrip, NlaStripKind};
use melyth_action_values::rigging::animated_owner::AnimatedOwner;
use melyth_action_values::rigging::animation_area::animation_area_settings::cursor_value_key;
use melyth_action_values::rigging::animation_area::animation_area_settings::{AnimationAreaSettings, GraphPivot};
use melyth_action_values::rigging::animation_area::animation_area_settings::{GhostCurve, shows_cursor_key};
use melyth_action_values::rigging::animation_area::animation_view_toggles::AnimationViewToggle;
use melyth_action_values::rigging::animation_area::marker_target::MarkerTarget;
use melyth_action_values::rigging::driver::drivers_fcurve::FCurve;
use melyth_action_values::rigging::drivers::action::ActionId;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_interface_draw::layout_tree::ChoiceOption;
use std::borrow::Cow;
use std::collections::BTreeMap;

pub fn holds_to(key: &Keyframe, next: &Keyframe) -> bool {
    let same_value = key.point[1] == next.point[1];
    let flat =
        key.interpolation != Interpolation::Bezier || (key.right[1] == key.point[1] && next.left[1] == next.point[1]);

    same_value && flat
}

pub fn slider_of(engine: &dyn SnapshotReads, kind: &AnimationChannelKind) -> Option<ChannelSlider> {
    let AnimationChannelKind::Curve { curve } = kind else { return None };

    let root = engine.animated_owner_path(curve.owner)?;
    let path = match curve.owner {
        AnimatedOwner::ShapeKeys(_) | AnimatedOwner::CurveShapeKeys(_) | AnimatedOwner::LatticeShapeKeys(_) => {
            format!("{root}.{}", curve.path)
        }
        _ => format!("{root}.{}[{}]", curve.path, curve.index),
    };
    let frame = engine.scene_timing().map_or(1.0, |timing| timing.frame());
    let shown = *engine.curve_values(curve, &[frame]).first()?;

    Some(ChannelSlider { path, shown_value: f64::from(shown) })
}

pub fn can_push_down(engine: &dyn SnapshotReads, kind: &AnimationChannelKind) -> bool {
    let AnimationChannelKind::NlaAction { owner } = kind else { return false };

    engine.animation_data(*owner).is_some_and(|animation| animation.action.is_some() && animation.tweak.is_none())
}

#[derive(Default)]
pub struct TrackSoloFacts {
    pub solo: bool,
    pub tweaked: bool,
    pub owner_has_solo_track: bool,
}

pub fn track_solo_facts(engine: &dyn SnapshotReads, kind: &AnimationChannelKind) -> TrackSoloFacts {
    if let AnimationChannelKind::NlaAction { owner } = kind {
        let tweaked = engine.animation_data(*owner).is_some_and(|animation| animation.is_tweaking());

        return TrackSoloFacts { tweaked, ..TrackSoloFacts::default() };
    }

    let AnimationChannelKind::NlaTrack { owner, track } = kind else { return TrackSoloFacts::default() };
    let Some(animation) = engine.animation_data(*owner) else { return TrackSoloFacts::default() };

    TrackSoloFacts {
        solo: animation.tracks.get(*track).is_some_and(|found| found.solo),
        tweaked: animation.tweak.as_ref().is_some_and(|tweak| tweak.track == *track),
        owner_has_solo_track: animation.tracks.iter().any(|found| found.solo),
    }
}

pub fn display_of(engine: &dyn SnapshotReads, area: &str) -> DisplayFacts {
    let state = engine.animation_area();
    let defaults = &state.defaults;

    DisplayFacts {
        clock: FrameClock::of_scene(engine, state.is_on(AnimationViewToggle::ShowSeconds, area)),
        locks_time: state.is_on(AnimationViewToggle::LockedTime, area),
        show_extremes: state.is_on(AnimationViewToggle::ShowExtremes, area),
        show_local_markers: state.is_on(AnimationViewToggle::ShowLocalMarkers, area),
        show_sliders: state.is_on(AnimationViewToggle::ShowSliders, area),
        show_interpolation: state.is_on(AnimationViewToggle::ShowInterpolation, area),
        show_markers: state.is_on(AnimationViewToggle::ShowMarkers, area),
        show_handles: state.is_on(AnimationViewToggle::ShowHandles, area),
        only_selected_key_handles: state.is_on(AnimationViewToggle::OnlySelectedKeyframeHandles, area),
        show_extrapolation: state.is_on(AnimationViewToggle::ShowExtrapolation, area),
        show_strip_curves: state.is_on(AnimationViewToggle::ShowStripCurves, area),
        show_cursor: defaults.flag(&shows_cursor_key(area), true),
        only_selected_curve_keyframes: only_selected_curve_keyframes(defaults),
        unselected_opacity: unselected_opacity(defaults) as f32,
        auto_lock_axis: state.is_on(AnimationViewToggle::AutoLockAxis, area),
        channels_shown: true,
    }
}

pub fn ghost_lines_of(ghosts: &[GhostCurve]) -> Vec<GhostLine> {
    let colour_of = |colour: &Vec<f64>| {
        (colour.len() == 3).then(|| Rgba::new(colour[0] as f32, colour[1] as f32, colour[2] as f32, 1.0))
    };

    ghosts
        .iter()
        .map(|ghost| GhostLine {
            sampled: FrameRange { first: ghost.frame_start as f32, last: ghost.frame_end as f32 },
            samples: ghost.values.iter().map(|sample| *sample as f32).collect(),
            colour: ghost.colour.as_ref().and_then(colour_of),
        })
        .collect()
}

fn line_kind_of(kind: &AnimationChannelKind) -> ChannelLineKind {
    match kind {
        AnimationChannelKind::Owner { owner: AnimatedOwner::GreasePencil(_) } => ChannelLineKind::StrokeData,
        _ => ChannelLineKind::of_name(kind.kind_name()),
    }
}

fn key_curve_of<'engine>(engine: &'engine dyn SnapshotReads, reference: &CurveRef) -> Option<Cow<'engine, FCurve>> {
    engine.stroke_layer_curve(reference).map(Cow::Owned).or_else(|| engine.animated_curve(reference).map(Cow::Borrowed))
}

pub fn diamonds_of(engine: &dyn SnapshotReads, rows: &[ChannelRow], index: usize) -> Vec<DiamondKey> {
    let row = &rows[index];
    let curves: Vec<_> =
        curves_of_row(rows, index).iter().filter_map(|reference| key_curve_of(engine, reference)).collect();
    if curves.is_empty() {
        let mut diamonds: Vec<DiamondKey> = row
            .key_frames
            .iter()
            .map(|frame| DiamondKey {
                frame: *frame,
                selected: row.selected_frames.contains(frame),
                ..DiamondKey::default()
            })
            .collect();

        diamonds.dedup_by(|later, kept| later.frame == kept.frame);

        return diamonds;
    }

    let mut by_frame: BTreeMap<i64, (DiamondKey, bool, Option<f32>)> = BTreeMap::new();

    for curve in &curves {
        let is_layer = matches!(curve, Cow::Owned(_));

        for (position, key) in curve.keys.iter().enumerate() {
            let next = curve.keys[position + 1..].iter().find(|next| next.point[0] != key.point[0]);
            let holds = next.is_some_and(|next| holds_to(key, next));
            let next_frame = next.map(|next| next.point[0]);
            let slot = (f64::from(key.point[0]) * 1000.0).round() as i64;
            let placed = DiamondKey {
                frame: key.point[0],
                selected: key.selected,
                kind: KeyKind::of_name(&serde_name_of(&key.key_type)),
                ..DiamondKey::default()
            };
            let shown = if is_layer {
                placed
            } else {
                DiamondKey {
                    handle: KeyHandle::of_name(&serde_name_of(&key.right_handle)),
                    interpolation: KeyframeInterpolation::of_name(&serde_name_of(&key.interpolation)),
                    extreme: KeyExtreme::of_key(
                        position.checked_sub(1).and_then(|before| curve.keys.get(before)),
                        key,
                        curve.keys.get(position + 1),
                    ),
                    ..placed
                }
            };

            by_frame
                .entry(slot)
                .and_modify(|(kept, all_hold, kept_next)| {
                    kept.selected |= shown.selected;
                    kept.extreme = kept.extreme.joined_with(shown.extreme);
                    if kept.kind != shown.kind {
                        kept.kind = KeyKind::Keyframe;
                    }
                    if kept.handle != shown.handle {
                        kept.handle = KeyHandle::AutoClamped;
                    }
                    if kept.interpolation != shown.interpolation {
                        kept.interpolation = KeyframeInterpolation::Bezier;
                    }

                    *all_hold &= holds && *kept_next == next_frame;
                })
                .or_insert((shown, holds, next_frame));
        }
    }

    let frames: Vec<f32> = by_frame.values().map(|(key, ..)| key.frame).collect();

    by_frame
        .into_values()
        .enumerate()
        .map(|(position, (mut key, all_hold, next_frame))| {
            key.holds_to_next = all_hold && next_frame.is_some() && next_frame == frames.get(position + 1).copied();
            key
        })
        .collect()
}

fn local_marker_frames_of(engine: &dyn SnapshotReads, strip: &NlaStrip) -> Vec<f32> {
    let clip = strip.action.filter(|_| strip.kind == NlaStripKind::Clip).and_then(|action| engine.action(action));
    let Some(action) = clip else { return Vec::new() };

    action
        .markers
        .iter()
        .map(|marker| marker.frame as f32)
        .filter(|frame| *frame > strip.action_start && *frame < strip.action_end)
        .map(|frame| strip.scene_frame_of(frame))
        .collect()
}

fn strip_tweak_of(tweaked: Option<&NlaStrip>, strip: &NlaStrip) -> StripTweak {
    let Some(tweaked) = tweaked else { return StripTweak::None };

    if std::ptr::eq(tweaked, strip) {
        return StripTweak::Tweaked;
    }

    if strip.action.is_some() && strip.action == tweaked.action {
        StripTweak::SharesTheTweakedAction
    } else {
        StripTweak::None
    }
}

fn is_the_active_group(engine: &dyn SnapshotReads, kind: &AnimationChannelKind) -> bool {
    let AnimationChannelKind::Group { action, slot, group, .. } = kind else { return false };

    engine
        .action(*action)
        .and_then(|found| found.slot(*slot))
        .and_then(|found| found.groups.iter().find(|candidate| candidate.name == *group))
        .is_some_and(|found| found.active)
}

pub fn strips_of(engine: &dyn SnapshotReads, kind: &AnimationChannelKind) -> Vec<StripBox> {
    let AnimationChannelKind::NlaTrack { owner, track } = kind else { return Vec::new() };
    let Some(animation) = engine.animation_data(*owner) else { return Vec::new() };
    let Some(found) = animation.tracks.get(*track) else { return Vec::new() };
    let tweaked = animation.tweaked_strip();

    found
        .strips
        .iter()
        .map(|strip| StripBox {
            name: strip.name.clone(),
            start: strip.start,
            end: strip.end,
            selected: strip.selected,
            active: strip.active,
            muted: strip.muted,
            look: StripLook::of_name(&serde_name_of(&strip.kind)),
            tweak: strip_tweak_of(tweaked, strip),
            influence: strip
                .curves
                .iter()
                .find(|curve| curve.path == "influence")
                .map(|curve| curve.keys.iter().map(|key| key.point).collect())
                .unwrap_or_default(),
            local_marker_frames: local_marker_frames_of(engine, strip),
        })
        .collect()
}

fn editable_name_of(row: &ChannelRow, kind: AnimationEditorKind) -> Option<String> {
    match &row.kind {
        AnimationChannelKind::Summary => None,
        AnimationChannelKind::Curve { curve } => {
            let is_disabled = row.error.is_some() && kind != AnimationEditorKind::Drivers;

            is_disabled.then(|| curve.path.clone())
        }
        _ => Some(row.name.clone()),
    }
}

pub fn channel_lines_of(
    engine: &dyn SnapshotReads,
    rows: &[ChannelRow],
    shown: &[usize],
    kind: AnimationEditorKind,
) -> Vec<ChannelLine> {
    shown
        .iter()
        .filter_map(|index| rows.get(*index).map(|row| (*index, row)))
        .map(|(index, row)| {
            let track = track_solo_facts(engine, &row.kind);

            ChannelLine {
                key: channel_key_at(index),
                name: row.name.clone(),
                kind: line_kind_of(&row.kind),
                depth: row.depth,
                selected: row.selected,
                active: is_the_active_group(engine, &row.kind),
                expanded: row.expanded,
                muted: row.muted,
                locked: row.locked,
                hidden: row.hidden,
                solo: track.solo,
                tweaked: track.tweaked,
                owner_has_solo_track: track.owner_has_solo_track,
                colour: row.colour.map(rgba_of),
                group_colour: row.group_colour.map(rgba_of),
                error: row.error.clone(),
                keys: if kind.uses_values() { Vec::new() } else { diamonds_of(engine, rows, index) },
                strips: strips_of(engine, &row.kind),
                slider: if kind == AnimationEditorKind::DopeSheet { slider_of(engine, &row.kind) } else { None },
                can_push_down: can_push_down(engine, &row.kind),
                editable_name: editable_name_of(row, kind),
            }
        })
        .collect()
}

pub fn curve_point_of(key: &Keyframe, shown: impl Fn(f32) -> f32) -> CurveKeyPoint {
    CurveKeyPoint {
        frame: key.point[0],
        key_value: shown(key.point[1]),
        left: [key.left[0], shown(key.left[1])],
        right: [key.right[0], shown(key.right[1])],
        selected: key.selected,
        left_selected: key.left_selected,
        right_selected: key.right_selected,
        interpolation: KeyframeInterpolation::of_name(&serde_name_of(&key.interpolation)),
        left_handle: KeyHandle::of_name(&serde_name_of(&key.left_handle)),
        right_handle: KeyHandle::of_name(&serde_name_of(&key.right_handle)),
    }
}

pub fn curve_lines_of(
    engine: &dyn SnapshotReads,
    filter: &ChannelFilter,
    rows: &[ChannelRow],
    request: SnapshotRequest,
) -> Vec<CurveLine> {
    let count = request.samples.clamp(2, 4096) as usize;
    let sampled = request.frames;
    let step = sampled.span() / (count - 1) as f32;
    let frames: Vec<f32> = (0..count).map(|sample| sampled.first + step * sample as f32).collect();

    rows.iter()
        .enumerate()
        .filter_map(|(index, row)| {
            let AnimationChannelKind::Curve { curve: reference } = &row.kind else { return None };

            let found = engine.animated_curve(reference)?;
            let normalization = engine.curve_normalization(filter, reference);
            let shown = |raw: f32| normalization.shown(raw);

            Some(CurveLine {
                key: channel_key_at(index),
                name: row.name.clone(),
                reference: Some(reference.clone()),
                colour: row.colour.map(rgba_of),
                selected: row.selected,
                locked: row.locked,
                muted: row.muted,
                hidden: row.hidden,
                active: found.active,
                points: found.keys.iter().map(|key| curve_point_of(key, shown)).collect(),
                samples: engine.curve_values(reference, &frames).into_iter().map(shown).collect(),
                sampled,
                baked_ends: found
                    .samples
                    .first()
                    .zip(found.samples.last())
                    .map(|(first, last)| [first, last].map(|sample| [sample.point[0], shown(sample.point[1])])),
            })
        })
        .collect()
}

pub fn action_choice_of(engine: &dyn SnapshotReads, mode: AnimationEditorMode) -> Option<ActionChoice> {
    let owner = MarkerTarget::action_owner(mode, engine.active_part_animation().as_ref())?;
    let current = owner.current.map(ActionId);
    let current_name = current.and_then(|id| engine.action(id)).map_or_else(String::new, |action| action.name.clone());

    Some(ActionChoice { current: current.map(action_identifier), current_name, options: action_options(engine) })
}

pub fn header_of(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    settings: &AnimationAreaSettings,
) -> HeaderFacts {
    let other = other_editor_of(kind);
    let mut menus = vec![HeaderMenu { title: "View".to_owned(), menu_id: other.view_menu().to_owned() }];

    menus.extend(
        other
            .menus()
            .into_iter()
            .map(|(menu_id, title)| HeaderMenu { title: title.to_owned(), menu_id: menu_id.to_owned() }),
    );

    let keyframing = &engine.tool_settings().keyframing;
    let snaps = if kind == AnimationEditorKind::Drivers { keyframing.snap_driver_keys } else { keyframing.snap_keys };
    let proportional = if kind.uses_values() { keyframing.proportional_curves } else { keyframing.proportional_action };
    let mode = serde_name_of(&settings.mode);
    let pivot_options = [GraphPivot::BoundingBoxCenter, GraphPivot::Cursor, GraphPivot::IndividualOrigins]
        .into_iter()
        .map(|pivot| ChoiceOption {
            identifier: serde_name_of(&pivot),
            label: pivot.title().to_owned(),
            icon: Some(pivot.icon().to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect();

    HeaderFacts {
        menus,
        mode_options: dope_sheet_mode_options(),
        only_selected: settings.only_selected,
        show_hidden: settings.show_hidden,
        only_errors: settings.only_errors,
        search: settings.search.clone(),
        show_missing_nla: settings.show_missing_nla,
        only_slot_of_active: settings.only_slot_of_active,
        normalize: settings.normalize,
        auto_normalize: settings.auto_normalize,
        shows_overlays: settings.shows_overlays,
        shows_scene_strip_range: settings.shows_scene_strip_range,
        snaps,
        proportional,
        has_ghosts: engine.animation_area().store.ghosts.contains_key(area),
        pivot: serde_name_of(&settings.pivot),
        pivot_options,
        action: if kind == AnimationEditorKind::DopeSheet { action_choice_of(engine, settings.mode) } else { None },
        mode,
    }
}

pub fn animation_editors_snapshot(
    engine: &dyn SnapshotReads,
    kind: AnimationEditorKind,
    area: &str,
    request: SnapshotRequest,
    preferences: Option<&AppWindowSnapshot>,
) -> AnimationEditorsSnapshot {
    let editor = animation_editor_of(kind);
    let area_state = engine.animation_area();
    let filter = area_state.filter(editor, area);
    let settings = area_state.settings(area, editor);

    let cache_display = cache_display_in(preferences);
    let cache_strips =
        if kind == AnimationEditorKind::DopeSheet { active_object_cache_strips(engine) } else { Vec::new() };
    let rows = engine.channel_rows(&filter);
    let marker_target = marker_target_of(engine, kind, area);
    let header = header_of(engine, kind, area, &settings);
    let sidebar = sidebar_of(engine, kind, settings.mode, &rows);
    let display = display_of(engine, area);
    let scene_strip_range = engine.scene_strip_frame_range().filter(|_| kind == AnimationEditorKind::DopeSheet);
    let shown = shown_rows_of(&rows);
    let channels = channel_lines_of(engine, &rows, &shown, kind);
    let curves = if kind.uses_values() { curve_lines_of(engine, &filter, &rows, request) } else { Vec::new() };
    let ghosts = area_state.store.ghosts.get(area).map_or_else(Vec::new, |ghosts| ghost_lines_of(ghosts));
    let key_slider =
        area_state.key_sliders.get(area).filter(|session| session.slider.is_some()).map(|session| KeySliderFacts {
            title: session.title.clone(),
            factor: session.factor,
            minimum: session.range_start,
            maximum: session.range_end,
        });
    let mut snapshot = AnimationEditorsSnapshot {
        header,
        display,
        channels,
        curves,
        ghosts,
        sidebar,
        key_slider,
        cursor_value: area_state.defaults.real(&cursor_value_key(area), 0.0) as f32,
        cache_display,
        cache_strips,
        scene_strip_range,
        playback: playback_state_of(engine),
        ..AnimationEditorsSnapshot::default()
    };

    if let Some(timing) = engine.scene_timing() {
        let range = if timing.use_preview_range {
            [timing.preview_start, timing.preview_end]
        } else {
            [timing.frame_start, timing.frame_end]
        };

        snapshot.current_frame = timing.frame();
        [snapshot.frame_start, snapshot.frame_end] = range;
        snapshot.frames_per_second = timing.frames_per_second();
        snapshot.use_preview_range = timing.use_preview_range;
        snapshot.markers_locked = timing.markers_locked;

        let markers = match marker_target {
            MarkerTarget::Scene => Some(&timing.markers),
            MarkerTarget::Action(action) => engine.action(ActionId(action)).map(|found| &found.markers),
        };

        snapshot.pose_markers = matches!(marker_target, MarkerTarget::Action(_));
        snapshot.markers = markers
            .into_iter()
            .flatten()
            .map(|marker| MarkerFlag { name: marker.name.clone(), frame: marker.frame, selected: marker.selected })
            .collect();
    }

    snapshot
}
