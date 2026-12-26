use melyth_interface::animation_editors::animation_command::AnimationEditorCommand;
use melyth_interface::animation_editors::animation_editor_kind::AnimationEditorKind;
use melyth_interface::animation_editors::animation_editors_region::AnimationEditorsRegion;
use melyth_interface::animation_editors::animation_snapshot::{
    AnimationEditorsSnapshot, ChannelLine, ChannelLineKind, CurveKeyPoint, CurveLine, FrameRange, MarkerFlag,
};
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent};
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 400.0, scroll_y_points: 0.0 };
const MARKER_BAND_Y: f32 = 389.0;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

struct Pressed {
    region: AnimationEditorsRegion,
    atlas: GlyphAtlas,
}

fn curve_line(key: &str) -> CurveLine {
    let point = CurveKeyPoint { frame: 10.0, left: [5.0, 0.0], right: [15.0, 0.0], ..Default::default() };

    CurveLine {
        key: key.to_owned(),
        name: key.to_owned(),
        reference: None,
        colour: None,
        selected: true,
        locked: false,
        muted: false,
        hidden: false,
        active: true,
        points: vec![point],
        samples: vec![0.0; 100],
        sampled: FrameRange { first: -50.0, last: 150.0 },
        baked_ends: None,
    }
}

fn shown_snapshot() -> AnimationEditorsSnapshot {
    AnimationEditorsSnapshot {
        channels: vec![
            ChannelLine::new("group", "Transform", ChannelLineKind::Group),
            ChannelLine { depth: 1, ..ChannelLine::new("curve.x", "X Location", ChannelLineKind::Curve) },
            ChannelLine { depth: 1, ..ChannelLine::new("curve.y", "Y Location", ChannelLineKind::Curve) },
        ],
        curves: vec![curve_line("curve.x")],
        markers: vec![MarkerFlag { name: "F_10".to_owned(), frame: 10, selected: false, camera: None }],
        current_frame: 25.0,
        view_range: Some(FrameRange { first: 0.0, last: 100.0 }),
        ..AnimationEditorsSnapshot::default()
    }
}

fn held(shift: bool, control: bool, option: bool) -> KeyModifiers {
    KeyModifiers { shift, control, option, ..KeyModifiers::default() }
}

impl Pressed {
    fn on(editor: AnimationEditorKind) -> Result<Self, Box<dyn std::error::Error>> {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;
        let mut pressed =
            Self { region: AnimationEditorsRegion::new(editor, "area.1"), atlas: GlyphAtlas::new(&font_bytes, 2.0)? };

        pressed.region.adopt(shown_snapshot());
        pressed.region.respond(&RegionEvent::Resized {
            width_points: 1200.0,
            height_points: 400.0,
            pixels_per_point: 2.0,
        });
        pressed.region.laid_out(&REGION_VIEW, &mut pressed.atlas);

        Ok(pressed)
    }

    fn row_y(&self, row: usize) -> f32 {
        let geometry = self.region.geometry();

        geometry.row_top(row, 0.0) + 0.5 * geometry.row_step_points
    }

    fn sent(&mut self, events: &[RegionEvent]) -> Vec<RegionCommand> {
        let mut commands = Vec::new();

        for event in events {
            commands.extend(self.region.respond(event).commands);
            self.region.laid_out(&REGION_VIEW, &mut self.atlas);
        }

        commands
    }

    fn dragged(
        &mut self,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        [start, end]: [RegionPoint; 2],
    ) -> Vec<AnimationEditorCommand> {
        let commands = self.sent(&[
            RegionEvent::PointerPressed { point: start, button, modifiers, clicks: 1 },
            RegionEvent::PointerMoved { point: end, modifiers },
            RegionEvent::PointerReleased { point: end, button, modifiers },
        ]);

        commands
            .into_iter()
            .filter_map(|command| match command {
                RegionCommand::RunOperator { operation: PressedOperation::Animation(sent) } => Some(sent),
                _ => None,
            })
            .collect()
    }

    fn clicked(&mut self, modifiers: KeyModifiers, at: RegionPoint) -> Vec<AnimationEditorCommand> {
        self.dragged(LogicalPointerButton::Primary, modifiers, [at, at])
    }
}

fn channel_click(extend: bool, extend_range: bool, children_only: bool) -> AnimationEditorCommand {
    AnimationEditorCommand::ClickChannel { channel: "curve.x".to_owned(), extend, extend_range, children_only }
}

#[test]
fn a_channel_click_replaces_toggles_ranges_or_takes_the_children_by_its_modifiers() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::DopeSheet)?;
    let at = RegionPoint { x: 60.0, y: pressed.row_y(1) };

    for (modifiers, click) in [
        (held(false, false, false), channel_click(false, false, false)),
        (held(true, false, false), channel_click(false, true, false)),
        (held(false, true, false), channel_click(true, false, false)),
        (held(true, true, false), channel_click(false, false, true)),
    ] {
        assert_eq!(pressed.clicked(modifiers, at), vec![click], "{modifiers:?}");
    }

    Ok(())
}

#[test]
fn a_shift_click_in_the_nla_editor_toggles_the_track() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::NonlinearAnimation)?;
    let at = RegionPoint { x: 60.0, y: pressed.row_y(1) };

    assert_eq!(pressed.clicked(held(true, false, false), at), vec![channel_click(true, false, false)]);

    Ok(())
}

