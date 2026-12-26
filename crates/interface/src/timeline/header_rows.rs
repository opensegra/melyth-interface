use std::collections::HashMap;

use melyth_action_values::document::keyframe::KeyframeType;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::PropertyControl;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::bar_items::bar_items_of;
use crate::layout::header_strip::{HeaderShown, HeaderStrip, arrives_tooltip};
use crate::layout::kept_header::{KeptHeader, header_shape_of, lay_out_kept_header};
use crate::panels::header_bars::{BarField, BarOperation, BarValues, header_bar_rows, icon_keyed};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::{BarWidth, RowLook};
use crate::timeline::timeline_geometry::TimelineGeometry;
use crate::timeline::timeline_operators::{
    AUTO_KEYING_OFF_ICON, AUTO_KEYING_ON_ICON, FRAME_CURRENT_PATH, JUMP_TO_END_ICON, JUMP_TO_START_ICON, NEXT_KEY_ICON,
    OVERLAYS_ARRIVES, OVERLAYS_ICON, PAUSE_ICON, PLAY_ICON, PLAY_REVERSE_ICON, PREVIEW_RANGE_ICON, PREVIOUS_KEY_ICON,
    SNAP_PLAYHEAD_OFF_ICON, SNAP_PLAYHEAD_ON_ICON, TIME_BACKWARD_ICON, TIME_FORWARD_ICON, TIMELINE_EDITOR_ICON,
    TimelineOperation, TimelinePopup, USE_PREVIEW_RANGE_PATH,
};
use crate::timeline::timeline_painter::TimelinePainter;
use crate::timeline::timeline_snapshot::TimelineSnapshot;

pub const TIMELINE_SPACE: &str = "dopesheet_editor";
pub const SEQUENCER_SPACE: &str = "sequence_editor";
pub const HEADER_REGION: &str = "header";
pub const FOOTER_REGION: &str = "footer";
pub const TIMELINE_SPACE_TYPE: &str = "DOPESHEET_EDITOR";
pub const SEQUENCER_SPACE_TYPE: &str = "SEQUENCE_EDITOR";

const TIMELINE_MODE: &str = "TIMELINE";
const AUDIO_DEVICE: &str = "COREAUDIO";
const ICON_LESS_POPOVER_UNITS: f32 = 1.0;
const NUMBER_FIELD_UNITS: f32 = 3.0;
const LABEL_PAD_UNITS: f32 = 1.5;
const FRAME_PAD_UNITS: f32 = 1.0;
const LARGEST_FRAME: f64 = 1_048_574.0;
const RANGE_FIELD_WIDTH: BarWidth = BarWidth::LabelFit { pad_units: LABEL_PAD_UNITS, value_units: NUMBER_FIELD_UNITS };
const FRAME_FIELD_WIDTH: BarWidth = BarWidth::LabelFit { pad_units: FRAME_PAD_UNITS, value_units: NUMBER_FIELD_UNITS };
const FRAME_FLOAT_PATH: &str = "scene.frame_float";
const SUBFRAME_PLACES: u8 = 2;

const NO_KEYING_SET_LABEL: &str = "Keying";

const FRAME_JUMP: &str = "screen.frame_jump";
const KEYFRAME_JUMP: &str = "screen.keyframe_jump";
const ANIMATION_PLAY: &str = "screen.animation_play";
const ANIMATION_PAUSE: &str = "screen.animation_pause";
const TIME_JUMP: &str = "screen.time_jump";

struct Transport {
    recorded: &'static str,
    recorded_icon: &'static str,
    operation: TimelineOperation,
    icon: &'static str,
    tooltip: &'static str,
    units: f32,
}

