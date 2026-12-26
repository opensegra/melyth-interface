use crate::hit_path::hit_list::HitAction;
use crate::image_editor::image_field::ImageField;
use crate::image_editor::image_menu_item::ImageMenuItem;
use crate::image_editor::image_menu_table::ImageMenuName;
use crate::image_editor::mask_editor_tools::MaskEditorTool;
use crate::image_editor::mask_gestures::MaskGesture;
use crate::tree::kept_region::KeptRegion;
use std::collections::BTreeSet;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::TextEditing;
use crate::hit_path::region_event::{KeyModifiers, RegionEvent, RegionReply};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::interface_widgets::widget_behaviour::WidgetBehaviour;
use crate::layout::default_theme::default_theme;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::image_editor::canvas_gestures::CanvasGesture;
use crate::image_editor::canvas_layout::{CanvasInputs, lay_out_canvas};
use crate::image_editor::generated_pictures::{
    GeneratedPicture, UvBounds, stretch_picture, vectorscope_picture, waveform_picture,
};
use crate::layout::header_strip::HeaderStrip;
use crate::layout::kept_header::KeptHeader;

use crate::image_editor::header_rows::{HeaderInputs, lay_out_header};
use crate::image_editor::image_area_settings::{ImageAreaSettings, SidebarTab, WorkspaceStart};
use crate::image_editor::image_editor_geometry::ImageEditorGeometry;
use crate::image_editor::image_editor_shown::{ScopeRequest, StretchRequest};
use crate::image_editor::image_editor_snapshot::{ImageEditorSnapshot, SnapshotRequest};
use crate::image_editor::image_menu_effect::{MenuContext, MenuItemState};
use crate::image_editor::image_menus::{ImageMenu, image_menu};
use crate::image_editor::image_part_tree::adopt_image_sections;
use crate::image_editor::image_view_actions::view_transform_of;
use crate::image_editor::image_view_transform::ImageViewTransform;
use crate::image_editor::menu_operations::menu_item_state;
use crate::image_editor::popover_layout::{OpenPopover, PopoverInputs, lay_out_popover};
use crate::image_editor::sidebar_layout::{SidebarInputs, lay_out_sidebar, shown_sidebar_tab};
use crate::image_editor::sidebar_tables::panels_closed_at_first;
use crate::image_editor::tool_column::{ToolColumnInputs, active_tool_title, lay_out_tool_column, tool_groups};
use crate::image_editor::tool_panels::{lay_out_tool_panels, new_tool_panels};
use crate::image_editor::tool_settings_layout::lay_out_tool_settings;
use crate::image_editor::uv_editor_tools::{OneShotSelect, UvEditorTool};
use crate::image_editor::uv_sculpt_radial::sculpt_radial_ring;
use crate::image_editor::widget_commands::open_new_image_dialog;
use crate::mask_overlay::mask_overlay_picture::MaskOverlayPicture;
use crate::region::interface_region::InterfaceRegion;
use crate::screen::editor_part::ImageMode;
use crate::tree::node_id::TreePartId;
use crate::tree::section_cuts::SectionCuts;
use crate::tree::sectioned_part_tree::SectionedPartTree;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct GeneratedKey {
    pub snapshot_generation: u64,
    pub waveform: Option<(String, u32)>,
    pub vectorscope: Option<u32>,
    pub stretch: bool,
}

#[derive(Clone, Debug, Default)]
pub struct GeneratedCache {
    pub key: Option<GeneratedKey>,
    pub waveform: Option<GeneratedPicture>,
    pub vectorscope: Option<GeneratedPicture>,
    pub stretch: Option<(GeneratedPicture, UvBounds)>,
}

