use std::collections::BTreeSet;

use crate::hit_path::hit_list::TextEditing;
use crate::image_editor_drawing::image_editor_colours::{sidebar_back, sidebar_edge, tab_column_back};
use crate::image_editor_drawing::image_editor_painter::ImageEditorPainter;
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::widget_id_of;
use crate::tree::kept_region::RegionInputs;
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_area_settings::{ImageAreaSettings, SidebarTab};
use crate::image_editor::image_editor_controls::{ImageEditorPress, SLOT_RENAME};
use crate::image_editor::image_editor_snapshot::ImageEditorSnapshot;
use crate::image_editor::sidebar_tables::{SidebarContent, sidebar_content};
use crate::image_editor::sidebar_template_rows::SidebarFacts;
use crate::layout::category_tabs::CategoryTab;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

const SIDEBAR_MARGIN_POINTS: f32 = 8.0;
const TAB_COLUMN_POINTS: f32 = 22.0;
const TAB_INSET_POINTS: f32 = 2.0;
const SIDEBAR_KEPT_REGION: &str = "sidebar";

pub struct SidebarInputs<'inputs> {
    pub snapshot: &'inputs ImageEditorSnapshot,
    pub settings: &'inputs ImageAreaSettings,
    pub closed_panels: &'inputs BTreeSet<String>,
    pub scroll_points: f32,
    pub waveform: Option<PictureId>,
    pub vectorscope: Option<PictureId>,
    pub slot_rename: Option<&'inputs (usize, TextEditing)>,
}

pub fn sidebar_tabs(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> Vec<SidebarTab> {
    let shows_image = settings.image.is_some();
    let space_paints = !snapshot.is_uv_editor && settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Paint;
    let object_paints = snapshot.in_texture_paint;
    let uv_editing = snapshot.shows_uv_editing();
    let has_scopes_tab = shows_image && !space_paints && !object_paints && !snapshot.in_edit_mode;
    let edits_mask = !snapshot.is_uv_editor
        && settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Mask
        && snapshot.mask.active.is_some();

    [
        (SidebarTab::Image, uv_editing),
        (SidebarTab::Tool, true),
        (SidebarTab::Mask, edits_mask),
        (SidebarTab::Image, shows_image && !uv_editing),
        (SidebarTab::View, true),
        (SidebarTab::Scopes, has_scopes_tab),
    ]
    .into_iter()
    .filter_map(|(tab, shown)| shown.then_some(tab))
    .collect()
}

pub fn shown_sidebar_tab(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> SidebarTab {
    let tabs = sidebar_tabs(snapshot, settings);
    let chosen = settings.sidebar_tab.filter(|tab| tabs.contains(tab));

    chosen.or_else(|| tabs.first().copied()).unwrap_or(SidebarTab::Tool)
}

pub fn hosts_paint_panels(snapshot: &ImageEditorSnapshot, settings: &ImageAreaSettings) -> bool {
    !snapshot.is_uv_editor
        && shown_sidebar_tab(snapshot, settings) == SidebarTab::Tool
        && settings.mode(snapshot.in_texture_paint) == ImageEditorMode::Paint
}

fn tab_column(sidebar: PointRect) -> PointRect {
    let width = TAB_COLUMN_POINTS.min(sidebar.width);

    PointRect::new(sidebar.max_x() - width, sidebar.y, width, sidebar.height)
}

fn place_tabs(painter: &mut ImageEditorPainter<'_>, sidebar: PointRect, inputs: &SidebarInputs<'_>) {
    let column = tab_column(sidebar);
    let current = shown_sidebar_tab(inputs.snapshot, inputs.settings);
    let tabs: Vec<CategoryTab> = sidebar_tabs(inputs.snapshot, inputs.settings)
        .into_iter()
        .map(|tab| CategoryTab {
            title: tab.title().to_owned(),
            operation: PressedOperation::ImagePress(ImageEditorPress::ShowSidebarTab(tab)),
            active: tab == current,
            enabled: true,
        })
        .collect();

    painter.push_flat_box(column, tab_column_back());
    painter.place_category_tabs(
        &tabs,
        PointRect::new(column.x + TAB_INSET_POINTS, column.y, column.width - 2.0 * TAB_INSET_POINTS, column.height),
    );
}

pub fn sidebar_body(sidebar: PointRect) -> PointRect {
    let top = sidebar.y + SIDEBAR_MARGIN_POINTS;
    let width = (sidebar.width - tab_column(sidebar).width).max(0.0);

    PointRect::new(sidebar.x, top, width, (sidebar.max_y() - top).max(0.0))
}

fn shown_sidebar_content(inputs: &SidebarInputs<'_>) -> SidebarContent {
    let facts = SidebarFacts {
        snapshot: inputs.snapshot,
        settings: inputs.settings,
        waveform: inputs.waveform,
        vectorscope: inputs.vectorscope,
        slot_rename: inputs.slot_rename,
    };

    sidebar_content(&facts, shown_sidebar_tab(inputs.snapshot, inputs.settings), inputs.closed_panels)
}

fn place_panels(painter: &mut ImageEditorPainter<'_>, content: SidebarContent, body: PointRect, scroll: f32) -> f32 {
    let mut states = painter.states.clone();

    if let Some(mut editing) = content.editing {
        editing.widget = Some(widget_id_of(SLOT_RENAME));
        states.editing = editing;
    }

    let view = RegionView { width_points: body.width, height_points: body.height, scroll_y_points: scroll };
    let inputs = RegionInputs {
        layout: &content.layout,
        values: &content.values,
        states: &states,
        theme: painter.theme,
        view: &view,
        reordering: PanelReordering::Fixed,
    };
    let laid =
        painter.embedded.entry(SIDEBAR_KEPT_REGION.to_owned()).or_default().laid_out(inputs, painter.atlas).clone();
    let offset = RegionPoint { x: body.x, y: body.y };

    painter.push_clip(body);
    painter.draw.items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(offset)));
    painter.pop_clip();

    for mut target in laid.hits.targets {
        target.rect =
            PointRect::new(target.rect.x + body.x, target.rect.y + body.y, target.rect.width, target.rect.height);

        if target.rect.y >= body.y && target.rect.max_y() <= body.max_y() + target.rect.height {
            painter.push_hit(target);
        }
    }

    laid.content_height_points
}

pub fn lay_out_sidebar(painter: &mut ImageEditorPainter<'_>, sidebar: PointRect, inputs: &SidebarInputs<'_>) -> f32 {
    if sidebar.width <= 0.0 || sidebar.height <= 0.0 {
        return 0.0;
    }

    let content = (!hosts_paint_panels(inputs.snapshot, inputs.settings)).then(|| shown_sidebar_content(inputs));
    let body = sidebar_body(sidebar);

    painter.push_flat_box(sidebar, sidebar_back());
    painter.push_line(
        RegionPoint { x: sidebar.x + 0.5, y: sidebar.y },
        RegionPoint { x: sidebar.x + 0.5, y: sidebar.max_y() },
        1.0,
        sidebar_edge(),
    );
    painter.push_clip(sidebar);
    place_tabs(painter, sidebar, inputs);

    let content_height_points =
        content.map_or(0.0, |content| place_panels(painter, content, body, inputs.scroll_points));

    painter.pop_clip();

    content_height_points
}