const TRANSPORT: [Transport; 9] = [
    Transport {
        recorded: FRAME_JUMP,
        recorded_icon: JUMP_TO_START_ICON,
        operation: TimelineOperation::JumpToStart,
        icon: JUMP_TO_START_ICON,
        tooltip: "Jump to Endpoint",
        units: 1.0,
    },
    Transport {
        recorded: KEYFRAME_JUMP,
        recorded_icon: PREVIOUS_KEY_ICON,
        operation: TimelineOperation::JumpToPreviousKey,
        icon: PREVIOUS_KEY_ICON,
        tooltip: "Jump to Keyframe",
        units: 1.0,
    },
    Transport {
        recorded: ANIMATION_PLAY,
        recorded_icon: PLAY_REVERSE_ICON,
        operation: TimelineOperation::PlayReverse,
        icon: PLAY_REVERSE_ICON,
        tooltip: "Play Animation in Reverse",
        units: 1.0,
    },
    Transport {
        recorded: ANIMATION_PLAY,
        recorded_icon: PLAY_ICON,
        operation: TimelineOperation::Play,
        icon: PLAY_ICON,
        tooltip: "Play Animation",
        units: 1.0,
    },
    Transport {
        recorded: ANIMATION_PAUSE,
        recorded_icon: PAUSE_ICON,
        operation: TimelineOperation::Play,
        icon: PAUSE_ICON,
        tooltip: "Pause Animation",
        units: 1.0,
    },
    Transport {
        recorded: KEYFRAME_JUMP,
        recorded_icon: NEXT_KEY_ICON,
        operation: TimelineOperation::JumpToNextKey,
        icon: NEXT_KEY_ICON,
        tooltip: "Jump to Keyframe",
        units: 1.0,
    },
    Transport {
        recorded: FRAME_JUMP,
        recorded_icon: JUMP_TO_END_ICON,
        operation: TimelineOperation::JumpToEnd,
        icon: JUMP_TO_END_ICON,
        tooltip: "Jump to Endpoint",
        units: 1.0,
    },
    Transport {
        recorded: TIME_JUMP,
        recorded_icon: TIME_BACKWARD_ICON,
        operation: TimelineOperation::TimeJumpBackward,
        icon: TIME_BACKWARD_ICON,
        tooltip: "Jump Time Backward",
        units: 1.0,
    },
    Transport {
        recorded: TIME_JUMP,
        recorded_icon: TIME_FORWARD_ICON,
        operation: TimelineOperation::TimeJumpForward,
        icon: TIME_FORWARD_ICON,
        tooltip: "Jump Time Forward",
        units: 1.0,
    },
];

const POPOVERS: [(&str, TimelinePopup, &str, RowLook); 4] = [
    ("popover.TIME_PT_playback", TimelinePopup::Playback, "", RowLook::PLAIN.menu()),
    (
        "popover.TIME_PT_auto_keyframing",
        TimelinePopup::AutoKeying,
        "Auto Keying settings",
        RowLook::units(ICON_LESS_POPOVER_UNITS).menu(),
    ),
    (
        "popover.TIME_PT_jump",
        TimelinePopup::TimeJump,
        "Time Jump settings",
        RowLook::units(ICON_LESS_POPOVER_UNITS).menu(),
    ),
    (
        "popover.TIME_PT_playhead_snapping",
        TimelinePopup::PlayheadSnapping,
        "Playhead snapping settings",
        RowLook::units(ICON_LESS_POPOVER_UNITS).menu(),
    ),
];

fn frame_text_of(frame: f64, places: u8) -> String {
    format!("{:.*}", usize::from(places), frame)
}

fn shown_frame_of(frame: f64, places: u8) -> ShownValue {
    if places == 0 { ShownValue::Whole(frame as i64) } else { ShownValue::Real(frame) }
}

struct FrameFieldSpec<'spec> {
    path: &'spec str,
    tooltip: &'spec str,
    frame: f64,
    places: u8,
    minimum: f64,
    maximum: f64,
}

fn current_frame_field(snapshot: &TimelineSnapshot) -> FrameFieldSpec<'static> {
    let (path, places, frame) = if snapshot.shows_subframe {
        (FRAME_FLOAT_PATH, SUBFRAME_PLACES, f64::from(snapshot.current_frame))
    } else {
        (FRAME_CURRENT_PATH, 0, f64::from(snapshot.current_frame.floor()))
    };

    FrameFieldSpec { path, tooltip: "Current Frame", frame, places, minimum: -LARGEST_FRAME, maximum: LARGEST_FRAME }
}