#[derive(Clone)]
pub struct ImageEditorRegion {
    part_tree: SectionedPartTree,
    pub header_scroll: HeaderStrip,
    pub header_kept: KeptHeader,
    pub tool_settings_kept: KeptHeader,
    pub tool_settings_scroll: HeaderStrip,
    pub is_uv_editor: bool,
    pub area_key: String,
    pub snapshot: ImageEditorSnapshot,
    pub snapshot_generation: u64,
    pub settings: ImageAreaSettings,
    pub closed_panels: BTreeSet<String>,
    pub behaviour: WidgetBehaviour,
    pub gesture: Option<CanvasGesture>,
    pub gesture_count: u64,
    pub pointer: Option<RegionPoint>,
    pub modifiers: KeyModifiers,
    pub mask_press: Option<RegionPoint>,
    pub pixels_per_point: f64,
    pub uv_vertex_sent: Option<(u64, usize, f64)>,
    pub popover: Option<OpenPopover>,
    pub popover_rect: Option<PointRect>,
    pub menu_anchor: PointRect,
    pub opened_menu: Option<ImageMenuName>,
    pub slot_rename: Option<(usize, TextEditing)>,
    pub tool_panels: InterfaceRegion,
    pub tool_panels_focused: bool,
    pub sidebar_scroll_points: f32,
    pub sidebar_content_points: f32,
    embedded_regions: std::collections::HashMap<String, KeptRegion>,
    pub generated: GeneratedCache,
    pub known_images: Vec<u64>,
    pub shows_next_new_image: bool,
    pub picked_colour_field: Option<ImageField>,
    pub tooltip: Option<String>,
    pub theme: DrawnTheme,
    pub view: RegionView,
    pub laid_out: LaidOutRegion,
    pub fresh: bool,
    pub painted: bool,
    pub started: bool,
    values_read_through: Option<u64>,
}

impl ImageEditorRegion {
    pub fn panel_trees(&self) -> Vec<&crate::tree::kept_region::KeptRegion> {
        self.embedded_regions.values().collect()
    }

    pub fn header_trees(&self) -> Vec<&crate::tree::placed_tree::PlacedTree> {
        vec![self.header_scroll.tree(), self.tool_settings_scroll.tree()]
    }

    pub fn part_tree(&self) -> &SectionedPartTree {
        &self.part_tree
    }

    pub fn new(is_uv_editor: bool) -> Self {
        Self {
            part_tree: SectionedPartTree::new(TreePartId::IMAGE),
            header_scroll: HeaderStrip::default(),
            header_kept: KeptHeader::default(),
            tool_settings_kept: KeptHeader::default(),
            tool_settings_scroll: HeaderStrip::default(),
            is_uv_editor,
            area_key: String::new(),
            snapshot: ImageEditorSnapshot { is_uv_editor, ..ImageEditorSnapshot::default() },
            snapshot_generation: 0,
            settings: ImageAreaSettings::default(),
            mask_press: None,
            closed_panels: panels_closed_at_first(),
            behaviour: WidgetBehaviour::new(),
            gesture: None,
            gesture_count: 0,
            pointer: None,
            modifiers: KeyModifiers::default(),
            pixels_per_point: 1.0,
            uv_vertex_sent: None,
            popover: None,
            popover_rect: None,
            menu_anchor: PointRect::new(0.0, 0.0, 1.0, 1.0),
            opened_menu: None,
            slot_rename: None,
            tool_panels: new_tool_panels(),
            tool_panels_focused: false,
            sidebar_scroll_points: 0.0,
            sidebar_content_points: 0.0,
            embedded_regions: std::collections::HashMap::new(),
            generated: GeneratedCache::default(),
            known_images: Vec::new(),
            shows_next_new_image: false,
            picked_colour_field: None,
            tooltip: None,
            theme: default_theme(),
            view: RegionView::default(),
            laid_out: LaidOutRegion::default(),
            fresh: false,
            painted: false,
            started: false,
            values_read_through: None,
        }
    }

    pub fn values_read_through(&self) -> Option<u64> {
        self.values_read_through
    }

    pub fn note_values_read_through(&mut self, revision: u64) {
        self.values_read_through = Some(revision);
    }

    pub fn is_uv_editor(&self) -> bool {
        self.is_uv_editor
    }

    pub fn set_area_key(&mut self, area_key: &str) {
        if self.area_key != area_key {
            self.area_key = area_key.to_owned();
        }
    }

    pub fn settings(&self) -> &ImageAreaSettings {
        &self.settings
    }

    pub fn choose_mode(&mut self, mode: ImageEditorMode) {
        if self.settings.chosen_mode == Some(mode) {
            return;
        }

        self.settings.chosen_mode = Some(mode);
        self.forget_layout();
    }

    pub fn choose_mask_tool(&mut self, tool: MaskEditorTool) {
        if self.settings.mask_tool == tool {
            return;
        }

        self.settings.mask_tool = tool;
        self.forget_layout();
    }

