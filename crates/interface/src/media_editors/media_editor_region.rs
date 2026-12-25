use std::collections::HashMap;

use crate::animation_editors::animation_snapshot::FrameRange;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetId};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::region::live_property::LiveProperty;
use crate::timeline::frame_view::FrameView;
use crate::timeline::timeline_operators::FRAME_CURRENT_PATH;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::media_editors::canvas_layout::{clip_picture_rect, lay_out_clip_canvas, lay_out_notice};
use crate::media_editors::clip_canvas_snapshot::ClipEditorView;
use crate::media_editors::footer_controls::FooterControls;
use crate::media_editors::footer_layout::{FooterInputs, lay_out_footer};
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{
    FrameTiming, MediaContent, MediaEditor, MediaEditorSnapshot, SequencerStrip,
};
use crate::media_editors::media_geometry::{CHANNEL_HEIGHT_POINTS, MediaGeometry};
use crate::media_editors::media_header_rows::{HEADER_CHOICES_PREFIX, header_choice_command, lay_out_header};
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::media_editors::sequencer_key_bindings::{
    EDITOR_SCOPE, PREVIEW_SCOPE, SEQUENCER_SCOPE, SequencerKeyOperation, sequencer_key_operation,
};
use crate::media_editors::sequencer_layout::{SequencerView, StripOffset, lay_out_sequencer};
use crate::media_editors::sequencer_preview_layout::{lay_out_preview_border, lay_out_sequencer_preview};
use crate::media_editors::sequencer_preview_view::{PreviewView, SequencerViewNavigation};
use crate::media_editors::side_columns_layout::{lay_out_tab_strip, lay_out_tool_column};
use crate::media_editors::sidebar_panels::SidebarPanels;
use crate::tree::node_id::TreePartId;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

const SCRUB_GESTURE_BASE: u64 = 1 << 49;
const LARGEST_FRAME: f32 = 1_048_574.0;
const DRAG_THRESHOLD_POINTS: f32 = 3.0;
const ZOOM_SCROLL_PER_DOUBLING: f32 = 100.0;
const FRAME_SELECTED_MARGIN_SECONDS: f32 = 1.0;

#[derive(Clone, Debug, PartialEq)]
enum PointerGesture {
    Scrub { gesture: u64, frame: i64 },
    Pan { last: RegionPoint },
    StripPress { start: RegionPoint, offset: StripOffset, was_selected: bool, extend: bool, dragging: bool },
    BackgroundPress,
    Widget { widget: WidgetId, press: MediaWidgetPress },
    Sidebar,
    PreviewPan { last: RegionPoint },
    PreviewBorder { start: [f32; 2], corner: [f32; 2] },
}

#[derive(Clone)]
pub struct MediaEditorRegion {
    body_tree: crate::tree::placed_tree::PlacedTree,
    snapshot: MediaEditorSnapshot,
    view: RegionView,
    theme: DrawnTheme,
    laid_out: LaidOutRegion,
    fresh: bool,
    shows_menus: bool,
    painted: bool,
    frame_range: Option<FrameRange>,
    channel_scroll_points: f32,
    sidebar: SidebarPanels,
    footer: FooterControls,
    hovered: Option<WidgetId>,
    kept_header: KeptHeader,
    header: HeaderStrip,
    gesture: Option<PointerGesture>,
    scrub_count: u64,
    preview_view: Option<PreviewView>,
    last_pointer: Option<RegionPoint>,
    part_tree: SectionedPartTree,
}

impl Default for MediaEditorRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn run_operator(reply: &mut RegionReply, operator: &MediaEditorOperator) {
    reply.commands.push(RegionCommand::RunOperator { operation: operator.clone().into() });
    reply.redraw = true;
}

fn press_of(target: &HitTarget) -> Option<(WidgetId, bool, PressedOperation)> {
    let HitAction::RunOperator { operation } = &target.action else { return None };

    Some((target.widget, target.enabled, operation.clone()))
}

fn is_chosen_in_region(press: &MediaWidgetPress) -> bool {
    matches!(
        press,
        MediaWidgetPress::SidebarTab { .. }
            | MediaWidgetPress::ChannelMute { .. }
            | MediaWidgetPress::ChannelLock { .. }
    )
}