#[test]
fn a_drag_in_the_channel_list_boxes_the_rows_it_crosses() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::DopeSheet)?;
    let corners = [RegionPoint { x: 60.0, y: pressed.row_y(1) }, RegionPoint { x: 90.0, y: pressed.row_y(2) }];

    for (modifiers, extend, deselect) in [
        (held(false, false, false), false, false),
        (held(true, false, false), true, false),
        (held(false, true, false), true, true),
    ] {
        let commands = pressed.dragged(LogicalPointerButton::Primary, modifiers, corners);
        let channels = vec!["curve.x".to_owned(), "curve.y".to_owned()];
        let boxed = AnimationEditorCommand::BoxSelectChannels { channels, extend, deselect };

        assert_eq!(commands.last(), Some(&boxed), "{modifiers:?}: {commands:?}");
        assert_eq!(AnimationEditorCommand::from_operator_id(&boxed.operator_id())?, boxed);
    }

    Ok(())
}

#[test]
fn a_drag_over_the_empty_marker_band_boxes_markers_and_a_control_click_takes_one_side() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::DopeSheet)?;
    let start = pressed.region.axes(&pressed.region.geometry()).x_of_frame(20.2);
    let end = pressed.region.axes(&pressed.region.geometry()).x_of_frame(4.8);
    let corners = [RegionPoint { x: start, y: MARKER_BAND_Y }, RegionPoint { x: end, y: MARKER_BAND_Y }];

    for (modifiers, extend, deselect) in [
        (held(false, false, false), false, false),
        (held(true, false, false), true, false),
        (held(false, true, false), false, true),
    ] {
        assert_eq!(
            pressed.dragged(LogicalPointerButton::Primary, modifiers, corners),
            vec![AnimationEditorCommand::BoxSelectMarkers { frames: [5, 20], extend, deselect }],
            "{modifiers:?}"
        );
    }

    for extend in [false, true] {
        assert_eq!(
            pressed.clicked(held(extend, true, false), corners[0]),
            vec![AnimationEditorCommand::SelectSideMarkers { before: true, extend }]
        );
    }

    Ok(())
}

#[test]
fn a_double_click_on_the_marker_band_opens_the_marker_s_name() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::DopeSheet)?;
    let point = RegionPoint { x: 700.0, y: MARKER_BAND_Y };
    let commands = pressed.sent(&[RegionEvent::PointerPressed {
        point,
        button: LogicalPointerButton::Primary,
        modifiers: KeyModifiers::default(),
        clicks: 2,
    }]);

    assert!(
        matches!(
            commands.as_slice(),
            [RegionCommand::RunOperator { operation: PressedOperation::Popover { panel } }]
                if panel == "TOPBAR_PT_name_marker"
        ),
        "{commands:?}"
    );

    Ok(())
}

#[test]
fn control_with_the_right_button_inserts_a_key_on_a_click_and_lassos_on_a_drag() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::Graph)?;
    let at = RegionPoint { x: 700.0, y: 200.0 };
    let away = RegionPoint { x: 760.0, y: 240.0 };

    for shift in [false, true] {
        let modifiers = held(shift, true, false);
        let clicked = pressed.dragged(LogicalPointerButton::Secondary, modifiers, [at, at]);
        let dragged = pressed.dragged(LogicalPointerButton::Secondary, modifiers, [at, away]);

        assert!(
            matches!(clicked.as_slice(), [AnimationEditorCommand::ClickInsertKey { extend, .. }] if *extend == shift),
            "{clicked:?}"
        );
        assert!(
            !dragged.iter().any(|command| matches!(command, AnimationEditorCommand::ClickInsertKey { .. })),
            "{dragged:?}"
        );
    }

    Ok(())
}

#[test]
fn the_graph_editor_picks_one_side_of_the_frame_and_whole_curves() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::Graph)?;
    let axes = pressed.region.axes(&pressed.region.geometry());
    let on_key = RegionPoint { x: axes.x_of_frame(10.0), y: axes.y_of_value(0.0) };
    let off_keys = RegionPoint { x: axes.x_of_frame(60.0), y: on_key.y };

    for extend in [false, true] {
        assert_eq!(
            pressed.clicked(held(extend, true, false), off_keys),
            vec![AnimationEditorCommand::SelectSideKeys { before: false, extend }]
        );
        assert_eq!(
            pressed.clicked(held(extend, true, true), on_key),
            vec![AnimationEditorCommand::ClickWholeCurve { curve: "curve.x".to_owned(), extend }]
        );
        assert!(pressed.clicked(held(extend, true, true), off_keys).is_empty());
    }

    Ok(())
}

#[test]
fn b_boxes_the_part_of_the_editor_that_the_next_drag_starts_in() -> TestOutcome {
    let mut pressed = Pressed::on(AnimationEditorKind::DopeSheet)?;
    let corners = [RegionPoint { x: 60.0, y: pressed.row_y(1) }, RegionPoint { x: 90.0, y: pressed.row_y(1) + 2.0 }];
    let armed = RegionEvent::KeyPressed { key: "b".to_owned(), modifiers: KeyModifiers::default() };

    pressed.sent(&[armed]);

    let channels = vec!["curve.x".to_owned()];

    assert_eq!(
        pressed.dragged(LogicalPointerButton::Primary, held(true, false, false), corners),
        vec![AnimationEditorCommand::BoxSelectChannels { channels, extend: true, deselect: true }]
    );
    assert!(!pressed.region.box_armed);

    Ok(())
}