    pub fn choose_uv_tool(&mut self, tool: UvEditorTool) {
        if self.settings.uv_tool == tool {
            return;
        }

        self.settings.uv_tool = tool;
        self.settings.one_shot_select = OneShotSelect::None;
        self.forget_layout();
    }

    pub fn snapshot(&self) -> &ImageEditorSnapshot {
        &self.snapshot
    }

    pub fn popover(&self) -> Option<&OpenPopover> {
        self.popover.as_ref()
    }

    pub fn holds_dialog(&self) -> bool {
        self.popover.as_ref().is_some_and(|open| open.kind.is_dialog())
    }

    pub fn gesture(&self) -> Option<&CanvasGesture> {
        self.gesture.as_ref()
    }

    pub fn active_tool(&self) -> Option<String> {
        active_tool_title(&self.snapshot, &self.settings)
    }

    pub fn image_mode(&self) -> ImageMode {
        ImageMode::of_shown(self.is_uv_editor, self.settings.mode(self.snapshot.in_texture_paint))
    }

    pub fn edits_masks(&self) -> bool {
        !self.is_uv_editor && self.settings.mode(self.snapshot.in_texture_paint) == ImageEditorMode::Mask
    }

    pub fn show_image(&mut self, image: Option<u64>) {
        self.settings.show_image(image);
        self.forget_layout();
    }

    pub fn shows_paint_shelf(&self) -> bool {
        self.paints_in_space()
    }

    fn paints_in_space(&self) -> bool {
        !self.is_uv_editor
            && !self.snapshot.shows_render()
            && self.settings.mode(self.snapshot.in_texture_paint) == ImageEditorMode::Paint
    }

    pub fn wants_workspace_start(&self) -> bool {
        !self.started
    }

    pub fn start_in_workspace(&mut self, start: &WorkspaceStart<'_>) {
        if self.started {
            return;
        }

        self.started = true;
        self.settings.start_in_workspace(start);
        self.forget_layout();
    }

    pub fn menu(&self, asked: ImageMenuName) -> Option<ImageMenu> {
        let menu = self.opened_menu.filter(|opened| *opened == asked)?;

        Some(image_menu(menu, &self.menu_context()))
    }

    pub fn image_menu_of(&self, menu: ImageMenuName) -> ImageMenu {
        image_menu(menu, &self.menu_context())
    }

    pub fn menu_item_state(&self, menu_item: ImageMenuItem) -> MenuItemState {
        menu_item_state(menu_item, &self.menu_context())
    }

    pub fn menu_context(&self) -> MenuContext<'_> {
        let size = self
            .snapshot
            .picture
            .as_ref()
            .map_or([256.0, 256.0], |picture| [f64::from(picture.width_pixels), f64::from(picture.height_pixels)]);

