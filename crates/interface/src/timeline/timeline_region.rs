use crate::animation_editors::animation_popover_kind::AnimationPopover;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::find_target_with_control;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::HeaderSide;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::popup::hosted_key::HostedPopoverOpening;
use crate::popup::popup_identity::PopupIdentity;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::RegionPoint;

use crate::animation_editors::animation_command::AnimationEditorCommand;
use crate::animation_editors::animation_snapshot::FrameRange;
use crate::animation_editors::timeline_mode_keys::{
    TimelineKeyBox, TimelineKeyDrag, TimelineKeyPlace, finished_key_box, finished_key_drag, moved_key_drag,
    timeline_key_press, timeline_plain_press,
};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::leaf_paint_context::LeafPaintContext;
use crate::timeline::frame_area_layout::lay_out_frame_area;
use crate::timeline::frame_view::FrameView;
use crate::timeline::header_rows::lay_out_header;
use crate::timeline::marker_band::MarkerGesture;
use crate::timeline::timeline_colours::frame_area_back;
use crate::timeline::timeline_geometry::TimelineGeometry;
use crate::timeline::timeline_marker_layout::lay_out_marker_gesture;
use crate::timeline::timeline_operators::{FRAME_CURRENT_PATH, TimelineOperation};
use crate::timeline::timeline_painter::TimelinePainter;
use crate::timeline::timeline_part_tree::{adopt_timeline_changes, adopt_timeline_sections};
use crate::timeline::timeline_snapshot::TimelineSnapshot;
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use std::collections::HashMap;

mod marker_presses;

fn timeline_key_commands(commands: Vec<AnimationEditorCommand>) -> RegionReply {
    let commands: Vec<RegionCommand> =
        commands.into_iter().map(|command| RegionCommand::RunOperator { operation: command.into() }).collect();

    RegionReply { redraw: !commands.is_empty(), commands, ..RegionReply::default() }
}

const SCRUB_GESTURE_BASE: u64 = 1 << 48;
const LARGEST_FRAME: f32 = 1_048_574.0;
const SHIFT_ONLY: KeyModifiers =
    KeyModifiers { shift: true, control: false, option: false, command: false, numeric_pad: false };

#[derive(Clone, Debug, PartialEq)]
enum PointerGesture {
    Scrub { gesture: u64, frame: i64 },
    Pan { last_x: f32 },
    KeyBox(TimelineKeyBox),
    KeyDrag(TimelineKeyDrag),
    Markers(MarkerGesture),
}

#[derive(Clone)]
pub struct TimelineRegion {
    snapshot: TimelineSnapshot,
    frame_range: Option<FrameRange>,
    adopted_view_range: Option<FrameRange>,
    behaviour: WidgetBehaviour,
    gesture: Option<PointerGesture>,
    pointer: Option<RegionPoint>,
    scrub_count: u64,
    theme: DrawnTheme,
    view: RegionView,
    laid_out: LaidOutRegion,
    kept_header: KeptHeader,
    header_strip: HeaderStrip,
    part_tree: SectionedPartTree,
    pending_changes: Vec<FieldKey>,
    fresh: bool,
    painted: bool,
    shows_menus: bool,
    header_side: HeaderSide,
}

impl Default for TimelineRegion {
    fn default() -> Self {
        Self::new()
    }
}

