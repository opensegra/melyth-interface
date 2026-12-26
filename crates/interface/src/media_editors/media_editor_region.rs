use crate::animation_editors::animation_snapshot::FrameRange;
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetId};
use crate::hit_path::menu_choice::MenuChoice;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::layout::default_theme::default_theme;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::popup::hosted_key::HostedPopoverOpening;
use crate::timeline::frame_view::FrameView;
use crate::timeline::marker_band::MarkerGesture;
use crate::timeline::playback_footer::{FooterCanvas, FooterSpace, PlaybackFrames, lay_out_footer};
use crate::timeline::playback_footer_controls::FooterControls;
use crate::timeline::timeline_operators::FRAME_CURRENT_PATH;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_interface_orchestrator::annotation_gesture::AnnotationGesture;

use self::annotation::{MediaAnnotation, lay_out_annotations};
use self::canvas_modal::CanvasModal;
use self::clip_canvas_presses::CanvasPress;
use self::clip_pick::{ClipPick, lay_out_clip_pick};
use self::marker_band_presses::lay_out_media_markers;
use self::retiming_press::RetimingPress;
use self::scrubbing::lay_out_scrubbing_region;
use self::strip_press::StripPress;
use self::strip_slide::StripSlide;
use self::strip_slip::StripSlip;
use self::timeline_pick::TimelinePick;

use crate::media_editors::canvas_layout::{lay_out_clip_canvas, lay_out_notice};
use crate::media_editors::clip_view_navigation::ClipViewPlace;
use crate::media_editors::media_editor_operators::MediaEditorOperator;
use crate::media_editors::media_editor_snapshot::{FrameTiming, MediaContent, MediaEditor, MediaEditorSnapshot};
use crate::media_editors::media_geometry::MediaGeometry;
use crate::media_editors::media_header_rows::lay_out_header;
use crate::media_editors::media_painter::MediaPainter;
use crate::media_editors::media_popover_kind::MediaPopover;
use crate::media_editors::media_widget_press::MediaWidgetPress;
use crate::media_editors::sequencer_key_bindings::{
    EDITOR_SCOPE, PREVIEW_SCOPE, SEQUENCER_SCOPE, SequencerKeyOperation, sequencer_key_operation,
};
use crate::media_editors::sequencer_layout::{SequencerView, lay_out_sequencer};
use crate::media_editors::sequencer_preview_layout::{lay_out_preview_border, lay_out_sequencer_preview};
use crate::media_editors::sequencer_preview_view::PreviewBorderPurpose;
use crate::media_editors::sequencer_preview_view::{PreviewView, SequencerViewNavigation};
use crate::media_editors::side_columns_layout::{lay_out_tab_strip, lay_out_tool_column};
use crate::media_editors::sidebar_panels::{PanelSide, SidebarPanels};
use crate::tree::node_id::TreePartId;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

const DRAG_THRESHOLD_POINTS: f32 = 3.0;
const ZOOM_SCROLL_PER_DOUBLING: f32 = 100.0;

#[derive(Clone, Debug, PartialEq)]
enum PointerGesture {
    Scrub { gesture: u64, frame: i64, across_range: bool },
    Pan { last: RegionPoint },
    StripPress(StripPress),
    RetimingPress(RetimingPress),
    TimelinePick(TimelinePick),
    StripSlide(StripSlide),
    StripSlip(StripSlip),
    Widget { widget: WidgetId, press: MediaWidgetPress },
    Panels(PanelSide),
    PreviewPan { last: RegionPoint },
    PreviewBorder { start: Option<[f32; 2]>, corner: [f32; 2], purpose: PreviewBorderPurpose },
    ClipPan { last: RegionPoint },
    ClipZoom { start: RegionPoint, view: ImageViewTransform },
    Annotate(AnnotationGesture),
    CanvasModal(CanvasModal),
    ClipPick(ClipPick),
    Markers(MarkerGesture),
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
    tool_panels: SidebarPanels,
    pressed_panels: PanelSide,
    footer: FooterControls,
    hovered: Option<WidgetId>,
    kept_header: KeptHeader,
    header: HeaderStrip,
    gesture: Option<PointerGesture>,
    scrub_count: u64,
    preview_view: Option<PreviewView>,
    clip_view: ClipViewPlace,
    pixels_per_point: f64,
    last_pointer: Option<RegionPoint>,
    part_tree: SectionedPartTree,
    annotation: MediaAnnotation,
    canvas_press: Option<CanvasPress>,
}