        MenuContext {
            snapshot: &self.snapshot,
            settings: &self.settings,
            image_size_pixels: size,
            area_key: &self.area_key,
        }
    }

    pub fn generated_pictures(&self) -> Vec<&GeneratedPicture> {
        let generated = &self.generated;

        generated
            .waveform
            .iter()
            .chain(generated.vectorscope.iter())
            .chain(generated.stretch.iter().map(|(picture, _)| picture))
            .collect()
    }

    pub fn mask_overlay(&self) -> Option<&MaskOverlayPicture> {
        self.snapshot.mask.canvas.overlay.as_ref().filter(|_| self.edits_masks())
    }

    fn shows_scopes(&self) -> bool {
        self.settings.shows_sidebar && shown_sidebar_tab(&self.snapshot, &self.settings) == SidebarTab::Scopes
    }

    pub fn shows_node_gizmo(&self) -> bool {
        let settings = &self.settings;

        settings.shows_gizmo && settings.shows_active_node_gizmo && self.snapshot.shows_compositing()
    }

    fn shows_stretch(&self) -> bool {
        self.snapshot.shows_uv_editing() && self.settings.shows_overlays && self.settings.shows_stretch
    }

    pub fn snapshot_request(&self) -> SnapshotRequest {
        let mode = self.settings.mode(self.snapshot.in_texture_paint);
        let aspect = self.snapshot.picture.as_ref().map_or([1.0, 1.0], |picture| picture.display_aspect);
        let scopes = self.shows_scopes().then_some(ScopeRequest {
            accuracy_percent: self.settings.scope_accuracy_percent,
            full_resolution: self.settings.scopes_full_resolution,
            waveform_mode: self.settings.waveform_mode,
        });

        SnapshotRequest {
            is_uv_editor: self.is_uv_editor,
            in_paint_mode: self.paints_in_space(),
            edits_masks: self.edits_masks(),
            shown_image: self.settings.image,
            channels: self.settings.channels,
            wants_uv_layout: self.is_uv_editor || mode == ImageEditorMode::Paint,
            modified_edges: self.settings.shows_overlays && self.settings.shows_modified_edges,
            stitch: self.stitch_request(),
            stretch: self.shows_stretch().then_some(StretchRequest { kind: self.settings.stretch_kind, aspect }),
            sample_pixel: self.settings.sample_pixel,
            sample_size: self.settings.sample_size,
            scopes,
            sample_line: self.settings.sample_line.filter(|_| self.shows_scopes()),
            node_gizmo_points_per_pixel: self
                .shows_node_gizmo()
                .then(|| self.view_transform().points_per_pixel() as f32),
        }
    }

    pub fn wants_snapshot(&self) -> bool {
        self.snapshot.answered != self.snapshot_request()
    }

    pub fn adopt(&mut self, snapshot: ImageEditorSnapshot) {
        let mut snapshot = snapshot;

        snapshot.is_uv_editor = self.is_uv_editor;

        let settings_before = self.settings.clone();
        let image_ids: Vec<u64> = snapshot.images.iter().map(|entry| entry.id).collect();

        if self.shows_next_new_image
            && let Some(created) = image_ids.iter().find(|image| !self.known_images.contains(image))
        {
            self.shows_next_new_image = false;
            self.settings.show_image(Some(*created));
        }

        self.known_images = image_ids;
        self.settings.follow_image(snapshot.active_texture_image);
        if let Some(image) = self.settings.image
            && snapshot.image_named(image).is_none()
        {
            self.settings.show_image(None);
        }
        if snapshot == self.snapshot && settings_before == self.settings {
            return;
        }

        self.snapshot = snapshot;
        self.snapshot_generation += 1;
        self.end_stitch_without_preview();
        self.forget_layout();
    }

    pub fn needs_paint(&self) -> bool {
        !self.fresh || !self.painted
    }

    pub fn note_painted(&mut self) {
        self.painted = true;
    }

    pub fn hovered_tooltip(&self) -> Option<&str> {
        self.tooltip.as_deref()
    }

    pub fn view_transform(&self) -> ImageViewTransform {
        let geometry = self.geometry();

        view_transform_of(&self.settings, &self.snapshot, geometry.canvas, self.pixels_per_point)
    }

    pub fn scroll_header_strip(
        &mut self,
        over_tool_settings: bool,
        delta_x_points: f32,
        delta_y_points: f32,
    ) -> RegionReply {
        let scroll = if over_tool_settings { &mut self.tool_settings_scroll } else { &mut self.header_scroll };

        if !scroll.scrolled(delta_x_points, delta_y_points) {
            return RegionReply::default();
        }

        self.forget_layout();

        RegionReply { redraw: true, ..RegionReply::default() }
    }

    pub fn geometry(&self) -> ImageEditorGeometry {
        ImageEditorGeometry::of_region(
            self.view.width_points,
            self.view.height_points,
            self.settings.shows_sidebar,
            self.settings.shows_tool_settings,
            self.settings.header_side,
        )
    }

    pub fn laid_out(&mut self, view: &RegionView, atlas: &mut TextMeasure) -> &LaidOutRegion {
        if view.width_points != self.view.width_points || view.height_points != self.view.height_points {
            self.view = *view;
            self.forget_layout();
        }
        if self.fresh {
            return &self.laid_out;
        }

        self.refresh_generated();
        self.rebuild_layout(atlas);
        self.fresh = true;

        &self.laid_out
    }

    fn refresh_generated(&mut self) {
        let settings = &self.settings;
        let scopes = self.snapshot.scopes.as_ref().filter(|_| self.shows_scopes());
        let key = GeneratedKey {
            snapshot_generation: self.snapshot_generation,
            waveform: scopes
                .map(|_| (settings.waveform_mode.identifier().to_owned(), settings.waveform_alpha.to_bits())),
            vectorscope: scopes.map(|_| settings.vectorscope_alpha.to_bits()),
            stretch: self.shows_stretch(),
        };
        if self.generated.key.as_ref() == Some(&key) {
            return;
        }

        self.generated.waveform = scopes.and_then(|found| waveform_picture(found, settings));
        self.generated.vectorscope = scopes.and_then(|found| vectorscope_picture(found, settings));
        self.generated.stretch = if key.stretch { stretch_picture(&self.snapshot.uv_meshes) } else { None };
        self.generated.key = Some(key);
    }

    fn brush_ring(&self) -> Option<(RegionPoint, f32)> {
        if let Some(CanvasGesture::Radial(radial)) = &self.gesture {
            return Some(sculpt_radial_ring(radial));
        }

        let pointer = self.pointer.filter(|point| self.geometry().canvas.contains(*point))?;
        if let Some(CanvasGesture::Sculpt { radius_points, .. }) = &self.gesture {
            return Some((pointer, *radius_points));
        }
        if let Some(radius_points) = self.mask_circle_points() {
            return Some((pointer, radius_points));
        }
        if !self.snapshot.shows_uv_editing() || self.popover.is_some() {
            return None;
        }

        match self.settings.uv_tool {
            UvEditorTool::SelectCircle => Some((pointer, self.settings.uv_circle_radius_pixels as f32)),
            tool if tool.sculpt_brush().is_some() => {
                Some((pointer, (0.5 * self.snapshot.uv_sculpt.size_pixels) as f32))
            }
            _ => None,
        }
    }

    fn rebuild_layout(&mut self, atlas: &mut TextMeasure) {
        let geometry = self.geometry();
        let tool_panels_rect = self.tool_panels_rect();
        let transform = self.view_transform();
        let (drawn_box, drawn_lasso, drawn_line) = match &self.gesture {
            Some(CanvasGesture::Select { start, current, moved: true, .. }) => (Some((*start, *current)), None, None),
            Some(CanvasGesture::Boxing { start, current, .. }) => (Some((*start, *current)), None, None),
            Some(CanvasGesture::Lasso { points, .. } | CanvasGesture::Mask(MaskGesture::Lasso { points, .. })) => {
                (None, Some(points.as_slice()), None)
            }
            Some(CanvasGesture::Mask(_)) => (self.mask_box_corners(), None, None),
            Some(CanvasGesture::SampleLine { start, current }) => (None, None, Some((*start, *current))),
            _ => (None, None, None),
        };
        let mut draw = std::mem::take(&mut self.laid_out.draw);
        let mut hits = std::mem::take(&mut self.laid_out.hits);

        draw.items.clear();
        draw.background = None;
        hits.targets.clear();

        let mut embedded_regions = std::mem::take(&mut self.embedded_regions);
        let mut painter = ImageEditorPainter::new(
            &mut draw,
            &mut hits,
            atlas,
            &self.theme,
            self.behaviour.states(),
            &mut embedded_regions,
        );
        let canvas_inputs = CanvasInputs {
            snapshot: &self.snapshot,
            settings: &self.settings,
            view: transform,
            drawn_box,
            drawn_lasso,
            drawn_line,
            brush_ring: self.brush_ring(),
            annotation: match &self.gesture {
                Some(CanvasGesture::Annotate(annotation)) => Some(annotation),
                _ => None,
            },
            stretch: self.generated.stretch.as_ref().map(|(picture, bounds)| (picture.id, *bounds)),
            node_gizmo: self.snapshot.node_gizmo.as_ref().filter(|_| self.shows_node_gizmo()).map(|gizmo| {
                let dragged = match &self.gesture {
                    Some(CanvasGesture::NodeGizmo(drag)) => Some(drag.handle),
                    _ => None,
                };
                (gizmo, dragged)
            }),
        };

        let mut cuts = SectionCuts::default();

        lay_out_canvas(&mut painter, &canvas_inputs);
        cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());
        if self.settings.shows_toolbar {
            let inputs = ToolColumnInputs {
                groups: tool_groups(&self.snapshot, &self.settings),
                active: active_tool_title(&self.snapshot, &self.settings),
                remembered: &self.settings.remembered_tools,
            };

            lay_out_tool_column(&mut painter, &inputs, geometry.canvas);
            cuts.cut(RegionType::Tools, painter.draw.items.len(), painter.hits.targets.len());
        }
        if let Some(sidebar) = geometry.sidebar {
            let inputs = SidebarInputs {
                snapshot: &self.snapshot,
                settings: &self.settings,
                closed_panels: &self.closed_panels,
                scroll_points: self.sidebar_scroll_points,
                waveform: self.generated.waveform.as_ref().map(|picture| picture.id),
                vectorscope: self.generated.vectorscope.as_ref().map(|picture| picture.id),
                slot_rename: self.slot_rename.as_ref(),
            };

            self.sidebar_content_points = lay_out_sidebar(&mut painter, sidebar, &inputs);
            cuts.cut(RegionType::Ui, painter.draw.items.len(), painter.hits.targets.len());
        }
        if let Some(rect) = tool_panels_rect {
            lay_out_tool_panels(&mut painter, &mut self.tool_panels, rect, self.pixels_per_point as f32);
            cuts.cut(RegionType::Ui, painter.draw.items.len(), painter.hits.targets.len());
        }
        if let Some(strip) = geometry.tool_settings {
            let shown_strip = (&mut self.tool_settings_scroll, &mut self.tool_settings_kept);

            lay_out_tool_settings(&mut painter, strip, &self.snapshot, &self.settings, shown_strip);
            cuts.cut(RegionType::ToolHeader, painter.draw.items.len(), painter.hits.targets.len());
        }

        lay_out_header(
            &mut painter,
            &geometry,
            &HeaderInputs { snapshot: &self.snapshot, settings: &self.settings },
            &mut self.header_scroll,
            &mut self.header_kept,
        );
        cuts.cut(RegionType::Header, painter.draw.items.len(), painter.hits.targets.len());
        self.popover_rect = None;
        if let Some(open) = &self.popover {
            let first_popover_hit = painter.hits.targets.len();
            let bounds = PointRect::new(0.0, 0.0, self.view.width_points, self.view.height_points);
            let inputs = PopoverInputs {
                snapshot: &self.snapshot,
                settings: &self.settings,
                closed_panels: &self.closed_panels,
            };

            self.popover_rect = Some(lay_out_popover(&mut painter, open, &inputs, bounds));
            painter.hits.targets.drain(..first_popover_hit);
            cuts = SectionCuts::default();
            cuts.cut(RegionType::Window, painter.draw.items.len(), painter.hits.targets.len());
        }

        for target in &mut hits.targets {
            if let HitAction::SetProperty { field, .. } = &mut target.action
                && let Some(image_field) = ImageField::of_laid_out_path(field.path())
            {
                *field = image_field.panel_field();
            }
        }

        self.embedded_regions = embedded_regions;
        self.laid_out = LaidOutRegion { draw, hits, content_height_points: self.view.height_points };

        let sections = cuts.into_sections();
        let reads = {
            let widgets = self
                .header_scroll
                .tree()
                .widget_reads()
                .chain(self.tool_settings_scroll.tree().widget_reads())
                .chain(self.tool_panels.kept_region().widget_reads())
                .chain(self.embedded_regions.values().flat_map(|region| region.widget_reads()));

            crate::tree::sectioned_part_tree::SectionReads::of(widgets, &|region| self.reads_of(region))
        };

        adopt_image_sections(&mut self.part_tree, &self.laid_out, &sections, &reads);
    }

    pub fn respond(&mut self, event: &RegionEvent) -> RegionReply {
        self.respond_to_event(event)
    }

    pub fn forget_painting(&mut self) {
        self.theme.follow_drawn();
        self.forget_layout();
    }

    pub fn set_shows_menus(&mut self, shows_menus: bool) {
        if shows_menus == self.settings.shows_menus {
            return;
        }

        self.settings.shows_menus = shows_menus;
        self.forget_layout();
    }

    pub fn forget_layout(&mut self) {
        self.fresh = false;
        self.painted = false;
    }

    pub fn show_new_image_dialog(&mut self) {
        open_new_image_dialog(&mut self.popover);
        self.forget_layout();
    }
}
