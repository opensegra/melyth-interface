use crate::layout::header_side::HeaderSide;
use std::collections::BTreeSet;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::HitAction;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::hit_path::region_event::{KeyModifiers, LogicalPointerButton, RegionCommand, RegionEvent, RegionReply};
use crate::interface_widgets::hit_lookup::{find_enabled_target_at, find_target_with_control, find_target_with_widget};
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::panel_column_drag::sorted_panels::sort_panels;
use crate::panel_column_drag::{PanelColumnDrag, PanelDragAnswer};
use crate::popup::hosted_key::HostedPopoverOpening;
use crate::timeline::playback_footer::FooterCanvas;
use crate::tree::kept_region::KeptRegion;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_part_tree::{adopt_animation_sections, part_id_for};
use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use crate::animation_editors::animation_snapshot::{AnimationEditorsSnapshot, FrameRange, SnapshotRequest};
use crate::animation_editors::cache_strip_canvas::lay_out_cache_strips;
use crate::animation_editors::canvas_axes::{CanvasAxes, ValueRange, opening_frames};
use crate::animation_editors::canvas_backdrop::{
    lay_out_backdrop, lay_out_markers, lay_out_playhead, lay_out_ruler, x_steps_of,
};
use crate::animation_editors::canvas_gesture::{CIRCLE_RADIUS_POINTS, CanvasGesture, CircleSelect};
use crate::animation_editors::channel_list_layout::{ChannelListFrame, lay_out_channel_list};
use crate::animation_editors::dope_sheet_canvas::lay_out_dope_sheet;
use crate::animation_editors::editor_colours::{BOX_SELECT_EDGE, BOX_SELECT_FILL, TRANSPARENT, canvas_back};
use crate::animation_editors::editor_footer::EditorFooter;
use crate::animation_editors::editor_geometry::EditorGeometry;
use crate::animation_editors::editor_painter::EditorPainter;
use crate::animation_editors::graph_canvas::{lay_out_graph, lay_out_local_view_name};
use crate::animation_editors::header_rows::lay_out_header;
use crate::animation_editors::key_slider_layout::lay_out_key_slider;
use crate::animation_editors::local_curves::LocalCurves;
use crate::animation_editors::nla_canvas::lay_out_nla;
use crate::animation_editors::sidebar_layout::{SidebarFrame, lay_out_sidebar, sidebar_content_of};
use crate::animation_editors::sidebar_tables::SidebarTables;
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;

const SAMPLE_SPACING_POINTS: f32 = 2.0;
const COARSEST_SAMPLE_SPACING_POINTS: f32 = 6.0;
const LARGEST_SAMPLE_COUNT: f32 = 4096.0;

#[derive(Clone)]
pub struct AnimationEditorsRegion {
    pub editor: AnimationEditorKind,
    pub area_key: String,
    pub snapshot: AnimationEditorsSnapshot,
    pub frames: Option<FrameRange>,
    pub adopted_view_range: Option<FrameRange>,
    pub values: Option<ValueRange>,
    pub header: HeaderStrip,
    pub(super) footer: EditorFooter,
    kept_header: KeptHeader,
    pub channel_scroll_points: f32,
    pub sidebar_shown: bool,
    pub sidebar_scroll_points: f32,
    kept_sidebar: KeptRegion,
    sidebar_tables: SidebarTables,
    pub sidebar_content_points: f32,
    pub panels_drag: PanelColumnDrag,
    pub closed_panels: BTreeSet<String>,
    sidebar_tab: Option<AnimationSidebarTab>,
    pub behaviour: WidgetBehaviour,
    pub gesture: Option<CanvasGesture>,
    pub gesture_count: u64,
    pub renaming: Option<String>,
    pub circle: Option<CircleSelect>,
    pub modifiers: KeyModifiers,
    pub pointer: Option<RegionPoint>,
    pub view_flight: Option<crate::animation_editors::view_flight::ViewFlight>,
    pub zoom_border_armed: bool,
    pub box_armed: bool,
    pub local_curves: Option<LocalCurves>,
    pub theme: DrawnTheme,
    pub view: RegionView,
    part_tree: SectionedPartTree,
    laid_out: LaidOutRegion,
    fresh: bool,
    shows_menus: bool,
    header_side: HeaderSide,
    painted: bool,
}