impl Default for MediaEditorRegion {
    fn default() -> Self {
        Self::new()
    }
}

fn run_operator(reply: &mut RegionReply, operation: PressedOperation) {
    reply.commands.push(RegionCommand::RunOperator { operation });
    reply.redraw = true;
}

fn popover_opening(panel: &str, in_sequencer: bool, below: PointRect) -> Option<RegionCommand> {
    let popover = HostedPopoverOpening::Media(MediaPopover::opened_from(panel, in_sequencer)?);

    Some(RegionCommand::OpenHostedPopover { popover, below })
}

fn press_of(target: &HitTarget) -> Option<(WidgetId, bool, PressedOperation)> {
    let HitAction::RunOperator { operation } = &target.action else { return None };

    Some((target.widget, target.enabled, operation.clone()))
}

fn is_chosen_in_region(press: &MediaWidgetPress) -> bool {
    matches!(
        press,
        MediaWidgetPress::SidebarTab { .. }
            | MediaWidgetPress::ToolbarTab { .. }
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

mod annotation;
mod canvas_modal;
pub mod clip_canvas_presses;
mod clip_pick;
mod clip_view;
mod marker_band_presses;
mod mask_canvas_presses;
mod media_editor_preview;
mod media_part_tree;
mod retiming_press;
mod scrubbing;
mod side_panels;
mod strip_operators;
mod strip_press;
mod strip_scrolling;
mod strip_slide;
mod strip_slip;
mod timeline_framing;
mod timeline_pick;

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
            tool_panels: SidebarPanels::new(),
            pressed_panels: PanelSide::default(),
            footer: FooterControls::new(),
            hovered: None,
            kept_header: KeptHeader::default(),
            header: HeaderStrip::default(),
            gesture: None,
            scrub_count: 0,
            preview_view: None,
            clip_view: ClipViewPlace::default(),
            pixels_per_point: 1.0,
            last_pointer: None,
            part_tree: SectionedPartTree::new(TreePartId::MEDIA),
            annotation: MediaAnnotation::default(),
            canvas_press: None,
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
            self.clip_view = ClipViewPlace::default();
        }
        if snapshot.sequencer_preview().is_some_and(|preview| preview.zooms_to_fit) {
            self.preview_view = None;
        }

        let was_clamped = self.clamps_view();

        self.keep_shown_tabs(&snapshot.sidebar_tabs, &snapshot.toolbar_tabs);
        self.snapshot = snapshot;
        if !was_clamped {
            self.scroll_into_contents();
        }
        self.forget_layout();
    }

    pub fn shared_frames(&self) -> Option<FrameRange> {
        let shares = self.snapshot.sequencer_view().shows_timeline()
            && timing_of(&self.snapshot).is_some_and(|timing| timing.locks_time);

        shares.then(|| self.view_range())
    }

    pub fn adopt_shared_frames(&mut self, frames: FrameRange) {
        self.frame_range = Some(frames);
        self.forget_layout();
    }

    pub fn visible_frames(&self) -> Option<FrameRange> {
        let shows_timeline = timing_of(&self.snapshot).is_some() && self.snapshot.sequencer_view().shows_timeline();

        shows_timeline.then(|| self.view_range())
    }

    pub fn view_range(&self) -> FrameRange {
        self.frame_view(&self.geometry()).range
    }

    pub fn points_per_frame(&self) -> f32 {
        self.frame_view(&self.geometry()).points_per_frame()
    }

    pub fn channel_scroll_points(&self) -> f32 {
        self.channel_scroll_points
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted || self.side_panels_need_paint()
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
            self.regions_in_view(),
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
        if self.side_panels_need_paint() {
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
        let clip_picture = self.clip_picture_rect();
        let frame_view = self.frame_view(&geometry);
        let annotations = self.shown_annotations();
        let pick_outline = self.shown_pick_outline();
        let waiting_corner = self.waiting_box_corner();
        let marker_plot = self.marker_plot(&geometry);
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = None;
        hits.targets.clear();
        self.sidebar.place(geometry.sidebar_panels.unwrap_or_default());
        self.tool_panels.place(geometry.toolbar_panels.unwrap_or_default());

        let pressed = match &self.gesture {
            Some(PointerGesture::Widget { widget, .. }) => Some(*widget),
            _ => None,
        };
        let offset = match &self.gesture {
            Some(PointerGesture::StripPress(press)) => Some(&press.offset),
            Some(PointerGesture::StripSlide(slide)) => Some(&slide.offset),
            _ => None,
        };

        let moved_key_frames = match &self.gesture {
            Some(PointerGesture::RetimingPress(pressed)) => pressed.frames,
            _ => 0,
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
                        moved_key_frames,
                        overlays: self.snapshot.timeline_overlays,
                        cache_marks: &self.snapshot.cache_marks,
                    };

                    lay_out_sequencer(&mut painter, &geometry, &shown);

                    if let Some(plot) = &marker_plot {
                        lay_out_media_markers(&mut painter, &geometry, plot, (&self.snapshot.markers, timing));
                    }

                    lay_out_clip_pick(&mut painter, geometry.rows, (&pick_outline, waiting_corner));
                }

                if let (Some(area), Some(shown)) = (geometry.preview, preview.as_ref()) {
                    let placed = self.preview_view.unwrap_or_else(|| PreviewView::fitted_to(area, shown));
                    let drawn_border = match &self.gesture {
                        Some(PointerGesture::PreviewBorder { start: Some(start), corner, .. }) => {
                            Some((*start, *corner))
                        }
                        _ => None,
                    };

                    lay_out_sequencer_preview(&mut painter, area, placed, shown);

                    if let Some((start, corner)) = drawn_border {
                        lay_out_preview_border(&mut painter, area, placed, (start, corner));
                    }
                }

                if let Some(strip) = geometry.scrubbing {
                    lay_out_scrubbing_region(&mut painter, strip, timing);
                }

                if let Some(notice) = &self.snapshot.notice {
                    let area = if view.shows_timeline() { geometry.rows } else { geometry.main };

                    lay_out_notice(&mut painter, area, notice);
                }
            }
            MediaContent::Clip { clip } => {
                lay_out_clip_canvas(&mut painter, geometry.main, clip.as_ref(), clip_picture);
                lay_out_clip_pick(&mut painter, geometry.main, (&pick_outline, waiting_corner));
                if let Some(notice) = &self.snapshot.notice {
                    lay_out_notice(&mut painter, geometry.main, notice);
                }
            }
        }

        if let Some((area, lines)) = &annotations {
            lay_out_annotations(&mut painter, *area, lines);
        }

        painter.cut(&mut cuts, RegionType::Window);
        if let Some(toolbar) = geometry.toolbar {
            lay_out_tool_column(&mut painter, toolbar, &self.snapshot.tools, self.annotation.tool.as_deref());
        }
        if geometry.toolbar_panels.is_some() {
            self.tool_panels.append_into(&mut painter);
        }
        if let Some(strip) = geometry.toolbar_tabs {
            let tabs = (PanelSide::Toolbar, self.snapshot.toolbar_tabs.as_slice());

            lay_out_tab_strip(&mut painter, strip, tabs, self.tool_panels.tab());
        }

        painter.cut(&mut cuts, RegionType::Tools);
        if geometry.sidebar_panels.is_some() {
            self.sidebar.append_into(&mut painter);
        }
        if let Some(strip) = geometry.tab_strip {
            let tabs = (PanelSide::Sidebar, self.snapshot.sidebar_tabs.as_slice());

            lay_out_tab_strip(&mut painter, strip, tabs, self.sidebar.tab());
        }

        painter.cut(&mut cuts, RegionType::Ui);

        let shown = (&self.snapshot, self.shows_menus);

        lay_out_header(&mut painter, geometry.header, shown, &mut self.kept_header, &mut self.header);
        painter.cut(&mut cuts, RegionType::Header);

        let placed = painter.placer.take();

        self.footer.hits.targets.clear();
        if let (Some(footer), MediaContent::Sequencer { timing, playback, .. }) =
            (geometry.footer, &self.snapshot.content)
        {
            let frames = PlaybackFrames {
                current_frame: timing.current_frame,
                frame_start: timing.frame_start,
                frame_end: timing.frame_end,
                frames_per_second: timing.frames_per_second,
                use_preview_range: timing.use_preview_range,
            };
            let mut canvas = FooterCanvas { draw: &mut draw, atlas, theme: &self.theme };

            lay_out_footer(&mut canvas, footer, &FooterSpace::Sequencer, (frames, playback), &mut self.footer);
        }

        hits.targets.extend(self.footer.hits.targets.iter().cloned());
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

        if matches!(event, RegionEvent::PointerPressed { .. }) {
            self.canvas_press = None;
        }

        match event {
            RegionEvent::Resized { width_points, height_points, pixels_per_point } => {
                self.pixels_per_point = f64::from(*pixels_per_point);
                self.view.width_points = *width_points;
                self.view.height_points = *height_points;
                self.forget_layout();
                reply.redraw = true;
            }
            RegionEvent::KeyPressed { key, modifiers }
                if !self.footer.is_editing() && self.pressed_canvas_key(key, *modifiers, &mut reply) => {}
            RegionEvent::Scrolled { delta_y_points, .. } | RegionEvent::ModifiedScroll { delta_y_points, .. }
                if self.holds_keys() =>
            {
                self.scroll_clip_pick(*delta_y_points, &mut reply)
            }
            RegionEvent::Magnified { .. } if self.holds_keys() => {}
            RegionEvent::KeyPressed { .. } | RegionEvent::Scrolled { .. } | RegionEvent::ModifiedScroll { .. }
                if !self.footer.is_editing() && self.annotation_event(event, &mut reply) => {}
            RegionEvent::PointerPressed { point, .. }
                if self.footer.is_editing() || geometry.footer.is_some_and(|footer| footer.contains(*point)) =>
            {
                self.respond_in_footer(event, &mut reply)
            }
            RegionEvent::PointerPressed { point, button, modifiers, clicks } => {
                self.last_pointer = Some(*point);

                let pressed = (*point, *button);
                let held = (*modifiers, *clicks);

                if !self.renamed_channel_at(pressed, held, &geometry, &mut reply)
                    && !self.pressed_markers(pressed, held, &geometry, &mut reply)
                {
                    self.press_pointer(*point, *button, *modifiers, &geometry, &mut reply);
                }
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
                self.leave_panels(event, &mut reply);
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
                if self.panels_at(*point).is_some() =>
            {
                self.respond_in_panels_at(*point, event, &mut reply)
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
            RegionEvent::MenuChosen { choice: MenuChoice::Region(operation), .. } => {
                run_operator(&mut reply, operation.clone())
            }
            RegionEvent::ColourChosen { .. }
            | RegionEvent::KeyPressed { .. }
            | RegionEvent::TextTyped { .. }
            | RegionEvent::MenuChosen { .. }
            | RegionEvent::MenuDismissed { .. } => self.respond_in_panels(self.pressed_panels, event, &mut reply),
        }

        if matches!(event, RegionEvent::PointerReleased { .. } | RegionEvent::PointerLeft) {
            self.canvas_press = None;
        }
        if self.side_panels_need_paint() {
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
        if self.pressed_preview_border(point, button, geometry, reply)
            || self.pressed_open_annotation(point, button, modifiers, reply)
            || self.pressed_canvas_modal((point, button), modifiers, reply)
            || self.pressed_clip_pick((point, button), modifiers, reply)
            || self.pressed_timeline_pick((point, button), modifiers, reply)
            || self.pressed_strip_slide(button, reply)
            || self.pressed_strip_slip(button, reply)
        {
            return;
        }
        if let Some(side) = self.panels_at(point) {
            let pressed = RegionEvent::PointerPressed { point, button, modifiers, clicks: 1 };

            self.gesture = Some(PointerGesture::Panels(side));
            self.pressed_panels = side;
            self.respond_in_panels(side, &pressed, reply);

            return;
        }

        let in_preview = geometry.preview.is_some_and(|area| area.contains(point));
        if self.began_clip_annotation(point, button, modifiers, reply)
            || (in_preview && self.began_preview_annotation(point, button, modifiers, reply))
        {
            return;
        }
        if in_preview {
            self.press_in_preview(point, button, geometry, reply);
            return;
        }

        if button == LogicalPointerButton::Middle
            && let Some(view) = self.clip_view_at(point)
        {
            self.begin_clip_drag(point, modifiers, view);
            return;
        }

        let in_strips = self.snapshot.editor() == MediaEditor::Sequencer && geometry.strip_area.contains(point);
        if button == LogicalPointerButton::Middle && in_strips {
            self.gesture = Some(PointerGesture::Pan { last: point });
            return;
        }
        if button != LogicalPointerButton::Primary {
            self.leave_press_to_keymap(point, button);
            return;
        }
        if in_strips && self.press_timeline(point, modifiers, geometry, reply) {
            return;
        }

        let pressed = self.target_at(point).and_then(press_of);

        match pressed {
            Some((_, _, PressedOperation::MediaWidget(MediaWidgetPress::Strip { .. }))) => {}
            Some((_, _, PressedOperation::MediaWidget(MediaWidgetPress::RetimingKey { strip, frame }))) => {
                self.press_retiming_key(point, (strip, frame), modifiers.shift, reply);
            }
            Some((widget, true, PressedOperation::MediaWidget(press))) if is_chosen_in_region(&press) => {
                self.gesture = Some(PointerGesture::Widget { widget, press });
                self.forget_layout();
                reply.redraw = true;
            }
            Some((_, true, PressedOperation::MediaWidget(MediaWidgetPress::Tool { title }))) => {
                self.choose_tool(&title, reply)
            }
            Some((_, true, PressedOperation::OpenChoices { menu, choices })) => {
                let below = self.target_at(point).map_or_else(PointRect::default, |target| target.rect);

                reply.commands.push(RegionCommand::OpenOperationMenu { control_id: menu.id(), choices, below });
            }
            Some((_, true, PressedOperation::Popover { panel })) => {
                let below = self.target_at(point).map_or_else(PointRect::default, |target| target.rect);

                let in_sequencer = self.snapshot.editor() == MediaEditor::Sequencer;

                reply.commands.extend(popover_opening(&panel, in_sequencer, below));
            }
            Some((_, true, operation)) => run_operator(reply, operation),
            Some(_) => {}
            None if self.snapshot.editor() == MediaEditor::Clip => self.leave_press_to_keymap(point, button),
            None if geometry.scrubbing.is_some_and(|strip| strip.contains(point)) => {
                self.begin_scrub(point, true, geometry, reply)
            }
            None if geometry.scrub_strip.contains(point) => self.begin_scrub(point, false, geometry, reply),
            None => {}
        }
    }

    fn press_key(&mut self, key: &str, modifiers: KeyModifiers, geometry: &MediaGeometry, reply: &mut RegionReply) {
        if key == "escape" && self.cancel_gesture(reply) {
            return;
        }
        if self.holds_marker_box() || self.pointer_is_over_markers() {
            return;
        }

        let scopes: &[&str] = match self.pointer_is_in_preview(geometry) {
            true => &[PREVIEW_SCOPE, EDITOR_SCOPE],
            false => &[SEQUENCER_SCOPE, EDITOR_SCOPE],
        };
        let Some(key_operation) = sequencer_key_operation(scopes, key, modifiers) else { return };

        match key_operation {
            SequencerKeyOperation::DrawPreviewBorder => {
                self.begin_preview_border(geometry, PreviewBorderPurpose::Ghost, reply);
            }
            SequencerKeyOperation::Navigate(navigation) => self.run_view_navigation(navigation, geometry, reply),
            SequencerKeyOperation::Run(operation) => run_operator(reply, operation),
        }
    }

    pub fn navigate_view(&mut self, navigation: SequencerViewNavigation) -> bool {
        if self.snapshot.editor() != MediaEditor::Sequencer {
            return false;
        }

        let geometry = self.geometry();
        let mut reply = RegionReply::default();

        self.run_view_navigation(navigation, &geometry, &mut reply);

        reply.redraw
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
            SequencerViewNavigation::FrameSceneRange => self.frame_scene_range(geometry),
            SequencerViewNavigation::ZoomRatio { ratio } => self.zoom_preview_to_ratio(geometry, ratio),
        }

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
        if self.moved_open_annotation(event, point, reply)
            || self.moved_canvas_modal(event, point, reply)
            || self.moved_clip_pick(point, reply)
            || self.moved_timeline_pick(point, reply)
            || self.moved_strip_slide(point, reply)
            || self.moved_strip_slip(event, point, reply)
            || self.moved_markers(point, reply)
        {
            return;
        }

        let points_per_frame = self.frame_view(geometry).points_per_frame();
        let preview_corner = geometry.preview.map(|area| self.preview_view_in(area).frame_point_at(area, point));

        match self.gesture.as_mut() {
            Some(PointerGesture::Panels(side)) => {
                let side = *side;

                self.respond_in_panels(side, event, reply);
            }
            Some(PointerGesture::Scrub { gesture, frame, across_range }) => {
                let scrubbed = (*gesture, *frame, *across_range);

                self.continue_scrub(point, scrubbed, geometry, reply);
            }
            Some(PointerGesture::Pan { last }) => {
                let delta = RegionPoint { x: point.x - last.x, y: point.y - last.y };

                *last = point;
                self.pan_by(delta, geometry, reply);
            }
            Some(PointerGesture::StripPress(_)) => {
                self.drag_strips(point, points_per_frame, reply);
            }
            Some(PointerGesture::RetimingPress(pressed)) => {
                if pressed.moved_to(point, points_per_frame) {
                    self.forget_layout();
                    reply.redraw = true;
                }
            }
            Some(PointerGesture::PreviewPan { last }) => {
                let delta = RegionPoint { x: point.x - last.x, y: point.y - last.y };

                *last = point;
                self.pan_preview_by(delta, geometry, reply);
            }
            Some(PointerGesture::ClipPan { last }) => {
                let delta = RegionPoint { x: point.x - last.x, y: point.y - last.y };

                *last = point;
                self.pan_clip_by(delta, reply);
            }
            Some(PointerGesture::ClipZoom { start, view }) => {
                let (start, view) = (*start, *view);

                self.zoom_clip_by_drag(&view, start, point, reply);
            }
            Some(PointerGesture::PreviewBorder { corner, .. }) => {
                let Some(moved) = preview_corner else { return };

                if moved != *corner {
                    *corner = moved;
                    self.forget_layout();
                    reply.redraw = true;
                }
            }
            Some(PointerGesture::Widget { .. } | PointerGesture::Annotate(_)) => {}
            Some(PointerGesture::CanvasModal(_) | PointerGesture::ClipPick(_) | PointerGesture::Markers(_)) => {}
            Some(PointerGesture::TimelinePick(_) | PointerGesture::StripSlide(_) | PointerGesture::StripSlip(_)) => {}
            None => {
                let hovered = self.target_at(point).map(|target| target.widget);

                self.set_hovered(hovered, reply);

                self.respond_in_panels_at(point, event, reply);
                self.show_handle_cursor(point, geometry, reply);
            }
        }
    }

    fn release_pointer(&mut self, event: &RegionEvent, point: RegionPoint, reply: &mut RegionReply) {
        let Some(gesture) = self.gesture.take() else { return };

        match gesture {
            PointerGesture::Panels(side) => self.respond_in_panels(side, event, reply),
            PointerGesture::Scrub { .. }
            | PointerGesture::Pan { .. }
            | PointerGesture::PreviewPan { .. }
            | PointerGesture::ClipPan { .. }
            | PointerGesture::ClipZoom { .. } => {}
            PointerGesture::Annotate(annotation) => self.release_annotation(annotation, reply),
            PointerGesture::CanvasModal(open) => self.release_canvas_modal(open, event, reply),
            PointerGesture::ClipPick(pick) => self.release_clip_pick(pick, reply),
            PointerGesture::Markers(held) => self.release_markers(held, reply),
            PointerGesture::PreviewBorder { start: None, .. } => self.gesture = Some(gesture),
            PointerGesture::PreviewBorder { start: Some(start), corner, purpose } => {
                self.finish_preview_border((start, corner), purpose, reply);
            }
            PointerGesture::StripPress(press) => self.release_strip(press, reply),
            PointerGesture::RetimingPress(pressed) => self.release_retiming_key(pressed, reply),
            PointerGesture::TimelinePick(pick) => self.release_timeline_pick(pick, reply),
            PointerGesture::StripSlip(slip) => self.release_strip_slip(slip, reply),
            PointerGesture::StripSlide(_) => self.gesture = Some(gesture),
            PointerGesture::Widget { widget, press } => {
                if self.target_at(point).is_some_and(|target| target.widget == widget) {
                    self.choose_local(&press);
                    if let Some(operator) = self.channel_operator_of(&press) {
                        run_operator(reply, operator.into());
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
        match press {
            MediaWidgetPress::SidebarTab { tab } => self.sidebar.show_tab(tab),
            MediaWidgetPress::ToolbarTab { tab } => self.tool_panels.show_tab(tab),
            _ => false,
        };
    }

    fn pan_by(&mut self, delta: RegionPoint, geometry: &MediaGeometry, reply: &mut RegionReply) {
        let mut frame_view = self.frame_view(geometry);

        frame_view.pan_by_points(delta.x);
        self.frame_range = Some(frame_view.range);
        self.channel_scroll_points =
            (self.channel_scroll_points + delta.y).clamp(0.0, self.furthest_channel_scroll(geometry));
        self.forget_layout();
        reply.redraw = true;
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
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