fn range_fields(snapshot: &TimelineSnapshot) -> [FrameFieldSpec<'static>; 2] {
    [
        FrameFieldSpec {
            path: snapshot.start_path(),
            tooltip: if snapshot.use_preview_range { "Preview Range Start Frame" } else { "Start Frame" },
            frame: f64::from(snapshot.frame_start),
            places: 0,
            minimum: 0.0,
            maximum: LARGEST_FRAME,
        },
        FrameFieldSpec {
            path: snapshot.end_path(),
            tooltip: if snapshot.use_preview_range { "Preview Range End Frame" } else { "End Frame" },
            frame: f64::from(snapshot.frame_end),
            places: 0,
            minimum: 0.0,
            maximum: LARGEST_FRAME,
        },
    ]
}

fn frame_field(spec: &FrameFieldSpec<'_>, width: BarWidth) -> BarField {
    let control = PropertyControl::Number {
        minimum: spec.minimum,
        maximum: spec.maximum,
        step: 1.0,
        precision: spec.places,
        unit: None,
        soft_range: None,
    };

    BarField {
        tooltip: Some(spec.tooltip.to_owned()),
        control: Some(control),
        look: Some(RowLook::PLAIN.sized(width)),
        ..BarField::bound(spec.path)
    }
}

fn recorded_range_paths(snapshot: &TimelineSnapshot) -> [&'static str; 2] {
    match snapshot.use_preview_range {
        true => ["Scene.frame_preview_start", "Scene.frame_preview_end"],
        false => ["Scene.frame_start", "Scene.frame_end"],
    }
}

fn recorded_current_path(snapshot: &TimelineSnapshot) -> &'static str {
    if snapshot.shows_subframe { "Scene.frame_float" } else { "Scene.frame_current" }
}

fn pressed(operation: TimelineOperation, icon: Option<&str>, tooltip: &str, look: RowLook) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::Timeline(operation),
        icon: icon.map(str::to_owned),
        tooltip: tooltip.to_owned(),
        look: Some(look),
        label: None,
        enabled: true,
    }
}

fn keyframe_type_icon(keyframe_type: KeyframeType) -> &'static str {
    match keyframe_type {
        KeyframeType::Keyframe => "KEYTYPE_KEYFRAME_VEC",
        KeyframeType::Breakdown => "KEYTYPE_BREAKDOWN_VEC",
        KeyframeType::MovingHold => "KEYTYPE_MOVING_HOLD_VEC",
        KeyframeType::Extreme => "KEYTYPE_EXTREME_VEC",
        KeyframeType::Jitter => "KEYTYPE_JITTER_VEC",
        KeyframeType::Generated => "KEYTYPE_GENERATED_VEC",
    }
}

fn keyframing_settings_opener(snapshot: &TimelineSnapshot) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::Timeline(TimelineOperation::Popup(TimelinePopup::KeyframingSettings)),
        icon: Some(keyframe_type_icon(snapshot.keyframe_type).to_owned()),
        tooltip: "Active keying set and keyframing settings".to_owned(),
        look: Some(RowLook::PLAIN.menu()),
        label: Some(snapshot.keying_set.clone().unwrap_or_else(|| NO_KEYING_SET_LABEL.to_owned())),
        enabled: true,
    }
}

fn arriving(operation: BarOperation) -> BarOperation {
    match operation {
        BarOperation::Pressed { operation, icon, tooltip, look, label, .. } => {
            BarOperation::Pressed { operation, icon, tooltip, look, label, enabled: false }
        }
        other => other,
    }
}

pub struct PlaybackBar {
    read: HashMap<String, ShownValue>,
    fields: HashMap<String, BarField>,
    operations: HashMap<String, BarOperation>,
    shown: HashMap<String, ShownValue>,
    states: PanelStateContext,
}