impl AnimationEditorsRegion {
    pub fn panel_trees(&self) -> Vec<&crate::tree::kept_region::KeptRegion> {
        vec![&self.kept_sidebar]
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header.tree(), self.footer.controls.strip.tree()]
    }

    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn new(editor: AnimationEditorKind, area_key: &str) -> Self {
        Self {
            editor,
            area_key: area_key.to_owned(),
            snapshot: AnimationEditorsSnapshot::default(),
            frames: None,
            adopted_view_range: None,
            values: None,
            header: HeaderStrip::default(),
            footer: EditorFooter::hidden(),
            kept_header: KeptHeader::default(),
            channel_scroll_points: 0.0,
            sidebar_shown: false,
            sidebar_scroll_points: 0.0,
            kept_sidebar: KeptRegion::default(),
            sidebar_tables: SidebarTables::of_editor(editor),
            sidebar_content_points: 0.0,
            panels_drag: PanelColumnDrag::default(),
            closed_panels: BTreeSet::new(),
            sidebar_tab: None,
            behaviour: WidgetBehaviour::new(),
            gesture: None,
            gesture_count: 0,
            renaming: None,
            circle: None,
            modifiers: KeyModifiers::default(),
            pointer: None,
            view_flight: None,
            zoom_border_armed: false,
            box_armed: false,
            local_curves: None,
            theme: default_theme(),
            view: RegionView::default(),
            part_tree: {
                let mut tree = SectionedPartTree::new(part_id_for(editor));

                if editor == AnimationEditorKind::DopeSheet {
                    tree.show_canvas(true);
                }

                tree
            },
            laid_out: LaidOutRegion::default(),
            fresh: false,
            shows_menus: true,
            header_side: HeaderSide::Top,
            painted: false,
        }
    }

    pub fn editor(&self) -> AnimationEditorKind {
        self.editor
    }

    pub fn area_key(&self) -> &str {
        &self.area_key
    }

    pub fn snapshot(&self) -> &AnimationEditorsSnapshot {
        &self.snapshot
    }

    pub fn panel_order(&self) -> &[String] {
        self.panels_drag.order()
    }

    pub fn restore_panel_order(&mut self, order: Vec<String>) {
        self.panels_drag.restore(order);
        self.forget_layout();
    }

    pub fn sidebar_shown(&self) -> bool {
        self.sidebar_shown
    }

    pub fn set_sidebar_tab(&mut self, tab: AnimationSidebarTab) {
        if self.sidebar_tab == Some(tab) {
            return;
        }

        self.sidebar_tab = Some(tab);
        self.sidebar_scroll_points = 0.0;
        self.forget_layout();
    }

    pub fn sidebar_tab(&self) -> Option<AnimationSidebarTab> {
        let content = sidebar_content_of(
            self.editor,
            &self.snapshot,
            &self.closed_panels,
            &self.sidebar_tables,
            self.sidebar_tab,
        );

        content.tabs.active
    }

    pub fn set_header_side(&mut self, side: HeaderSide) {
        if side != self.header_side {
            self.header_side = side;
            self.forget_layout();
        }
    }

    pub fn set_sidebar_shown(&mut self, shown: bool) {
        if shown == self.sidebar_shown {
            return;
        }

        self.sidebar_shown = shown;
        self.forget_layout();
    }

    pub fn channel_scroll_points(&self) -> f32 {
        self.channel_scroll_points
    }

    pub fn adopt(&mut self, snapshot: AnimationEditorsSnapshot) {
        let mut snapshot = snapshot;

        if let Some(frame) = self.gesture.as_ref().and_then(CanvasGesture::scrubbed_frame) {
            snapshot.current_frame = frame as f32;
        }
        if snapshot.view_range != self.adopted_view_range {
            self.adopted_view_range = snapshot.view_range;
            if let Some(range) = snapshot.view_range {
                self.frames = Some(range);
                self.forget_layout();
            }
        }
        if self.frames.is_none() {
            self.frames = Some(opening_frames(snapshot.frame_start, snapshot.frame_end));
        }
        if self.values.is_none() && self.editor.uses_values() && !snapshot.curves.is_empty() {
            self.values = Some(fitted_values_of(&snapshot, self.frames));
        }
        if self.local_curves.as_ref().is_some_and(|local| !local.isolate(&mut snapshot)) {
            self.local_curves = None;
            self.forget_layout();
        }
        if snapshot == self.snapshot {
            return;
        }

        self.snapshot = snapshot;
        self.clamp_channel_scroll();
        self.forget_layout();
    }

    pub fn shared_frames(&self) -> Option<FrameRange> {
        self.frames.filter(|_| self.snapshot.display.locks_time && self.editor != AnimationEditorKind::Drivers)
    }

    pub fn adopt_shared_frames(&mut self, frames: FrameRange) {
        self.frames = Some(frames);
        self.forget_layout();
    }

    pub fn visible_frames(&self) -> Option<FrameRange> {
        (self.editor != AnimationEditorKind::Drivers).then(|| self.view_range())
    }

    pub fn view_range(&self) -> FrameRange {
        self.axes(&self.geometry()).frames
    }

    pub fn value_range(&self) -> ValueRange {
        self.values.unwrap_or(ValueRange::OPENING)
    }

    pub fn snapshot_request(&self) -> SnapshotRequest {
        let axes = self.axes(&self.geometry());
        let span = axes.frames.span();
        let frames = FrameRange { first: axes.frames.first - 0.5 * span, last: axes.frames.last + 0.5 * span };
        let samples = (2.0 * axes.plot.width / SAMPLE_SPACING_POINTS).clamp(2.0, LARGEST_SAMPLE_COUNT) as u32;

        SnapshotRequest { frames, samples }
    }

    pub fn wants_snapshot(&self) -> bool {
        if !self.editor.uses_values() {
            return false;
        }
        let Some(curve) = self.snapshot.curves.first() else { return false };

        let axes = self.axes(&self.geometry());
        let count = curve.samples.len().max(2) as f32;
        let spacing = curve.sampled.span() * axes.points_per_frame() / (count - 1.0);

        !curve.sampled.contains_range(axes.frames) || spacing > COARSEST_SAMPLE_SPACING_POINTS
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        let Some(hovered) = self.behaviour.states().hovered else { return self.footer.controls.hovered_tooltip() };

        find_target_with_widget(&self.laid_out.hits, hovered)?.tooltip.as_deref()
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

    pub fn geometry(&self) -> EditorGeometry {
        let display = &self.snapshot.display;
        let markers_shown = display.show_markers && !self.snapshot.markers.is_empty();

        let geometry = EditorGeometry::of_region(
            self.editor,
            self.view.width_points,
            self.view.height_points,
            display.channels_shown,
            self.sidebar_shown,
            markers_shown,
            self.header_side,
        );

        match self.footer.side() {
            Some(side) => geometry.with_footer(self.editor, side, markers_shown),
            None => geometry,
        }
    }

    pub fn axes(&self, geometry: &EditorGeometry) -> CanvasAxes {
        let frames = self.frames.unwrap_or_else(|| opening_frames(self.snapshot.frame_start, self.snapshot.frame_end));

        CanvasAxes { frames, values: self.value_range(), plot: geometry.plot }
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

    pub fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }

    pub fn clamp_channel_scroll(&mut self) {
        let geometry = self.geometry();
        let content = self.snapshot.channels.len() as f32 * geometry.row_step_points;
        let largest = (content - geometry.rows.height).max(0.0);

        self.channel_scroll_points = self.channel_scroll_points.clamp(0.0, largest);
    }

    pub fn fly_view_to(&mut self, frames: FrameRange, values: Option<ValueRange>) {
        let standing =
            self.frames.unwrap_or_else(|| opening_frames(self.snapshot.frame_start, self.snapshot.frame_end));
        let mut flight =
            crate::animation_editors::view_flight::ViewFlight::toward(standing, self.values, frames, values);
        let flown = flight.step(0.0);

        self.frames = Some(flown.frames);

        if flown.values.is_some() {
            self.values = flown.values;
        }

        self.view_flight = Some(flight);
    }

    pub fn advance_time(&mut self, elapsed_seconds: f32) -> bool {
        let Some(flight) = self.view_flight.as_mut() else { return false };

        let flown = flight.step(elapsed_seconds);

        self.frames = Some(flown.frames);

        if flown.values.is_some() {
            self.values = flown.values;
        }

        if flown.done {
            self.view_flight = None;
        }

        self.forget_layout();

        self.view_flight.is_some()
    }

    pub fn pointer_is_over_the_sidebar(&self) -> bool {
        let Some(point) = self.pointer else { return false };
        let Some(sidebar) = self.geometry().sidebar else { return false };

        sidebar.contains(point)
    }

    pub fn pointer_is_over_markers(&self) -> bool {
        let Some(point) = self.pointer else { return false };

        self.geometry().marker_band.is_some_and(|band| band.contains(point)) && !self.point_in_sidebar(point)
    }

    pub fn reset_view(&mut self) {
        let opening = opening_frames(self.snapshot.frame_start, self.snapshot.frame_end);
        let values = self.editor.uses_values().then_some(ValueRange::OPENING);

        self.fly_view_to(opening, values);
        self.channel_scroll_points = 0.0;
        self.sidebar_scroll_points = 0.0;
        self.forget_layout();
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let axes = self.axes(&geometry);
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = Some(canvas_back(self.editor));
        hits.targets.clear();

        let box_rect = self.gesture.as_ref().and_then(|gesture| gesture.box_rect_in(false));
        let channel_box = self.gesture.as_ref().and_then(|gesture| gesture.box_rect_in(true));
        let mut cuts = SectionCuts::default();

        {
            let mut painter = EditorPainter::new(&mut draw, &mut hits, atlas, &self.theme, self.behaviour.states());

            if geometry.canvas.width > 0.0 && geometry.canvas.height > 0.0 {
                painter.push_clip(geometry.canvas);

                let steps = x_steps_of(&mut painter, self.editor, &self.snapshot, &axes);

                lay_out_backdrop(&mut painter, &geometry, self.editor, &self.snapshot, &axes, &steps);
                match self.editor {
                    AnimationEditorKind::DopeSheet => {
                        lay_out_dope_sheet(&mut painter, &geometry, &self.snapshot, &axes, self.channel_scroll_points)
                    }
                    AnimationEditorKind::Graph | AnimationEditorKind::Drivers => {
                        lay_out_graph(&mut painter, &geometry, self.editor, &self.snapshot, &axes);

                        if self.local_curves.is_some() {
                            lay_out_local_view_name(&mut painter, &geometry);
                        }
                    }
                    AnimationEditorKind::NonlinearAnimation => {
                        lay_out_nla(&mut painter, &geometry, &self.snapshot, &axes, self.channel_scroll_points)
                    }
                }

                lay_out_markers(&mut painter, &geometry, &self.snapshot, &axes);
                lay_out_ruler(&mut painter, &geometry, &self.snapshot.display.clock, &axes, &steps);
                if self.editor == AnimationEditorKind::DopeSheet {
                    lay_out_cache_strips(&mut painter, &geometry, &self.snapshot, &axes);
                }
                if self.editor.scrubs_frames() {
                    lay_out_playhead(&mut painter, self.editor, &geometry, &self.snapshot, &axes);
                }
                if let Some(rect) = box_rect {
                    painter.push_flat_box(rect, BOX_SELECT_FILL);
                    painter.push_frame_outline(rect, 1.0, BOX_SELECT_EDGE);
                }
                if let Some(CanvasGesture::Lasso { points, .. }) = &self.gesture {
                    for (position, from) in points.iter().enumerate() {
                        let to = points.get(position + 1).or(points.first()).copied().unwrap_or(*from);
                        painter.push_line(*from, to, 1.0, BOX_SELECT_EDGE);
                    }
                }
                if let Some(centre) = self.circle.as_ref().and_then(|circle| circle.centre) {
                    painter.push_disc(centre, CIRCLE_RADIUS_POINTS, TRANSPARENT, BOX_SELECT_EDGE);
                }
                if let Some(slider) = &self.snapshot.key_slider {
                    let below_ruler = PointRect::new(
                        geometry.canvas.x,
                        geometry.scrub_strip.max_y(),
                        geometry.canvas.width,
                        geometry.plot.height,
                    );
                    lay_out_key_slider(&mut painter, slider, below_ruler);
                }

                painter.pop_clip();
            }

            cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());

            let list_frame = ChannelListFrame {
                geometry: &geometry,
                editor: self.editor,
                snapshot: &self.snapshot,
                scroll_points: self.channel_scroll_points,
                renaming: self.renaming.as_deref(),
            };

            lay_out_channel_list(&mut painter, &list_frame);
            if let Some(rect) = channel_box {
                painter.push_clip(geometry.channel_list);
                painter.push_flat_box(rect, BOX_SELECT_FILL);
                painter.push_frame_outline(rect, 1.0, BOX_SELECT_EDGE);
                painter.pop_clip();
            }
            cuts.cut(RegionType::Channels, painter.draw.items.len(), painter.hits.targets.len());

            lay_out_header(
                &mut painter,
                geometry.header,
                (self.editor, self.shows_menus),
                &self.snapshot,
                (&mut self.kept_header, &mut self.header),
            );
            cuts.cut(RegionType::Header, painter.draw.items.len(), painter.hits.targets.len());
        }

        if let Some(sidebar) = geometry.sidebar {
            let mut content = sidebar_content_of(
                self.editor,
                &self.snapshot,
                &self.closed_panels,
                &self.sidebar_tables,
                self.sidebar_tab,
            );

            sort_panels(&mut content.layout, &self.panels_drag);

            let frame = SidebarFrame {
                rect: sidebar,
                scroll_points: self.sidebar_scroll_points,
                states: self.behaviour.states(),
                theme: &self.theme,
            };

            self.sidebar_content_points =
                lay_out_sidebar(&content, &frame, (atlas, &mut self.kept_sidebar), &mut draw.items, &mut hits);
            cuts.cut(RegionType::Ui, draw.items.len(), hits.targets.len());
        }

        let mut canvas = FooterCanvas { draw: &mut draw, atlas, theme: &self.theme };

        self.footer.lay_out(&mut canvas, geometry.footer, (self.editor, &self.snapshot));
        hits.targets.extend(self.footer.controls.hits.targets.iter().cloned());
        cuts.cut(RegionType::Footer, draw.items.len(), hits.targets.len());

        let laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };
        let sections = cuts.into_sections();
        let bars = self.header.tree().widget_reads().chain(self.footer.controls.strip.tree().widget_reads());
        let widgets = bars.chain(self.kept_sidebar.widget_reads());
        let reads = crate::tree::sectioned_part_tree::SectionReads::of(widgets, &|region| self.reads_of(region));

        adopt_animation_sections(&mut self.part_tree, &laid_out, &sections, &reads);
        self.laid_out = laid_out;
    }

    pub fn hits(&self) -> &crate::hit_path::hit_list::HitList {
        &self.laid_out.hits
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        if let Some(reply) = self.drag_sidebar_panel(event) {
            return reply;
        }

        if let Some(reply) = self.respond_in_footer(event) {
            return reply;
        }

        let mut reply = self.respond_inside(event);
        let mut toggled = false;

        if reply.commands.iter().any(|command| matches!(command, RegionCommand::EndTextEditing))
            && self.renaming.take().is_some()
        {
            toggled = true;
        }

        let mut chosen_tab = None;

        reply.commands.retain(|command| match command {
            RegionCommand::RunOperator { operation: PressedOperation::AnimationSidebarTab(tab) } => {
                chosen_tab = Some(*tab);

                false
            }
            RegionCommand::TogglePanel { id } => {
                if !self.closed_panels.remove(id) {
                    self.closed_panels.insert(id.clone());
                }

                toggled = true;

                false
            }
            _ => true,
        });

        if let Some(tab) = chosen_tab {
            self.set_sidebar_tab(tab);
            toggled = true;
        }

        if toggled {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    fn drag_sidebar_panel(&mut self, event: &RegionEvent) -> Option<RegionReply> {
        if !self.sidebar_shown {
            return None;
        }

        let Self { laid_out, panels_drag, .. } = self;
        let answer = panels_drag.respond(event, &laid_out.hits)?;

        if answer == PanelDragAnswer::Moved {
            self.forget_layout();
        }

        Some(RegionReply {
            redraw: answer != PanelDragAnswer::Hovering,
            cursor: PanelColumnDrag::cursor(answer),
            ..RegionReply::default()
        })
    }

    pub fn respond_with_widgets(&mut self, event: &RegionEvent) -> RegionReply {
        if let RegionEvent::PointerPressed { point, button: LogicalPointerButton::Primary, .. } = event
            && let Some(target) = find_enabled_target_at(&self.laid_out.hits, *point)
            && let HitAction::RunOperator { operation: PressedOperation::Menu { menu } } = &target.action
        {
            return RegionReply {
                redraw: true,
                commands: vec![RegionCommand::OpenRecordedMenu { menu: menu.clone(), below: target.rect }],
                ..RegionReply::default()
            };
        }

        let states_before = self.behaviour.states().clone();
        let mut reply = self.behaviour.respond(event, &self.laid_out.hits);

        for command in &mut reply.commands {
            let RegionCommand::RunOperator { operation: PressedOperation::AnimationPopover(popover) } = command else {
                continue;
            };

            let popover = *popover;
            let Some(target) = find_target_with_control(&self.laid_out.hits, popover.control_id()) else { continue };

            let opening = HostedPopoverOpening::Animation { popover, search_focused: false };

            *command = RegionCommand::OpenHostedPopover { popover: opening, below: target.rect };
        }

        if &states_before != self.behaviour.states() {
            self.forget_layout();
            reply.redraw = true;
        }

        reply
    }

    pub fn point_in_sidebar(&self, point: RegionPoint) -> bool {
        self.geometry().sidebar.is_some_and(|sidebar| sidebar.contains(point))
    }
}

pub fn fitted_values_of(snapshot: &AnimationEditorsSnapshot, frames: Option<FrameRange>) -> ValueRange {
    let mut lowest = f32::MAX;
    let mut highest = f32::MIN;

    for curve in snapshot.curves.iter().filter(|curve| !curve.hidden) {
        for point in &curve.points {
            if frames.is_none_or(|range| point.frame >= range.first && point.frame <= range.last) {
                lowest = lowest.min(point.key_value);
                highest = highest.max(point.key_value);
            }
        }

        if curve.points.is_empty() {
            for shown_value in &curve.samples {
                lowest = lowest.min(*shown_value);
                highest = highest.max(*shown_value);
            }
        }
    }

    if lowest > highest {
        return ValueRange::OPENING;
    }

    ValueRange::fitted(lowest, highest)
}