fn merge_reply(into: &mut RegionReply, from: RegionReply) {
    into.redraw |= from.redraw;
    into.cursor = from.cursor;
    into.hides_cursor |= from.hides_cursor;
    if from.tooltip.is_some() {
        into.tooltip = from.tooltip;
    }

    into.commands.extend(from.commands);
}

fn timing_of(snapshot: &MediaEditorSnapshot) -> Option<&FrameTiming> {
    match &snapshot.content {
        MediaContent::Sequencer { timing, .. } => Some(timing),
        MediaContent::Clip { .. } => None,
    }
}

mod media_editor_preview;
mod media_part_tree;

impl MediaEditorRegion {
    pub fn body_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![&self.body_tree]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header.tree()]
    }

    pub fn new() -> Self {
        Self {
            body_tree: crate::tree::placed_tree::PlacedTree::default(),
            snapshot: MediaEditorSnapshot::default(),
            view: RegionView::default(),
            theme: default_theme(),
            laid_out: LaidOutRegion::default(),
            fresh: false,
            shows_menus: true,
            painted: false,
            frame_range: None,
            channel_scroll_points: 0.0,
            sidebar: SidebarPanels::new(),
            footer: FooterControls::new(),
            hovered: None,
            kept_header: KeptHeader::default(),
            header: HeaderStrip::default(),
            gesture: None,
            scrub_count: 0,
            preview_view: None,
            last_pointer: None,
            part_tree: SectionedPartTree::new(TreePartId::MEDIA),
        }
    }

    pub fn snapshot(&self) -> &MediaEditorSnapshot {
        &self.snapshot
    }

    pub fn adopt(&mut self, snapshot: MediaEditorSnapshot) {
        let mut snapshot = snapshot;

        if let (Some(PointerGesture::Scrub { frame, .. }), MediaContent::Sequencer { timing, .. }) =
            (&self.gesture, &mut snapshot.content)
        {
            timing.current_frame = *frame as f32;
        }
        if snapshot == self.snapshot {
            return;
        }

        if snapshot.editor() != self.snapshot.editor() {
            self.frame_range = None;
            self.channel_scroll_points = 0.0;
            self.gesture = None;
            self.preview_view = None;
        }
        if snapshot.sequencer_preview().is_some_and(|preview| preview.zooms_to_fit) {
            self.preview_view = None;
        }

        let keeps_tab = snapshot.sidebar_tabs.iter().any(|tab| tab.tab == self.sidebar.tab());

        if !keeps_tab && let Some(first) = snapshot.sidebar_tabs.first() {
            self.sidebar.show_tab(&first.tab);
        }

        self.snapshot = snapshot;
        self.forget_layout();
    }

    pub fn view_range(&self) -> FrameRange {
        self.frame_view(&self.geometry()).range
    }

    pub fn channel_scroll_points(&self) -> f32 {
        self.channel_scroll_points
    }

    pub fn sidebar_tab(&self) -> &str {
        self.sidebar.tab()
    }

    pub fn clip_picture_rect(&self) -> Option<PointRect> {
        let MediaContent::Clip { clip: Some(clip) } = &self.snapshot.content else { return None };

        if clip.view != ClipEditorView::Clip {
            return None;
        }

        clip_picture_rect(self.geometry().main, clip)
    }

    pub fn sidebar_property_paths(&self) -> &[String] {
        self.sidebar.property_paths()
    }

    pub fn sidebar_needs_values(&self, revision: u64) -> bool {
        self.snapshot.regions.sidebar && self.sidebar.needs_values(revision)
    }

    pub fn adopt_sidebar_values(&mut self, revision: u64, live: HashMap<String, LiveProperty>) {
        self.sidebar.adopt_values(revision, live);
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted || (self.snapshot.regions.sidebar && self.sidebar.needs_paint())
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn adopt_region_sides(&mut self, header_on_bottom: bool, footer_on_top: bool) {
        let regions = &mut self.snapshot.regions;

        if regions.header_on_bottom == header_on_bottom && regions.footer_on_top == footer_on_top {
            return;
        }

        regions.header_on_bottom = header_on_bottom;
        regions.footer_on_top = footer_on_top;
        self.fresh = false;
    }

    pub fn hide_header(&mut self) {
        self.snapshot.regions.header = false;
        self.fresh = false;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let Some(hovered) = self.hovered else { return self.footer.hovered_tooltip() };

        self.laid_out.hits.targets.iter().rev().find(|target| target.widget == hovered)?.tooltip.as_deref()
    }

    fn geometry(&self) -> MediaGeometry {
        MediaGeometry::of_region(
            self.snapshot.editor(),
            self.snapshot.regions,
            self.snapshot.sequencer_view(),
            self.view.width_points,
            self.view.height_points,
        )
    }

    fn frame_view(&self, geometry: &MediaGeometry) -> FrameView {
        let range = self.frame_range.unwrap_or_else(|| {
            let timing = timing_of(&self.snapshot).copied().unwrap_or_default();

            FrameView::opening(timing.frame_start, timing.frame_end, 0.0).range
        });

        FrameView { range, width_points: geometry.rows.width.max(0.0) }
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view.width_points = view.width_points;
            self.view.height_points = view.height_points;
            self.forget_layout();
        }
        if self.snapshot.regions.sidebar && self.sidebar.needs_paint() {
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
        let frame_view = self.frame_view(&geometry);
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = None;
        hits.targets.clear();
        self.sidebar.place(geometry.sidebar_panels.unwrap_or_default());

        let pressed = match &self.gesture {
            Some(PointerGesture::Widget { widget, .. }) => Some(*widget),
            _ => None,
        };
        let offset = match &self.gesture {
            Some(PointerGesture::StripPress { offset, .. }) => Some(offset),
            _ => None,
        };

        let mut painter = MediaPainter::new(&mut draw, &mut hits, atlas, &self.theme, self.hovered, pressed);
        let mut cuts = SectionCuts::default();

        match &self.snapshot.content {
            MediaContent::Sequencer { timing, strips, channels, channel_edits_arrive, view, preview, .. } => {
                if view.shows_timeline() {
                    let shown = SequencerView {
                        timing,
                        strips,
                        channels,
                        channel_edits_arrive: channel_edits_arrive.as_deref(),
                        frames: frame_view,
                        channel_scroll_points: self.channel_scroll_points,
                        offset,
                    };

                    lay_out_sequencer(&mut painter, &geometry, &shown);
                }

                if let (Some(area), Some(shown)) = (geometry.preview, preview.as_ref()) {
                    let placed = self.preview_view.unwrap_or_else(|| PreviewView::fitted_to(area, shown));
                    let drawn_border = match &self.gesture {
                        Some(PointerGesture::PreviewBorder { start, corner }) => Some((*start, *corner)),
                        _ => None,
                    };

                    lay_out_sequencer_preview(&mut painter, area, placed, shown);

                    if let Some((start, corner)) = drawn_border {
                        lay_out_preview_border(&mut painter, area, placed, (start, corner));
                    }
                }

                if let Some(notice) = &self.snapshot.notice {
                    let area = if view.shows_timeline() { geometry.rows } else { geometry.main };

                    lay_out_notice(&mut painter, area, notice);
                }
            }
            MediaContent::Clip { clip } => {
                lay_out_clip_canvas(&mut painter, geometry.main, clip.as_ref());
                if let Some(notice) = &self.snapshot.notice {
                    lay_out_notice(&mut painter, geometry.main, notice);
                }
            }
        }

        painter.cut(&mut cuts, RegionType::Window);
        if let Some(toolbar) = geometry.toolbar {
            lay_out_tool_column(&mut painter, toolbar, &self.snapshot.tools);
        }

        painter.cut(&mut cuts, RegionType::Tools);
        if geometry.sidebar_panels.is_some() {
            self.sidebar.append_into(&mut painter);
        }
        if let Some(strip) = geometry.tab_strip {
            lay_out_tab_strip(&mut painter, strip, &self.snapshot.sidebar_tabs, self.sidebar.tab());
        }

        painter.cut(&mut cuts, RegionType::Ui);

        let shown = (&self.snapshot, self.shows_menus);

        lay_out_header(&mut painter, geometry.header, shown, &mut self.kept_header, &mut self.header);
        painter.cut(&mut cuts, RegionType::Header);

        let placed = painter.placer.take();

        let mut footer_hits = std::mem::take(&mut self.footer.hits);

        footer_hits.targets.clear();
        if let (Some(footer), MediaContent::Sequencer { timing, playback, .. }) =
            (geometry.footer, &self.snapshot.content)
        {
            let states = self.footer.states().clone();
            let inputs = FooterInputs { timing, playback: *playback, states: &states };
            let mut painter =
                MediaPainter::new(&mut draw, &mut footer_hits, atlas, &self.theme, states.hovered, states.pressed);

            lay_out_footer(&mut painter, footer, &inputs, &mut self.footer.kept, &mut self.footer.strip);
        }

        hits.targets.extend(footer_hits.targets.iter().cloned());
        self.footer.hits = footer_hits;
        cuts.cut(RegionType::Footer, draw.items.len(), hits.targets.len());

        let targets: Vec<_> = hits.targets.iter().cloned().collect();

        self.body_tree = crate::tree::placed_tree::PlacedTree::of_placed(&draw.items, &targets, &placed);

        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
        self.adopt_part_tree(&cuts.into_sections());
    }

    fn target_at(&self, point: RegionPoint) -> Option<&HitTarget> {
        self.laid_out.hits.target_at(point)
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        let geometry = self.geometry();
        let mut reply = RegionReply::default();

        match event {
            RegionEvent::Resized { width_points, height_points, .. } => {
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();
                reply.redraw = true;
            }
            RegionEvent::PointerPressed { point, .. }
                if self.footer.is_editing() || geometry.footer.is_some_and(|footer| footer.contains(*point)) =>
            {
                self.respond_in_footer(event, &mut reply)
            }
            RegionEvent::PointerPressed { point, button, modifiers, .. } => {
                self.last_pointer = Some(*point);
                self.press_pointer(*point, *button, *modifiers, &geometry, &mut reply)
            }
            RegionEvent::PointerMoved { point, .. } => {
                let held = self.footer.holds_pointer();

                self.last_pointer = Some(*point);

                self.respond_in_footer(event, &mut reply);

                if !held {
                    self.move_pointer(event, *point, &geometry, &mut reply);
                }
            }
            RegionEvent::PointerReleased { .. } if self.footer.holds_pointer() => {
                self.respond_in_footer(event, &mut reply)
            }
            RegionEvent::PointerReleased { point, .. } => self.release_pointer(event, *point, &mut reply),
            RegionEvent::PointerLeft => {
                self.set_hovered(None, &mut reply);
                self.respond_in_footer(event, &mut reply);
                merge_reply(&mut reply, self.sidebar.respond(event));
            }
            RegionEvent::KeyPressed { .. } | RegionEvent::TextTyped { .. } if self.footer.is_editing() => {
                self.respond_in_footer(event, &mut reply)
            }
            RegionEvent::KeyPressed { key, modifiers } if self.snapshot.editor() == MediaEditor::Sequencer => {
                self.press_key(key, *modifiers, &geometry, &mut reply)
            }
            RegionEvent::Scrolled { point, .. }
            | RegionEvent::ModifiedScroll { point, .. }
            | RegionEvent::Magnified { point, .. }
                if self.sidebar.contains(*point) =>
            {
                merge_reply(&mut reply, self.sidebar.respond(event))
            }
            RegionEvent::Scrolled { point, delta_x_points, delta_y_points } => {
                self.scroll(*point, *delta_x_points, *delta_y_points, &geometry, &mut reply)
            }
            RegionEvent::ModifiedScroll { point, delta_x_points, delta_y_points, modifiers } => {
                if modifiers.control || modifiers.command {
                    self.zoom(*point, *delta_y_points + *delta_x_points, &geometry, &mut reply);
                } else if modifiers.shift {
                    self.scroll_channels(*point, *delta_y_points, &geometry, &mut reply);
                } else {
                    self.scroll(*point, *delta_x_points, *delta_y_points, &geometry, &mut reply);
                }
            }
            RegionEvent::Magnified { point, scale_delta } if *scale_delta > -1.0 => {
                self.zoom(*point, ZOOM_SCROLL_PER_DOUBLING * (1.0 + *scale_delta).ln(), &geometry, &mut reply)
            }
            RegionEvent::Magnified { .. } => {}
            RegionEvent::MenuChosen { control_id, choice } if control_id.starts_with(HEADER_CHOICES_PREFIX) => {
                reply.commands.extend(header_choice_command(control_id, choice));
                reply.redraw = true;
            }
            RegionEvent::ColourChosen { .. }
            | RegionEvent::KeyPressed { .. }
            | RegionEvent::TextTyped { .. }
            | RegionEvent::MenuChosen { .. }
            | RegionEvent::MenuDismissed { .. } => merge_reply(&mut reply, self.sidebar.respond(event)),
        }

        if self.snapshot.regions.sidebar && self.sidebar.needs_paint() {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn respond_in_footer(&mut self, event: &RegionEvent, reply: &mut RegionReply) {
        let (footer_reply, changed) = self.footer.respond(event);

        if changed {
            self.forget_layout();
            reply.redraw = true;
        }

        merge_reply(reply, footer_reply);
    }

    fn set_hovered(&mut self, hovered: Option<WidgetId>, reply: &mut RegionReply) {
        if hovered == self.hovered {
            return;
        }

        self.hovered = hovered;
        self.forget_layout();
        reply.redraw = true;
        reply.tooltip = self.hovered_tooltip().map(str::to_owned);
    }

    fn press_pointer(
        &mut self,
        point: RegionPoint,
        button: LogicalPointerButton,
        modifiers: KeyModifiers,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        if self.sidebar.contains(point) && geometry.sidebar_panels.is_some() {
            self.gesture = Some(PointerGesture::Sidebar);
            merge_reply(
                reply,
                self.sidebar.respond(&RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 }),
            );

            return;
        }

        let in_preview = geometry.preview.is_some_and(|area| area.contains(point));
        if in_preview {
            self.press_in_preview(point, button, geometry, reply);
            return;
        }

        let in_strips = self.snapshot.editor() == MediaEditor::Sequencer && geometry.strip_area.contains(point);
        if button == LogicalPointerButton::Middle && in_strips {
            self.gesture = Some(PointerGesture::Pan { last: point });
            return;
        }
        if button != LogicalPointerButton::Primary {
            return;
        }

        let pressed = self.target_at(point).and_then(press_of);

        match pressed {
            Some((_, _, PressedOperation::MediaWidget(MediaWidgetPress::Strip { strip }))) => {
                self.press_strip(point, strip, modifiers.shift, reply);
            }
            Some((widget, true, PressedOperation::MediaWidget(press))) if is_chosen_in_region(&press) => {
                self.gesture = Some(PointerGesture::Widget { widget, press });
                self.forget_layout();
                reply.redraw = true;
            }
            Some((_, true, PressedOperation::MediaWidget(MediaWidgetPress::Tool { .. }))) => {}
            Some((_, true, PressedOperation::OpenChoices { menu, choices })) => {
                let below = self.target_at(point).map_or_else(PointRect::default, |target| target.rect);

                reply.commands.push(RegionCommand::OpenOperationMenu { control_id: menu.id(), choices, below });
            }
            Some((_, true, operation)) => {
                reply.commands.push(RegionCommand::RunOperator { operation });
                reply.redraw = true;
            }
            Some(_) => {}
            None if geometry.scrub_strip.contains(point) => self.begin_scrub(point, geometry, reply),
            None if geometry.rows.contains(point) && in_strips => self.gesture = Some(PointerGesture::BackgroundPress),
            None => {}
        }
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, geometry: &MediaGeometry, reply: &mut RegionReply) {
        if key == "escape" && self.gesture.take().is_some() {
            self.forget_layout();
            reply.redraw = true;

            return;
        }

        let scopes: &[&str] = match self.pointer_is_in_preview(geometry) {
            true => &[PREVIEW_SCOPE, EDITOR_SCOPE],
            false => &[SEQUENCER_SCOPE, EDITOR_SCOPE],
        };
        let Some(key_operation) = sequencer_key_operation(scopes, key, modifiers) else { return };

        match key_operation {
            SequencerKeyOperation::DrawPreviewBorder => self.begin_preview_border(geometry, reply),
            SequencerKeyOperation::Navigate(navigation) => self.run_view_navigation(navigation, geometry, reply),
            SequencerKeyOperation::Run(operation) => {
                reply.commands.push(RegionCommand::RunOperator { operation });
                reply.redraw = true;
            }
        }
    }

    fn run_view_navigation(
        &mut self,
        navigation: SequencerViewNavigation,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        match navigation {
            SequencerViewNavigation::FrameAll => self.frame_every_strip(),
            SequencerViewNavigation::FrameSelected => self.frame_selected_strips(geometry),
            SequencerViewNavigation::GoToCurrentFrame => self.centre_on_current_frame(geometry),
            SequencerViewNavigation::FitPreviewInWindow => self.preview_view = None,
            SequencerViewNavigation::ZoomRatio { ratio } => self.zoom_preview_to_ratio(geometry, ratio),
        }

        self.forget_layout();
        reply.redraw = true;
    }

    fn timeline_bounds(&self) -> Option<(f32, f32)> {
        let MediaContent::Sequencer { timing, strips, .. } = &self.snapshot.content else { return None };

        let mut first = timing.frame_start as f32;
        let mut last = timing.frame_end as f32 + 1.0;

        for strip in strips {
            first = first.min(strip.frame_start - 1.0);
            last = last.max(strip.frame_end + 1.0);
        }

        Some((first, last))
    }

    fn frame_every_strip(&mut self) {
        let Some((first, last)) = self.timeline_bounds() else { return };

        self.frame_range = Some(FrameRange { first, last: last.max(first + 1.0) });
        self.channel_scroll_points = 0.0;
    }

    fn frame_selected_strips(&mut self, geometry: &MediaGeometry) {
        let MediaContent::Sequencer { timing, strips, .. } = &self.snapshot.content else { return };

        let selected: Vec<&SequencerStrip> = strips.iter().filter(|strip| strip.selected).collect();
        if selected.is_empty() {
            return;
        }

        let margin = FRAME_SELECTED_MARGIN_SECONDS * timing.frames_per_second.max(1.0);
        let first = selected.iter().fold(f32::MAX, |low, strip| low.min(strip.frame_start)) - margin;
        let last = selected.iter().fold(f32::MIN, |high, strip| high.max(strip.frame_end)) + margin;
        let lowest_channel = selected.iter().fold(u32::MAX, |low, strip| low.min(strip.channel));

        self.frame_range = Some(FrameRange { first, last: last.max(first + 1.0) });
        self.channel_scroll_points = ((lowest_channel.saturating_sub(1)) as f32 * CHANNEL_HEIGHT_POINTS)
            .clamp(0.0, geometry.furthest_channel_scroll());
    }

    fn centre_on_current_frame(&mut self, geometry: &MediaGeometry) {
        let Some(timing) = timing_of(&self.snapshot).copied() else { return };

        let view = self.frame_view(geometry);
        let half = 0.5 * view.range.span();

        self.frame_range = Some(FrameRange { first: timing.current_frame - half, last: timing.current_frame + half });
    }

    fn moves_a_strip(&self, offset: &StripOffset) -> bool {
        let MediaContent::Sequencer { strips, channels, .. } = &self.snapshot.content else { return false };

        strips.iter().any(|strip| offset.moves(strip, channels))
    }

    fn press_strip(&mut self, point: RegionPoint, strip_id: String, extend: bool, reply: &mut RegionReply) {
        let MediaContent::Sequencer { strips, .. } = &self.snapshot.content else { return };
        let Some(strip) = strips.by_name(strip_id.as_str()) else { return };

        let was_selected = strip.selected;

        if !was_selected || extend {
            run_operator(reply, &MediaEditorOperator::SelectStrip { strip: strip_id.clone(), extend });
        }

        let offset =
            StripOffset { pressed_strip: strip_id, only_pressed: !was_selected && !extend, frames: 0, channels: 0 };

        self.gesture = Some(PointerGesture::StripPress { start: point, offset, was_selected, extend, dragging: false });
        self.forget_layout();
        reply.redraw = true;
    }

    fn move_pointer(
        &mut self,
        event: &RegionEvent,
        point: RegionPoint,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        let points_per_frame = self.frame_view(geometry).points_per_frame();
        let preview_corner = geometry.preview.map(|area| self.preview_view_in(area).frame_point_at(area, point));

        match self.gesture.as_mut() {
            Some(PointerGesture::Sidebar) => merge_reply(reply, self.sidebar.respond(event)),
            Some(PointerGesture::Scrub { gesture, frame }) => {
                let (gesture, frame) = (*gesture, *frame);
                let under = self.frame_under(point, geometry);

                if under != frame {
                    self.gesture = Some(PointerGesture::Scrub { gesture, frame: under });
                    self.scrub_to(under, gesture, reply);
                }
            }
            Some(PointerGesture::Pan { last }) => {
                let delta = RegionPoint { x: point.x - last.x, y: point.y - last.y };

                *last = point;
                self.pan_by(delta, geometry, reply);
            }
            Some(PointerGesture::StripPress { start, offset, dragging, .. }) => {
                let delta_x = point.x - start.x;
                let delta_y = point.y - start.y;
                if !*dragging && delta_x.hypot(delta_y) < DRAG_THRESHOLD_POINTS {
                    return;
                }

                *dragging = true;

                let frames = (delta_x / points_per_frame.max(f32::EPSILON)).round() as i64;
                let channels = (-delta_y / CHANNEL_HEIGHT_POINTS).round() as i64;

                if frames != offset.frames || channels != offset.channels {
                    offset.frames = frames;
                    offset.channels = channels;
                    self.forget_layout();
                    reply.redraw = true;
                }
            }
            Some(PointerGesture::PreviewPan { last }) => {
                let delta = RegionPoint { x: point.x - last.x, y: point.y - last.y };

                *last = point;
                self.pan_preview_by(delta, geometry, reply);
            }
            Some(PointerGesture::PreviewBorder { corner, .. }) => {
                let Some(moved) = preview_corner else { return };

                if moved != *corner {
                    *corner = moved;
                    self.forget_layout();
                    reply.redraw = true;
                }
            }
            Some(PointerGesture::BackgroundPress | PointerGesture::Widget { .. }) => {}
            None => {
                let hovered = self.target_at(point).map(|target| target.widget);

                self.set_hovered(hovered, reply);

                if self.sidebar.contains(point) {
                    merge_reply(reply, self.sidebar.respond(event));
                }
            }
        }
    }

    fn release_pointer(&mut self, event: &RegionEvent, point: RegionPoint, reply: &mut RegionReply) {
        let Some(gesture) = self.gesture.take() else { return };

        match gesture {
            PointerGesture::Sidebar => merge_reply(reply, self.sidebar.respond(event)),
            PointerGesture::Scrub { .. } | PointerGesture::Pan { .. } | PointerGesture::PreviewPan { .. } => {}
            PointerGesture::PreviewBorder { start, corner } => {
                let region = [
                    start[0].min(corner[0]).clamp(0.0, 1.0),
                    start[1].min(corner[1]).clamp(0.0, 1.0),
                    start[0].max(corner[0]).clamp(0.0, 1.0),
                    start[1].max(corner[1]).clamp(0.0, 1.0),
                ];

                if region[0] < region[2] && region[1] < region[3] {
                    reply.commands.push(RegionCommand::RunOperator {
                        operation: crate::hit_path::pressed_operation::PressedOperation::MediaEditor(
                            MediaEditorOperator::ViewGhostBorder { region },
                        ),
                    });
                }

                self.forget_layout();
                reply.redraw = true;
            }
            PointerGesture::StripPress { offset, was_selected, extend, dragging, .. } => {
                if dragging && (offset.frames != 0 || offset.channels != 0) && self.moves_a_strip(&offset) {
                    let operator = MediaEditorOperator::MoveStrips { frames: offset.frames, channels: offset.channels };

                    run_operator(reply, &operator);
                } else if !dragging && was_selected && !extend {
                    run_operator(
                        reply,
                        &MediaEditorOperator::SelectStrip { strip: offset.pressed_strip, extend: false },
                    );
                }

                self.forget_layout();
                reply.redraw = true;
            }
            PointerGesture::BackgroundPress => {
                if self.target_at(point).is_none() {
                    run_operator(reply, &MediaEditorOperator::DeselectAllStrips);
                }
            }
            PointerGesture::Widget { widget, press } => {
                if self.target_at(point).is_some_and(|target| target.widget == widget) {
                    self.choose_local(&press);
                    if let Some(operator) = self.channel_operator_of(&press) {
                        run_operator(reply, &operator);
                    }
                }

                self.forget_layout();
                reply.redraw = true;
            }
        }
    }

    fn channel_operator_of(&self, press: &MediaWidgetPress) -> Option<MediaEditorOperator> {
        let MediaContent::Sequencer { channels, .. } = &self.snapshot.content else { return None };

        let held_channel = |index: u32| channels.iter().find(|channel| channel.index == index);

        match press {
            MediaWidgetPress::ChannelMute { channel } => Some(MediaEditorOperator::SetChannelMute {
                channel: *channel,
                muted: !held_channel(*channel).is_some_and(|held| held.muted),
            }),
            MediaWidgetPress::ChannelLock { channel } => Some(MediaEditorOperator::SetChannelLock {
                channel: *channel,
                locked: !held_channel(*channel).is_some_and(|held| held.locked),
            }),
            _ => None,
        }
    }

    fn choose_local(&mut self, press: &MediaWidgetPress) {
        if let MediaWidgetPress::SidebarTab { tab } = press {
            self.sidebar.show_tab(tab);
        }
    }

    fn begin_scrub(&mut self, point: RegionPoint, geometry: &MediaGeometry, reply: &mut RegionReply) {
        self.scrub_count += 1;

        let gesture = SCRUB_GESTURE_BASE + self.scrub_count;
        let frame = self.frame_under(point, geometry);

        self.gesture = Some(PointerGesture::Scrub { gesture, frame });
        self.scrub_to(frame, gesture, reply);
    }

    fn scrub_to(&mut self, frame: i64, gesture: u64, reply: &mut RegionReply) {
        let MediaContent::Sequencer { timing, .. } = &mut self.snapshot.content else { return };
        if timing.current_frame == frame as f32 {
            return;
        }

        timing.current_frame = frame as f32;
        self.forget_layout();
        reply.redraw = true;
        reply.commands.push(RegionCommand::SetProperty {
            field: FRAME_CURRENT_PATH.to_owned().into(),
            value: ShownValue::Whole(frame),
            gesture: Some(gesture),
        });
    }

    fn frame_under(&self, point: RegionPoint, geometry: &MediaGeometry) -> i64 {
        let frame = self.frame_view(geometry).frame_at_x(point.x - geometry.rows.x);

        frame.round().clamp(-LARGEST_FRAME, LARGEST_FRAME) as i64
    }

    fn pan_by(&mut self, delta: RegionPoint, geometry: &MediaGeometry, reply: &mut RegionReply) {
        let mut frame_view = self.frame_view(geometry);

        frame_view.pan_by_points(delta.x);
        self.frame_range = Some(frame_view.range);
        self.channel_scroll_points =
            (self.channel_scroll_points + delta.y).clamp(0.0, geometry.furthest_channel_scroll());
        self.forget_layout();
        reply.redraw = true;
    }

    fn scroll(
        &mut self,
        point: RegionPoint,
        delta_x: f32,
        delta_y: f32,
        geometry: &MediaGeometry,
        reply: &mut RegionReply,
    ) {
        if geometry.header.contains(point) {
            if self.header.scrolled(delta_x, delta_y) {
                self.forget_layout();
                reply.redraw = true;
            }

            return;
        }
        if geometry.preview.is_some_and(|area| area.contains(point)) {
            self.pan_preview_by(RegionPoint { x: delta_x, y: delta_y }, geometry, reply);

            return;
        }
        if !self.shows_strips_at(point, geometry) || (delta_x == 0.0 && delta_y == 0.0) {
            return;
        }

        let mut frame_view = self.frame_view(geometry);

        frame_view.pan_by_points(delta_x);
        frame_view.zoom_by_scroll(delta_y, point.x - geometry.rows.x);
        self.frame_range = Some(frame_view.range);
        self.forget_layout();
        reply.redraw = true;
    }

    fn shows_strips_at(&self, point: RegionPoint, geometry: &MediaGeometry) -> bool {
        self.snapshot.editor() == MediaEditor::Sequencer && geometry.strip_area.contains(point)
    }

    fn zoom(&mut self, point: RegionPoint, zoom_points: f32, geometry: &MediaGeometry, reply: &mut RegionReply) {
        if geometry.preview.is_some_and(|area| area.contains(point)) {
            self.zoom_preview(point, zoom_points, geometry, reply);

            return;
        }
        if !self.shows_strips_at(point, geometry) || zoom_points == 0.0 || !zoom_points.is_finite() {
            return;
        }

        let mut frame_view = self.frame_view(geometry);

        frame_view.zoom_by_scroll(zoom_points, point.x - geometry.rows.x);
        self.frame_range = Some(frame_view.range);
        self.forget_layout();
        reply.redraw = true;
    }

    fn scroll_channels(&mut self, point: RegionPoint, delta_y: f32, geometry: &MediaGeometry, reply: &mut RegionReply) {
        if !self.shows_strips_at(point, geometry) {
            return;
        }

        let scrolled = (self.channel_scroll_points + delta_y).clamp(0.0, geometry.furthest_channel_scroll());
        if scrolled == self.channel_scroll_points {
            return;
        }

        self.channel_scroll_points = scrolled;
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn forget_painting(&mut self) {
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.shows_menus {
            return;
        }

        self.shows_menus = shows_menus;
        self.forget_layout();
    }

    fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }
}
