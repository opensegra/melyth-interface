use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::layout::category_tabs::{CategoryRail, CategoryTab, TabSide, lay_out_category_tabs};
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::tree::kept_region::{KeptRegion, RegionInputs};
use melyth_interface_draw::draw_list::{DrawItem, DrawList, LineSegment, RoundBox, RoundedCorners};
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

use crate::hit_path::pressed_operation::PressedOperation;
use crate::node_editor::node_editor_colours::{TRANSPARENT, sidebar_edge};
use crate::node_editor::node_editor_snapshot::NodeEditorSnapshot;
use crate::node_editor::node_sidebar_tab::SidebarTab;
use crate::node_editor::sidebar_tables::{SidebarContent, tab_is_shown};
use crate::operations::node_editor_operator::NodeEditorViewOperation;
use melyth_foundation::interface_draw_list::rgba::Rgba;

pub const TAB_STRIP_POINTS: f32 = 22.0;

fn flat_box(rect: PointRect, fill: Rgba) -> DrawItem {
    DrawItem::RoundBox(RoundBox {
        rect,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: fill,
        fill_bottom: fill,
        outline: TRANSPARENT,
        emboss: None,
    })
}

pub struct SidebarFrame<'frame> {
    pub rect: PointRect,
    pub scroll_y_points: f32,
    pub theme: &'frame InterfaceTheme,
    pub states: &'frame WidgetStates,
    pub tab: SidebarTab,
}

fn lay_out_tab_strip(
    snapshot: &NodeEditorSnapshot,
    frame: &SidebarFrame<'_>,
    atlas: &mut TextMeasure,
    draw: &mut DrawList,
    hits: &mut HitList,
) {
    let strip =
        PointRect::new(frame.rect.max_x() - TAB_STRIP_POINTS, frame.rect.y, TAB_STRIP_POINTS, frame.rect.height);
    let tabs: Vec<CategoryTab> = SidebarTab::ALL
        .into_iter()
        .filter(|tab| tab_is_shown(*tab, snapshot))
        .map(|tab| CategoryTab {
            title: tab.title().to_owned(),
            operation: PressedOperation::NodeEditorView(NodeEditorViewOperation::ShowSidebarTab(tab)),
            active: tab == frame.tab,
            enabled: true,
        })
        .collect();
    let rail = CategoryRail {
        column: PointRect::new(strip.x + 1.0, strip.y, strip.width - 2.0, strip.height),
        side: TabSide::RightOfRegion,
        states: frame.states,
        theme: frame.theme,
    };

    draw.push(flat_box(strip, frame.theme.panel_back));

    let laid = lay_out_category_tabs(&tabs, &rail, atlas);

    draw.items.extend(laid.draw.items);
    hits.targets.extend(laid.hits.targets);
}

pub fn lay_out_sidebar(
    snapshot: &NodeEditorSnapshot,
    content: &SidebarContent,
    frame: &SidebarFrame<'_>,
    (atlas, kept): (&mut TextMeasure, &mut KeptRegion),
    draw: &mut DrawList,
    hits: &mut HitList,
) -> f32 {
    let rect = frame.rect;
    let panels_width = (rect.width - TAB_STRIP_POINTS).max(0.0);
    let view =
        RegionView { width_points: panels_width, height_points: rect.height, scroll_y_points: frame.scroll_y_points };
    let inputs = RegionInputs {
        layout: &content.layout,
        values: &content.values,
        states: frame.states,
        theme: frame.theme,
        view: &view,
        reordering: PanelReordering::ByGrip,
    };
    let laid = kept.laid_out(inputs, atlas);
    let by = RegionPoint { x: rect.x, y: rect.y };

    draw.push(flat_box(rect, frame.theme.region_background));
    draw.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: rect.x + 0.5, y: rect.y },
        to: RegionPoint { x: rect.x + 0.5, y: rect.max_y() },
        width_points: 1.0,
        colour: sidebar_edge(),
    }));
    draw.items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(by)));

    let content_height_points = laid.content_height_points;

    hits.targets.extend(laid.hits.targets.iter().cloned().map(|mut target| {
        target.rect = PointRect::new(target.rect.x + by.x, target.rect.y + by.y, target.rect.width, target.rect.height);
        target
    }));
    lay_out_tab_strip(snapshot, frame, atlas, draw, hits);

    content_height_points
}