impl PlaybackBar {
    pub fn of(snapshot: &TimelineSnapshot, shows_menus: bool, space_type: &str) -> PlaybackBar {
        PlaybackBar {
            read: read_values(snapshot, shows_menus, space_type),
            fields: bar_fields(snapshot),
            operations: bar_operations(snapshot),
            shown: shown_values(snapshot),
            states: PanelStateContext::default(),
        }
    }

    pub fn reading(mut self, reads: impl IntoIterator<Item = (&'static str, ShownValue)>) -> PlaybackBar {
        self.read.extend(reads.into_iter().map(|(path, shown)| (path.to_owned(), shown)));

        self
    }

    pub fn rows(&self, space: &str, region: &str) -> Vec<PanelRow> {
        let data_blocks = HashMap::new();
        let values = BarValues {
            editor_icon: TIMELINE_EDITOR_ICON,
            read: &self.read,
            states: &self.states,
            fields: &self.fields,
            operations: &self.operations,
            data_blocks: &data_blocks,
        };

        header_bar_rows(space, region, &values)
    }

    pub fn shown(&self) -> &HashMap<String, ShownValue> {
        &self.shown
    }
}

fn read_values(snapshot: &TimelineSnapshot, shows_menus: bool, space_type: &str) -> HashMap<String, ShownValue> {
    let choice = |word: &str| ShownValue::Choice(word.to_owned());
    let pairs = [
        ("SpaceDopeSheetEditor.mode", choice(TIMELINE_MODE)),
        ("Space.mode", choice(TIMELINE_MODE)),
        ("Space.type", choice(space_type)),
        ("Space.show_markers", ShownValue::Flag(snapshot.shows_markers)),
        ("Area.show_menus", ShownValue::Flag(shows_menus)),
        ("context.scene", ShownValue::Flag(true)),
        ("context.sequencer_scene", ShownValue::Flag(true)),
        ("Scene.tool_settings", ShownValue::Flag(true)),
        ("Screen.is_animation_playing", ShownValue::Flag(snapshot.playing)),
        ("PreferencesSystem.audio_device", choice(AUDIO_DEVICE)),
        ("ToolSettings.use_keyframe_insert_auto", ShownValue::Flag(snapshot.auto_keying)),
        ("Scene.show_subframe", ShownValue::Flag(snapshot.shows_subframe)),
        ("Scene.use_preview_range", ShownValue::Flag(snapshot.use_preview_range)),
        ("SpaceDopeSheetOverlay.show_overlays", ShownValue::Flag(true)),
    ];

    pairs.into_iter().map(|(path, shown)| (path.to_owned(), shown)).collect()
}

fn bar_fields(snapshot: &TimelineSnapshot) -> HashMap<String, BarField> {
    let current = frame_field(&current_frame_field(snapshot), FRAME_FIELD_WIDTH);
    let [start, end] = range_fields(snapshot);
    let [start_path, end_path] = recorded_range_paths(snapshot);
    let preview_range = BarField {
        icon: Some(PREVIEW_RANGE_ICON.to_owned()),
        tooltip: Some("Use Preview Range".to_owned()),
        look: Some(RowLook::units(1.0)),
        ..BarField::bound(USE_PREVIEW_RANGE_PATH)
    };

    HashMap::from([
        (recorded_current_path(snapshot).to_owned(), current),
        (start_path.to_owned(), frame_field(&start, RANGE_FIELD_WIDTH)),
        (end_path.to_owned(), frame_field(&end, RANGE_FIELD_WIDTH)),
        ("Scene.use_preview_range".to_owned(), preview_range),
    ])
}

fn bar_operations(snapshot: &TimelineSnapshot) -> HashMap<String, BarOperation> {
    let keying_icon = if snapshot.auto_keying { AUTO_KEYING_ON_ICON } else { AUTO_KEYING_OFF_ICON };
    let snap_icon = if snapshot.snap_playhead { SNAP_PLAYHEAD_ON_ICON } else { SNAP_PLAYHEAD_OFF_ICON };
    let mut operations: HashMap<String, BarOperation> = TRANSPORT
        .iter()
        .map(|button| {
            let operation = pressed(button.operation, Some(button.icon), button.tooltip, RowLook::units(button.units));

            (icon_keyed(button.recorded, button.recorded_icon), operation)
        })
        .collect();

    operations.extend(POPOVERS.into_iter().map(|(recorded, popup, tooltip, look)| {
        (recorded.to_owned(), pressed(TimelineOperation::Popup(popup), None, tooltip, look))
    }));
    operations.extend([
        ("popover.TIME_PT_keyframing_settings".to_owned(), keyframing_settings_opener(snapshot)),
        (
            "ToolSettings.use_keyframe_insert_auto".to_owned(),
            pressed(
                TimelineOperation::ToggleAutoKeying,
                Some(keying_icon),
                "Auto Keying",
                RowLook::units(1.0).pressed(snapshot.auto_keying),
            ),
        ),
        (
            "ToolSettings.use_snap_playhead".to_owned(),
            pressed(
                TimelineOperation::ToggleSnapPlayhead,
                Some(snap_icon),
                "Snap Playhead",
                RowLook::units(1.0).pressed(snapshot.snap_playhead),
            ),
        ),
        (
            "SpaceDopeSheetOverlay.show_overlays".to_owned(),
            arriving(pressed(
                TimelineOperation::ToggleOverlays,
                Some(OVERLAYS_ICON),
                &arrives_tooltip("Show Overlays", OVERLAYS_ARRIVES),
                RowLook::units(1.0),
            )),
        ),
        (
            "popover.DOPESHEET_PT_overlay".to_owned(),
            arriving(pressed(
                TimelineOperation::Overlays,
                None,
                &arrives_tooltip("Timeline overlays", OVERLAYS_ARRIVES),
                RowLook::units(ICON_LESS_POPOVER_UNITS).menu(),
            )),
        ),
    ]);

    operations
}

fn shown_values(snapshot: &TimelineSnapshot) -> HashMap<String, ShownValue> {
    let current = current_frame_field(snapshot);
    let [start, end] = range_fields(snapshot);
    let mut shown: HashMap<String, ShownValue> = [&current, &start, &end]
        .into_iter()
        .map(|spec| (spec.path.to_owned(), shown_frame_of(spec.frame, spec.places)))
        .collect();

    shown.insert(USE_PREVIEW_RANGE_PATH.to_owned(), ShownValue::Flag(snapshot.use_preview_range));

    shown
}

pub fn playback_shape(snapshot: &TimelineSnapshot, unit: f32) -> u64 {
    header_shape_of(&(
        unit.to_bits(),
        snapshot.playing,
        snapshot.shows_markers,
        snapshot.auto_keying,
        snapshot.snap_playhead,
        snapshot.shows_subframe,
        snapshot.use_preview_range,
        keyframe_type_icon(snapshot.keyframe_type),
        snapshot.keying_set.as_deref(),
    ))
}

pub fn show_frame_values(kept: &mut KeptHeader, snapshot: &TimelineSnapshot) {
    let current = current_frame_field(snapshot);
    let [start, end] = range_fields(snapshot);

    for spec in [&current, &start, &end] {
        kept.show_number(spec.path, &shown_frame_of(spec.frame, spec.places), &frame_text_of(spec.frame, spec.places));
    }
}

pub fn lay_out_header(
    painter: &mut TimelinePainter<'_>,
    geometry: &TimelineGeometry,
    (snapshot, shows_menus): (&TimelineSnapshot, bool),
    kept: &mut KeptHeader,
    strip: &mut HeaderStrip,
) {
    let header = geometry.header;
    if header.height <= 0.0 || header.width <= 0.0 {
        return;
    }

    let unit = painter.theme.widget_unit_points;
    let shape = header_shape_of(&(playback_shape(snapshot, unit), shows_menus));

    if !kept.holds_shape(shape) {
        let bar = PlaybackBar::of(snapshot, shows_menus, TIMELINE_SPACE_TYPE);
        let rows = bar.rows(TIMELINE_SPACE, HEADER_REGION);

        kept.hold(shape, bar_items_of(&rows, bar.shown(), painter.theme, painter.atlas));
    }

    show_frame_values(kept, snapshot);

    let hovered = kept.show_states(painter.states);
    let shown = HeaderShown {
        scrolled_points: strip.offset_points(),
        hovered: hovered.as_deref(),
        space: SpaceKind::DopeSheet,
    };
    let laid = lay_out_kept_header(header, kept, shown, painter.theme, painter.atlas);

    strip.adopt_room(laid.hidden_points());
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

#[cfg(test)]
mod tests {
    use crate::glyph_atlas::GlyphAtlas;
    use crate::hit_path::hit_list::{HitList, HitTarget, TextEditing, WidgetKind, WidgetStates};
    use crate::layout::default_theme::default_theme;
    use crate::layout::header_side::HeaderSide;
    use crate::layout::header_strip::EDGE_INSET_POINTS;
    use crate::layout::widget_identity::widget_id_of;
    use crate::timeline::timeline_operators::{OVERLAYS_POPOVER, PLAY};
    use melyth_interface_draw::draw_list::DrawList;

    use super::*;

    const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

    fn system_atlas() -> GlyphAtlas {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

        GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
    }

    fn hovering(control_id: &str) -> WidgetStates {
        WidgetStates {
            hovered: Some(widget_id_of(control_id)),
            pressed: None,
            dragging: None,
            landing: None,
            editing: TextEditing::default(),
        }
    }

    #[test]
    fn the_header_keeps_its_items_and_their_widths_while_the_scene_holds() {
        let snapshot = TimelineSnapshot::default();
        let mut atlas = system_atlas();
        let theme = default_theme();
        let geometry = TimelineGeometry::of_region(1200.0, 160.0, HeaderSide::Top);
        let mut kept = KeptHeader::default();
        let mut draw = DrawList::default();
        let mut hits = HitList::default();
        let states = WidgetStates::default();
        let mut painter = TimelinePainter::new(&mut draw, &mut hits, &mut atlas, &theme, &states);

        lay_out_header(&mut painter, &geometry, (&snapshot, true), &mut kept, &mut HeaderStrip::default());

        let measured = kept.measured_widths().as_ptr();
        let held = kept.items().as_ptr();
        let hovered = hovering(PLAY);
        let mut second_draw = DrawList::default();
        let mut second_hits = HitList::default();
        let mut again = TimelinePainter::new(&mut second_draw, &mut second_hits, &mut atlas, &theme, &hovered);

        lay_out_header(&mut again, &geometry, (&snapshot, true), &mut kept, &mut HeaderStrip::default());

        assert_eq!(kept.measured_widths().as_ptr(), measured, "the header measured its labels again");
        assert_eq!(kept.items().as_ptr(), held, "the header built its items again");
    }

    #[test]
    fn a_scrubbed_frame_asks_for_no_new_item_list() {
        let snapshot = TimelineSnapshot::default();
        let scrubbed = TimelineSnapshot { current_frame: 97.0, ..TimelineSnapshot::default() };
        let unit = 20.0;

        assert_eq!(playback_shape(&snapshot, unit), playback_shape(&scrubbed, unit));
    }

    #[test]
    fn playing_asks_for_a_new_item_list() {
        let stopped = TimelineSnapshot::default();
        let playing = TimelineSnapshot { playing: true, ..TimelineSnapshot::default() };
        let unit = 20.0;

        assert_ne!(playback_shape(&stopped, unit), playback_shape(&playing, unit));
    }

    #[test]
    fn a_subframe_scene_and_a_preview_range_each_ask_for_a_new_item_list() {
        let plain = TimelineSnapshot::default();
        let subframe = TimelineSnapshot { shows_subframe: true, ..TimelineSnapshot::default() };
        let previewing = TimelineSnapshot { use_preview_range: true, ..TimelineSnapshot::default() };
        let unit = 20.0;

        assert_ne!(playback_shape(&plain, unit), playback_shape(&subframe, unit));
        assert_ne!(playback_shape(&plain, unit), playback_shape(&previewing, unit));
    }

    fn laid_out_targets(snapshot: &TimelineSnapshot) -> Vec<HitTarget> {
        let mut atlas = system_atlas();
        let theme = default_theme();
        let geometry = TimelineGeometry::of_region(1200.0, 160.0, HeaderSide::Top);
        let mut kept = KeptHeader::default();
        let mut draw = DrawList::default();
        let mut hits = HitList::default();
        let states = WidgetStates::default();
        let mut painter = TimelinePainter::new(&mut draw, &mut hits, &mut atlas, &theme, &states);

        lay_out_header(&mut painter, &geometry, (snapshot, true), &mut kept, &mut HeaderStrip::default());

        hits.targets.into_vec()
    }

    #[test]
    fn the_frame_fields_are_number_targets_in_the_one_header_strip() {
        let snapshot = TimelineSnapshot { frame_start: 1, frame_end: 250, ..TimelineSnapshot::default() };
        let targets = laid_out_targets(&snapshot);
        let numbers: Vec<&HitTarget> = targets.iter().filter(|target| target.kind == WidgetKind::Number).collect();
        let paths: Vec<&str> = numbers.iter().map(|target| target.control_id.as_str()).collect();

        assert_eq!(paths, [FRAME_CURRENT_PATH, "scene.frame_start", "scene.frame_end"]);
        assert!(numbers[1].rect.x > numbers[0].rect.x);
        assert!(numbers[2].rect.x > numbers[1].rect.x);
    }

    #[test]
    fn the_frame_fields_take_the_recorded_scale_of_their_rows() {
        let unit = default_theme().widget_unit_points;
        let current_width = |snapshot: &TimelineSnapshot| {
            laid_out_targets(snapshot)
                .iter()
                .find(|target| target.kind == WidgetKind::Number)
                .map(|target| target.rect.width)
                .unwrap_or_default()
        };
        let subframe = TimelineSnapshot { shows_subframe: true, ..TimelineSnapshot::default() };

        assert!((current_width(&TimelineSnapshot::default()) - (0.95 + 3.0) * unit).abs() < 0.5);
        assert!((current_width(&subframe) - (1.15 + 3.0) * unit).abs() < 0.5);
    }

    #[test]
    fn the_trailing_group_ends_the_header_at_its_right_edge() {
        let snapshot = TimelineSnapshot::default();
        let targets = laid_out_targets(&snapshot);
        let geometry = TimelineGeometry::of_region(1200.0, 160.0, HeaderSide::Top);
        let last = targets.last().map(|target| target.control_id.clone()).unwrap_or_default();
        let right_end = targets.iter().map(|target| target.rect.max_x()).fold(0.0_f32, f32::max);

        assert_eq!(last, OVERLAYS_POPOVER);
        assert!(
            right_end >= geometry.header.max_x() - 2.0 * EDGE_INSET_POINTS,
            "the trailing group stopped at {right_end}"
        );
    }

    #[test]
    fn a_preview_range_renames_the_range_fields_and_their_paths() {
        let previewing = TimelineSnapshot { use_preview_range: true, ..TimelineSnapshot::default() };
        let [start, end] = range_fields(&previewing);

        assert_eq!(start.path, "scene.frame_preview_start");
        assert_eq!(start.tooltip, "Preview Range Start Frame");
        assert_eq!(end.path, "scene.frame_preview_end");
        assert_eq!(end.tooltip, "Preview Range End Frame");
    }

    #[test]
    fn a_subframe_scene_shows_two_places_of_the_float_frame() {
        let subframe = TimelineSnapshot { current_frame: 24.25, shows_subframe: true, ..TimelineSnapshot::default() };
        let whole = TimelineSnapshot { current_frame: 24.75, ..TimelineSnapshot::default() };
        let shown = current_frame_field(&subframe);
        let floored = current_frame_field(&whole);

        assert_eq!(shown.path, FRAME_FLOAT_PATH);
        assert_eq!(frame_text_of(shown.frame, shown.places), "24.25");
        assert_eq!(floored.path, FRAME_CURRENT_PATH);
        assert_eq!(frame_text_of(floored.frame, floored.places), "24");
    }

    fn operations_of(rows: &[PanelRow]) -> Vec<String> {
        rows.iter()
            .flat_map(|row| match row {
                PanelRow::Operator { operation, .. } => vec![operation.control_id()],
                other => operations_of(other.child_rows()),
            })
            .collect()
    }

    #[test]
    fn the_header_is_one_bar_of_rows_with_two_spacers_and_the_frame_values_beside_it() {
        let snapshot = TimelineSnapshot { frame_start: 1, frame_end: 250, ..TimelineSnapshot::default() };
        let bar = PlaybackBar::of(&snapshot, true, TIMELINE_SPACE_TYPE);
        let rows = bar.rows(TIMELINE_SPACE, HEADER_REGION);
        let [PanelRow::Bar { children }] = rows.as_slice() else { panic!("the header is not one bar: {rows:?}") };

        let spacers = children.iter().filter(|row| matches!(row, PanelRow::FlexibleSpace)).count();

        assert_eq!(spacers, 2);
        assert_eq!(bar.shown().get("scene.frame_start"), Some(&ShownValue::Whole(1)));
        assert_eq!(bar.shown().get("scene.frame_end"), Some(&ShownValue::Whole(250)));
        assert_eq!(bar.shown().get(USE_PREVIEW_RANGE_PATH), Some(&ShownValue::Flag(false)));
    }

    #[test]
    fn the_timeline_header_draws_the_recorded_rows_in_the_reference_s_order() {
        let snapshot = TimelineSnapshot { shows_markers: true, ..TimelineSnapshot::default() };
        let rows = PlaybackBar::of(&snapshot, true, TIMELINE_SPACE_TYPE).rows(TIMELINE_SPACE, HEADER_REGION);

        assert_eq!(
            operations_of(&rows),
            vec![
                "menu.editor_type",
                "menu.TIME_MT_view",
                "menu.DOPESHEET_MT_marker",
                "popup.TIME_PT_playback",
                "tool_settings.use_keyframe_insert_auto",
                "popup.TIME_PT_auto_keyframing",
                "screen.frame_jump:start",
                "screen.keyframe_jump:previous",
                "screen.animation_play.reverse",
                "screen.animation_play",
                "screen.keyframe_jump:next",
                "screen.frame_jump:end",
                "screen.time_jump:backward",
                "screen.time_jump:forward",
                "popup.TIME_PT_jump",
                "tool_settings.use_snap_playhead",
                "popup.TIME_PT_playhead_snapping",
                "timeline.show_overlays",
                "timeline.overlays",
            ]
        );
    }

    #[test]
    fn playing_swaps_the_two_play_buttons_for_one_pause_button() {
        let playing = TimelineSnapshot { playing: true, ..TimelineSnapshot::default() };
        let operations =
            operations_of(&PlaybackBar::of(&playing, true, TIMELINE_SPACE_TYPE).rows(TIMELINE_SPACE, HEADER_REGION));

        assert_eq!(operations.iter().filter(|operation| operation.as_str() == "screen.animation_play").count(), 1);
        assert!(!operations.iter().any(|operation| operation == "screen.animation_play.reverse"), "{operations:?}");
    }

    #[test]
    fn the_timeline_menus_drop_the_marker_menu_when_markers_are_hidden() {
        let hidden = TimelineSnapshot { shows_markers: false, ..TimelineSnapshot::default() };
        let operations =
            operations_of(&PlaybackBar::of(&hidden, true, TIMELINE_SPACE_TYPE).rows(TIMELINE_SPACE, HEADER_REGION));

        assert!(operations.iter().any(|operation| operation == "menu.TIME_MT_view"), "{operations:?}");
        assert!(!operations.iter().any(|operation| operation == "menu.DOPESHEET_MT_marker"), "{operations:?}");
        assert!(!operations.iter().any(|operation| operation == "menu.DOPESHEET_MT_select"), "{operations:?}");
    }
}
