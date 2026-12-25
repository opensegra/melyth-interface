use melyth_interface_draw::draw_list::{DrawItem, DrawList};
use melyth_interface_draw::point_rect::PointRect;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::layout::default_theme::default_theme;
use melyth_interface::layout::widget_look::DISABLED_ALPHA_FACTOR;
use melyth_interface::operations::properties_tab_id::tab_control_id;
use melyth_interface::region::navigation_chrome::{RailMetrics, RailPlacement, RailShown, lay_out_rail};
use melyth_interface::region::properties_navigation::{NavigationTab, PropertiesNavigation};
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn load_system_atlas() -> Result<GlyphAtlas, Box<dyn std::error::Error>> {
    let font_bytes = std::fs::read(SYSTEM_FONT_PATH)?;

    Ok(GlyphAtlas::new(&font_bytes, 2.0)?)
}

fn tab(id: &str) -> NavigationTab {
    NavigationTab {
        tab: PropertiesTab::of_id(id).unwrap_or(PropertiesTab::Tool),
        id: id.to_owned(),
        title: id.to_owned(),
        icon: format!("{}_ICON", id.to_uppercase()),
        dimmed: false,
        crumbs: Vec::new(),
    }
}

fn navigation() -> PropertiesNavigation {
    PropertiesNavigation {
        groups: vec![vec![tab("render"), tab("output")], vec![tab("object")]].into_iter().map(Into::into).collect(),
        rail_width_points: 40.0,
        context_height_points: 0.0,
        rail_on_right: false,
    }
}

fn rail() -> PointRect {
    PointRect::new(0.0, 26.0, 40.0, 400.0)
}

fn icon_tints(list: &DrawList, icon: &str) -> Vec<f32> {
    list.items
        .iter()
        .filter_map(|draw_item| match draw_item {
            DrawItem::Icon(mark) if mark.icon == icon => Some(mark.tint.alpha),
            _ => None,
        })
        .collect()
}

fn shown_with<'shown>(unmatched_tabs: &'shown [String]) -> RailShown<'shown> {
    RailShown { shown_tab: "render", hovered_tab: None, unmatched_tabs, widget_unit_points: 20.0 }
}

#[test]
fn the_tab_rail_takes_its_size_from_the_widget_unit() {
    let placement = RailPlacement::of(&navigation(), rail(), 20.0);
    let doubled = RailPlacement::of(&navigation(), rail(), 40.0);

    assert_eq!(placement.slots[0].rect.height, 28.0);
    assert_eq!(placement.icon_side_points, 16.0);
    assert_eq!(doubled.slots[0].rect.height, 56.0);
    assert_eq!(doubled.icon_side_points, 32.0);
    assert!(doubled.slots[1].rect.y - doubled.slots[0].rect.y > placement.slots[1].rect.y - placement.slots[0].rect.y);
}

#[test]
fn the_tabs_of_one_group_touch_as_the_reference_s_aligned_sublayout_does() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let navigation = navigation();
    let placement = RailPlacement::of(&navigation, rail(), 20.0);
    let laid = lay_out_rail(&navigation, &placement, rail(), shown_with(&[]), &mut atlas);
    let lines = laid.draw.items.iter().filter(|drawn| matches!(drawn, DrawItem::Line(_))).count();

    assert_eq!(RailMetrics::of_widget_unit(20.0).tab_gap_points, 0.0);
    assert_eq!(placement.slots[1].rect.y, placement.slots[0].rect.max_y());
    assert_eq!(placement.slots[2].rect.y - placement.slots[1].rect.max_y(), 6.0, "a group is parted by 6 pt");
    assert_eq!(lines, 1, "only the rail's own edge is drawn: a group gap is blank space in the reference");

    Ok(())
}

#[test]
fn the_rail_and_its_shown_tab_carry_the_reference_s_tab_block() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let navigation = navigation();
    let placement = RailPlacement::of(&navigation, rail(), 20.0);
    let laid = lay_out_rail(&navigation, &placement, rail(), shown_with(&[]), &mut atlas);
    let theme = default_theme();
    let back = laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(box_item) if box_item.rect == rail() => Some(box_item.fill_top),
        _ => None,
    });
    let shown_fill = laid.draw.items.iter().find_map(|drawn| match drawn {
        DrawItem::RoundBox(box_item) if box_item.rect.y == placement.slots[0].rect.y && box_item.rect.x >= rail().x => {
            Some((box_item.fill_top, box_item.radius_points))
        }
        _ => None,
    });
    let tabs: Vec<_> = laid.hits.targets.iter().map(|target| target.control_id.clone()).collect();

    assert_eq!(back, Some(theme.sidebar_tab_back), "the gutter is the reference's regions.sidebars.tab_back");
    assert_eq!(
        shown_fill,
        Some((theme.tab.inner_selected, theme.tab.roundness * theme.widget_unit_points)),
        "the shown tab is wcol_tab.inner_sel at the radius widget_tab takes from the widget unit"
    );
    assert_eq!(tabs, [tab_control_id("render"), tab_control_id("output"), tab_control_id("object")]);
    assert_eq!(
        PressedOperation::parsed(&tab_control_id("output")),
        Some(PressedOperation::PropertiesTab { tab: PropertiesTab::Output })
    );

    Ok(())
}

#[test]
fn a_tab_holding_no_search_match_is_drawn_inactive() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let navigation = navigation();
    let placement = RailPlacement::of(&navigation, rail(), 20.0);
    let unmatched = ["output".to_owned(), "object".to_owned()];
    let laid = lay_out_rail(&navigation, &placement, rail(), shown_with(&unmatched), &mut atlas);
    let tab_colours = default_theme().tab;

    assert_eq!(icon_tints(&laid.draw, "RENDER_ICON"), [tab_colours.text_selected.alpha]);
    assert_eq!(icon_tints(&laid.draw, "OUTPUT_ICON"), [tab_colours.text.alpha * DISABLED_ALPHA_FACTOR]);

    Ok(())
}

#[test]
fn the_shown_tab_fades_with_the_rest_when_it_holds_no_match() -> TestOutcome {
    let mut atlas = load_system_atlas()?;
    let navigation = navigation();
    let placement = RailPlacement::of(&navigation, rail(), 20.0);
    let unmatched = ["render".to_owned()];
    let laid = lay_out_rail(&navigation, &placement, rail(), shown_with(&unmatched), &mut atlas);
    let tab_colours = default_theme().tab;

    assert_eq!(icon_tints(&laid.draw, "RENDER_ICON"), [tab_colours.text_selected.alpha * DISABLED_ALPHA_FACTOR]);

    Ok(())
}