impl TimelineRegion {
    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_strip.tree()]
    }

    pub fn new() -> Self {
        Self {
            snapshot: TimelineSnapshot::default(),
            frame_range: None,
            adopted_view_range: None,
            behaviour: WidgetBehaviour::new(),
            gesture: None,
            pointer: None,
            scrub_count: 0,
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            kept_header: KeptHeader::default(),
            header_strip: HeaderStrip::default(),
            part_tree: SectionedPartTree::new(TreePartId::TIMELINE),
            pending_changes: Vec::new(),
            fresh: false,
            painted: false,
            shows_menus: true,
            header_side: HeaderSide::Top,
        }
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus != self.shows_menus {
            self.shows_menus = shows_menus;
            self.forget_layout();
        }
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if side != self.header_side {
            self.header_side = side;
            self.forget_layout();
        }
    }

    fn geometry(&self) -> TimelineGeometry {
        TimelineGeometry::of_region(self.view.width_points, self.view.height_points, self.header_side)
    }

    pub fn note_changed_keys(&mut self, changed: &[FieldKey]) {
        self.pending_changes.extend_from_slice(changed);
    }

    pub fn snapshot(&self) -> &TimelineSnapshot {
        &self.snapshot
    }

    pub fn adopt(&mut self, snapshot: TimelineSnapshot) {
        let mut snapshot = snapshot;

        if let Some(PointerGesture::Scrub { frame, .. }) = self.gesture.clone() {
            snapshot.current_frame = frame as f32;
        }
        if snapshot.view_range != self.adopted_view_range {
            self.adopted_view_range = snapshot.view_range;
            if let Some(range) = snapshot.view_range {
                self.frame_range = Some(range);
                self.forget_layout();
            }
        }
        if self.frame_range.is_none() {
            self.frame_range = Some(FrameView::opening(snapshot.frame_start, snapshot.frame_end, 0.0).range);
        }
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn shared_frames(&self) -> Option<FrameRange> {
        self.frame_range.filter(|_| self.snapshot.locks_time)
    }

    pub fn adopt_shared_frames(&mut self, frames: FrameRange) {
        self.frame_range = Some(frames);
        self.forget_layout();
    }

    pub fn view_range(&self) -> FrameRange {
        self.frame_view().range
    }

    pub fn points_per_frame(&self) -> f32 {
        self.frame_view().points_per_frame()
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let frame_view = self.frame_view();
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(frame_area_back());
        hits.targets.clear();

        let mut painter = TimelinePainter::new(&mut draw, &mut hits, atlas, &self.theme, self.behaviour.states());
        let mut cuts = SectionCuts::default();

        lay_out_frame_area(&mut painter, &geometry, &self.snapshot, &frame_view);

        if let Some(PointerGesture::Markers(held)) = &self.gesture {
            lay_out_marker_gesture(&mut painter, geometry.frame_area, held);
        }

        cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());

        lay_out_header(
            &mut painter,
            &geometry,
            (&self.snapshot, self.shows_menus),
            &mut self.kept_header,
            &mut self.header_strip,
        );
        cuts.cut(RegionType::Header, painter.draw.items.len(), painter.hits.targets.len());

        let laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
        let sections = cuts.into_sections();

        let reads =
            crate::tree::sectioned_part_tree::SectionReads::of(self.header_strip.tree().widget_reads(), &|region| {
                self.reads_of(region)
            });

        let changed = std::mem::take(&mut self.pending_changes);
        let no_values = HashMap::new();
        let mut context = LeafPaintContext {
            values: &no_values,
            states: self.behaviour.states(),
            theme: &self.theme,
            atlas,
            property_split: false,
            zoom: 1.0,
        };
        let patched = adopt_timeline_changes(&mut self.part_tree, &changed, &laid_out, &sections, &reads, &mut context);

        if patched.is_none() {
            adopt_timeline_sections(&mut self.part_tree, &laid_out, &sections, &reads);
        }

        self.laid_out = laid_out;
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let geometry = self.geometry();
        let editing_text = self.behaviour.states().editing.widget.is_some();

        if !editing_text && let Some(answered) = self.answered_over_markers(event) {
            return answered;
        }

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, .. }
                if !editing_text && *modifiers == KeyModifiers::default() && geometry.scrub_strip.contains(*point) =>
            {
                self.begin_scrub(*point, &geometry)
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Secondary, modifiers, .. }
                if !editing_text && *modifiers == SHIFT_ONLY && geometry.frame_area.contains(*point) =>
            {
                self.begin_scrub(*point, &geometry)
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, modifiers, .. }
                if !editing_text && *modifiers != KeyModifiers::default() && geometry.keys_area().contains(*point) =>
            {
                self.press_keys(*point, *modifiers, &geometry)
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. }
                if !editing_text && geometry.keys_area().contains(*point) =>
            {
                self.press_keys_plainly(*point, &geometry)
            }
            RegionEvent::PointerPressed { button: LogicalPointerButton::Secondary, .. }
                if matches!(self.gesture, Some(PointerGesture::KeyDrag(_))) =>
            {
                self.cancel_key_drag()
            }
            RegionEvent::PointerPressed { point, button: LogicalPointerButton::Middle, .. }
                if geometry.frame_area.contains(*point) =>
            {
                self.gesture = Some(PointerGesture::Pan { last_x: point.x });

                RegionReply::default()
            }
            RegionEvent::PointerMoved { point, .. } if self.gesture.is_some() => self.move_gesture(*point, &geometry),
            RegionEvent::PointerReleased { point, .. } if self.gesture.is_some() => {
                self.finish_gesture(*point, &geometry)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } if geometry.header.contains(*point) => {
                self.scroll_header(*delta_x_points, *delta_y_points)
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry)
            }
            _ => self.respond_with_widgets(event),
        }
    }

    fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);
        let hits = &self.laid_out.hits;

        for command in &mut reply.commands {
            if let RegionCommand::RunOperator { operation: PressedOperation::Timeline(TimelineOperation::Overlays) } =
                command
                && let Some(target) = find_target_with_control(hits, TimelineOperation::Overlays.operator_id())
            {
                let opening = HostedPopoverOpening::Animation {
                    popover: AnimationPopover::DopeSheetOverlays,
                    search_focused: false,
                };

                *command = RegionCommand::OpenHostedPopover { popover: opening, below: target.rect };

                continue;
            }

            let RegionCommand::RunOperator { operation: PressedOperation::Timeline(TimelineOperation::Popup(popup)) } =
                command
            else {
                continue;
            };

            let popup = *popup;
            let Some(anchor) = find_target_with_control(hits, popup.control_id()).map(|target| target.rect) else {
                continue;
            };

            *command =
                RegionCommand::OpenPopup { popup: PopupIdentity::Recorded { id: popup.panel_id().to_owned() }, anchor };
        }

        if &states_before != self.behaviour.states() {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn begin_scrub(&mut self, point: RegionPoint, geometry: &TimelineGeometry) -> RegionReply {
        self.scrub_count += 1;

        let gesture = SCRUB_GESTURE_BASE + self.scrub_count;
        let frame = self.frame_under(point, geometry);

        self.gesture = Some(PointerGesture::Scrub { gesture, frame });

        self.scrub_to(frame, gesture)
    }

    fn move_gesture(&mut self, point: RegionPoint, geometry: &TimelineGeometry) -> RegionReply {
        match self.gesture.clone() {
            Some(PointerGesture::Scrub { gesture, frame }) => {
                let under = self.frame_under(point, geometry);
                if under == frame {
                    return RegionReply::default();
                }

                self.gesture = Some(PointerGesture::Scrub { gesture, frame: under });

                self.scrub_to(under, gesture)
            }
            Some(PointerGesture::Pan { last_x }) => {
                let mut frame_view = self.frame_view();

                frame_view.pan_by_points(point.x - last_x);
                self.frame_range = Some(frame_view.range);
                self.gesture = Some(PointerGesture::Pan { last_x: point.x });
                self.forget_layout();

                RegionReply { redraw: true, ..RegionReply::default() }
            }
            Some(PointerGesture::KeyDrag(mut drag)) => {
                let frame = self.frame_view().frame_at_x(point.x - geometry.frame_area.x);
                let commands = moved_key_drag(&mut drag, point, frame);

                self.gesture = Some(PointerGesture::KeyDrag(drag));

                timeline_key_commands(commands)
            }
            Some(PointerGesture::KeyBox(_) | PointerGesture::Markers(_)) | None => RegionReply::default(),
        }
    }

    fn press_keys(&mut self, point: RegionPoint, modifiers: KeyModifiers, geometry: &TimelineGeometry) -> RegionReply {
        let frame_view = self.frame_view();
        let place = TimelineKeyPlace {
            point,
            frame: frame_view.frame_at_x(point.x - geometry.frame_area.x),
            current_frame: self.snapshot.current_frame,
            points_per_frame: frame_view.points_per_frame(),
        };
        let key_frames: Vec<f32> = self.snapshot.key_frames.iter().map(|key| key.frame).collect();
        let press = timeline_key_press(modifiers, place, &key_frames);

        self.gesture = press.key_box.map(PointerGesture::KeyBox);

        timeline_key_commands(press.immediate)
    }

    fn press_keys_plainly(&mut self, point: RegionPoint, geometry: &TimelineGeometry) -> RegionReply {
        let frame_view = self.frame_view();
        let place = TimelineKeyPlace {
            point,
            frame: frame_view.frame_at_x(point.x - geometry.frame_area.x),
            current_frame: self.snapshot.current_frame,
            points_per_frame: frame_view.points_per_frame(),
        };
        let keys: Vec<(f32, bool)> = self.snapshot.key_frames.iter().map(|key| (key.frame, key.selected)).collect();
        let press = timeline_plain_press(place, &keys);

        self.gesture = match (press.key_drag, press.key_box) {
            (Some(drag), _) => Some(PointerGesture::KeyDrag(drag)),
            (None, key_box) => key_box.map(PointerGesture::KeyBox),
        };

        timeline_key_commands(press.immediate)
    }

    fn cancel_key_drag(&mut self) -> RegionReply {
        let Some(PointerGesture::KeyDrag(drag)) = self.gesture.take() else {
            return RegionReply::default();
        };

        timeline_key_commands(finished_key_drag(drag, true).into_iter().collect())
    }

    fn finish_gesture(&mut self, point: RegionPoint, geometry: &TimelineGeometry) -> RegionReply {
        if let Some(PointerGesture::KeyDrag(drag)) = self.gesture.clone() {
            self.gesture = None;

            return timeline_key_commands(finished_key_drag(drag, false).into_iter().collect());
        }

        let Some(PointerGesture::KeyBox(key_box)) = self.gesture.take() else {
            return RegionReply::default();
        };

        let end_frame = self.frame_view().frame_at_x(point.x - geometry.frame_area.x);

        timeline_key_commands(finished_key_box(key_box, point, end_frame).into_iter().collect())
    }

    fn scrub_to(&mut self, frame: i64, gesture: u64) -> RegionReply {
        let shown_frame = frame as f32;
        if shown_frame == self.snapshot.current_frame {
            return RegionReply::default();
        }

        self.snapshot.current_frame = shown_frame;
        self.forget_layout();

        RegionReply {
            redraw: true,
            commands: vec![RegionCommand::SetProperty {
                field: FRAME_CURRENT_PATH.to_owned().into(),
                value: ShownValue::Whole(frame),
                gesture: Some(gesture),
            }],
            ..RegionReply::default()
        }
    }

    fn scroll(&mut self, point: RegionPoint, delta_x: f32, delta_y: f32, geometry: &TimelineGeometry) -> RegionReply {
        if !geometry.frame_area.contains(point) || (delta_x == 0.0 && delta_y == 0.0) {
            return RegionReply::default();
        }

        let mut frame_view = self.frame_view();

        frame_view.pan_by_points(delta_x);
        frame_view.zoom_by_scroll(delta_y, point.x - geometry.frame_area.x);
        self.frame_range = Some(frame_view.range);
        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn scroll_header(&mut self, delta_x_points: f32, delta_y_points: f32) -> RegionReply {
        if !self.header_strip.scrolled(delta_x_points, delta_y_points) {
            return RegionReply::default();
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    fn frame_under(&self, point: RegionPoint, geometry: &TimelineGeometry) -> i64 {
        let frame = self.frame_view().frame_at_x(point.x - geometry.frame_area.x);

        frame.round().clamp(-LARGEST_FRAME, LARGEST_FRAME) as i64
    }

    fn frame_view(&self) -> FrameView {
        let range = self
            .frame_range
            .unwrap_or_else(|| FrameView::opening(self.snapshot.frame_start, self.snapshot.frame_end, 0.0).range);

        FrameView { range, width_points: self.view.width_points.max(0.0) }
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
