use std::collections::{BTreeSet, HashMap};

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, WidgetStates};
use crate::layout::panel_reordering::PanelReordering;
use crate::layout::region_view::RegionView;
use crate::tree::kept_region::{KeptRegion, RegionInputs};
use melyth_interface_draw::draw_list::DrawItem;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_foundation::interface_draw_list::widget_colours::InterfaceTheme;

use crate::animation_editors::animation_editor_kind::AnimationEditorKind;
use crate::animation_editors::animation_sidebar_tab::AnimationSidebarTab;
use crate::animation_editors::animation_snapshot::AnimationEditorsSnapshot;
use crate::animation_editors::sidebar_cards::card_panels;
use crate::animation_editors::sidebar_tab_choice::{ShownSidebarTabs, keeps_panel, shown_tabs_of};
use crate::animation_editors::sidebar_tables::SidebarTables;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::category_tabs::{CategoryRail, CategoryTab, TabSide, lay_out_category_tabs};
use crate::panels::panel_row::RegionLayout;
use melyth_interface_draw::draw_list::LineSegment;
use melyth_interface_draw::draw_list::RoundBox;
use melyth_interface_draw::draw_list::RoundedCorners;

pub const STRIP_PANEL: &str = "NLA_PT_stripname";

pub const TAB_STRIP_POINTS: f32 = 22.0;

pub struct SidebarContent {
    pub layout: RegionLayout,
    pub values: HashMap<String, ShownValue>,
    pub tabs: ShownSidebarTabs,
}

pub fn sidebar_content_of(
    editor: AnimationEditorKind,
    snapshot: &AnimationEditorsSnapshot,
    closed: &BTreeSet<String>,
    tables: &SidebarTables,
    wanted_tab: Option<AnimationSidebarTab>,
) -> SidebarContent {
    let mut values = HashMap::new();
    let mut panels = card_panels(editor, &snapshot.sidebar, &mut values, closed);
    let tabled = tables.tabled_panels(snapshot, closed);

    panels.extend(tabled.panels);
    values.extend(tabled.values);

    let tabs = shown_tabs_of(editor, &panels, wanted_tab);

    panels.retain(|shown| keeps_panel(&tabs, &shown.id));

    SidebarContent { layout: RegionLayout { panels: panels.into(), property_split: true }, values, tabs }
}

fn moved_rect(rect: PointRect, origin: RegionPoint) -> PointRect {
    PointRect::new(rect.x + origin.x, rect.y + origin.y, rect.width, rect.height)
}

pub struct SidebarFrame<'frame> {
    pub rect: PointRect,
    pub scroll_points: f32,
    pub states: &'frame WidgetStates,
    pub theme: &'frame InterfaceTheme,
}

pub fn lay_out_sidebar(
    content: &SidebarContent,
    frame: &SidebarFrame<'_>,
    (atlas, kept): (&mut TextMeasure, &mut KeptRegion),
    draw_items: &mut Vec<DrawItem>,
    hits: &mut HitList,
) -> f32 {
    let strip_points = if content.tabs.draws_tab_strip() { TAB_STRIP_POINTS } else { 0.0 };
    let view = RegionView {
        width_points: (frame.rect.width - strip_points).max(0.0),
        height_points: frame.rect.height,
        scroll_y_points: frame.scroll_points,
    };
    let inputs = RegionInputs {
        layout: &content.layout,
        values: &content.values,
        states: frame.states,
        theme: frame.theme,
        view: &view,
        reordering: PanelReordering::ByGrip,
    };
    let laid = kept.laid_out(inputs, atlas);
    let origin = RegionPoint { x: frame.rect.x, y: frame.rect.y };

    draw_items.push(DrawItem::RoundBox(RoundBox {
        rect: frame.rect,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: frame.theme.region_background,
        fill_bottom: frame.theme.region_background,
        outline: crate::animation_editors::editor_colours::TRANSPARENT,
        emboss: None,
    }));
    draw_items.extend(laid.draw.items.iter().map(|drawn| drawn.moved_by(origin)));
    for mut target in laid.hits.targets.iter().cloned() {
        target.rect = moved_rect(target.rect, origin);
        hits.targets.push(target);
    }

    draw_items.push(DrawItem::Line(LineSegment {
        from: RegionPoint { x: frame.rect.x + 0.5, y: frame.rect.y },
        to: RegionPoint { x: frame.rect.x + 0.5, y: frame.rect.max_y() },
        width_points: 1.0,
        colour: crate::animation_editors::editor_colours::sidebar_edge(),
    }));

    if content.tabs.draws_tab_strip() {
        lay_out_tab_strip(&content.tabs, frame, atlas, draw_items, hits);
    }

    laid.content_height_points
}

fn lay_out_tab_strip(
    shown: &ShownSidebarTabs,
    frame: &SidebarFrame<'_>,
    atlas: &mut TextMeasure,
    draw_items: &mut Vec<DrawItem>,
    hits: &mut HitList,
) {
    let strip =
        PointRect::new(frame.rect.max_x() - TAB_STRIP_POINTS, frame.rect.y, TAB_STRIP_POINTS, frame.rect.height);
    let tabs: Vec<CategoryTab> = shown
        .tabs
        .iter()
        .map(|tab| CategoryTab {
            title: tab.title().to_owned(),
            operation: PressedOperation::AnimationSidebarTab(*tab),
            active: shown.active == Some(*tab),
            enabled: true,
        })
        .collect();
    let rail = CategoryRail {
        column: PointRect::new(strip.x + 1.0, strip.y, strip.width - 2.0, strip.height),
        side: TabSide::RightOfRegion,
        states: frame.states,
        theme: frame.theme,
    };

    draw_items.push(DrawItem::RoundBox(RoundBox {
        rect: strip,
        radius_points: 0.0,
        corners: RoundedCorners::NONE,
        fill_top: frame.theme.panel_back,
        fill_bottom: frame.theme.panel_back,
        outline: crate::animation_editors::editor_colours::TRANSPARENT,
        emboss: None,
    }));

    let laid = lay_out_category_tabs(&tabs, &rail, atlas);

    draw_items.extend(laid.draw.items);
    hits.targets.extend(laid.hits.targets);
}
