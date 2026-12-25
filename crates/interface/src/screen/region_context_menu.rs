use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::{OperationChoice, PressedOperation};
use crate::layout::region_frame::{RegionAlignment, RegionType};
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_geometry::{PopupPlacement, SpecRect};
use crate::popup::popup_spec::{PopupContent, PopupSpec};

pub const HEADER_MENU_TITLE: &str = "Header";
pub const FOOTER_MENU_TITLE: &str = "Footer";
pub const NAVIGATION_BAR_MENU_TITLE: &str = "Navigation Bar";
pub const SHOW_HEADER_TITLE: &str = "Show Header";
pub const SHOW_TOOL_SETTINGS_TITLE: &str = "Show Tool Settings";
pub const SHOW_MENUS_TITLE: &str = "Show Menus";
pub const SHOW_FOOTER_TITLE: &str = "Show Footer";
pub const HIDE_TITLE: &str = "Hide";
pub const FLIP_TO_TOP: &str = "Flip to Top";
pub const FLIP_TO_BOTTOM: &str = "Flip to Bottom";
pub const FLIP_TO_LEFT: &str = "Flip to Left";
pub const FLIP_TO_RIGHT: &str = "Flip to Right";
pub const MOVE_SPLIT_AREA_TITLE: &str = "Move/Split Area";
pub const MAXIMIZE_AREA_TITLE: &str = "Maximize Area";
pub const RESTORE_AREAS_TITLE: &str = "Restore Areas";
pub const FOCUS_MODE_TITLE: &str = "Focus Mode";
pub const DUPLICATE_AREA_TITLE: &str = "Duplicate Area into New Window";
pub const CLOSE_AREA_TITLE: &str = "Close Area";
pub const MOVE_SPLIT_AREA_ICON: &str = "AREA_DOCK";
pub const CLOSE_AREA_ICON: &str = "X";
pub const VISIBLE_TABS_KEY: &str = "menu.visible_tabs";

pub const REGION_SUBMENU_PREFIX: &str = "menu.region.";

pub const VISIBLE_TABS_TITLE: &str = "Visible Tabs";
pub const CHECKED_BOX_ICON: &str = "CHECKBOX_HLT";
pub const UNCHECKED_BOX_ICON: &str = "CHECKBOX_DEHLT";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RegionMenuKind {
    Header,
    Footer,
    NavigationBar,
}

impl RegionMenuKind {
    pub fn of_region(region: RegionType) -> Option<Self> {
        match region {
            RegionType::Header | RegionType::ToolHeader => Some(Self::Header),
            RegionType::Footer => Some(Self::Footer),
            RegionType::NavigationBar => Some(Self::NavigationBar),
            _ => None,
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Self::Header => HEADER_MENU_TITLE,
            Self::Footer => FOOTER_MENU_TITLE,
            Self::NavigationBar => NAVIGATION_BAR_MENU_TITLE,
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegionMenuFacts {
    pub area: i64,
    pub region: RegionType,
    pub alignment: RegionAlignment,
    pub top_bar: bool,
    pub global: bool,
    pub header_shown: bool,
    pub tool_header_shown: Option<bool>,
    pub footer_shown: bool,
    pub shows_menus: bool,
    pub file_browser: bool,
    pub maximized: bool,
    pub visible_tabs: Option<Vec<(PropertiesTab, bool)>>,
}

pub fn flip_title(alignment: RegionAlignment) -> &'static str {
    match alignment {
        RegionAlignment::Left => FLIP_TO_RIGHT,
        RegionAlignment::Right => FLIP_TO_LEFT,
        RegionAlignment::Bottom => FLIP_TO_TOP,
        _ => FLIP_TO_BOTTOM,
    }
}

pub fn region_context_rows(facts: &RegionMenuFacts) -> Vec<MenuRow> {
    let Some(kind) = RegionMenuKind::of_region(facts.region) else { return Vec::new() };

    let mut rows = Vec::new();

    match kind {
        RegionMenuKind::Header => {
            if !facts.top_bar {
                rows.push(toggle_row(facts.area, RegionType::Header, SHOW_HEADER_TITLE, facts.header_shown));
            }
            if let Some(shown) = facts.tool_header_shown {
                rows.push(toggle_row(facts.area, RegionType::ToolHeader, SHOW_TOOL_SETTINGS_TITLE, shown));
            }

            let icon = if facts.shows_menus { CHECKED_BOX_ICON } else { UNCHECKED_BOX_ICON };

            rows.push(operator_row(
                facts.area,
                OperatorId::SCREEN_HEADER_TOGGLE_MENUS,
                None,
                SHOW_MENUS_TITLE,
                Some(icon),
            ));

            if !facts.top_bar {
                rows.push(grouped(flip_row(facts)));
                rows.extend(grouped_first(area_rows(facts)));
            }
        }
        RegionMenuKind::Footer => {
            rows.push(toggle_row(facts.area, RegionType::Footer, SHOW_FOOTER_TITLE, facts.footer_shown));
            rows.push(flip_row(facts));
            rows.extend(grouped_first(area_rows(facts)));
        }
        RegionMenuKind::NavigationBar => {
            rows.push(in_area_row(
                facts.area,
                PressedOperation::ToggleAreaRegion { region: RegionType::NavigationBar },
                HIDE_TITLE,
                None,
            ));
            rows.push(flip_row(facts));
            rows.extend(visible_tabs_row(facts));
        }
    }

    rows
}

fn visible_tabs_row(facts: &RegionMenuFacts) -> Option<MenuRow> {
    let tabs = facts.visible_tabs.as_ref()?;

    Some(MenuRow {
        key: VISIBLE_TABS_KEY.to_owned(),
        label: VISIBLE_TABS_TITLE.to_owned(),
        enabled: !tabs.is_empty(),
        submenu: tabs.iter().map(|(tab, shown)| visible_tab_row(facts.area, *tab, *shown)).collect(),
        ..MenuRow::default()
    })
}

fn region_submenu_rows(facts: &RegionMenuFacts) -> Vec<MenuRow> {
    let Some(kind) = RegionMenuKind::of_region(facts.region) else { return Vec::new() };

    let submenu = match kind {
        RegionMenuKind::NavigationBar => {
            let hide = PressedOperation::ToggleAreaRegion { region: RegionType::NavigationBar };

            vec![flip_row(facts), in_area_row(facts.area, hide, HIDE_TITLE, None)]
        }
        RegionMenuKind::Header | RegionMenuKind::Footer => region_context_rows(facts),
    };

    if submenu.is_empty() {
        return Vec::new();
    }

    let region_row = MenuRow {
        key: format!("{REGION_SUBMENU_PREFIX}{}", kind.title()),
        label: kind.title().to_owned(),
        submenu,
        ..MenuRow::default()
    };
    let tabs = if kind == RegionMenuKind::NavigationBar { visible_tabs_row(facts) } else { None };

    std::iter::once(region_row).chain(tabs).collect()
}

pub fn button_context_popup_spec(
    facts: &RegionMenuFacts,
    choices: &[OperationChoice],
    at: RegionPoint,
    confine: PointRect,
) -> Option<PopupSpec> {
    let mut rows: Vec<MenuRow> = choices
        .iter()
        .map(|choice| MenuRow {
            key: choice.option.identifier.clone(),
            label: choice.option.label.clone(),
            icon: choice.option.icon.clone(),
            operation: Some(ChoiceMenuOperation::Region(choice.operation.clone())),
            ..MenuRow::default()
        })
        .collect();
    let region_rows = region_submenu_rows(facts);

    if rows.is_empty() {
        rows.extend(region_rows);
    } else {
        rows.extend(grouped_first(region_rows));
    }

    if rows.is_empty() {
        return None;
    }

    Some(PopupSpec {
        anchor: SpecRect { x: at.x, y: at.y, width: 0.0, height: 0.0 },
        confine: SpecRect { x: confine.x, y: confine.y, width: confine.width, height: confine.height },
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec { rows, ..MenuListSpec::default() }),
    })
}

pub fn region_context_popup_spec(facts: &RegionMenuFacts, at: RegionPoint, confine: PointRect) -> Option<PopupSpec> {
    let kind = RegionMenuKind::of_region(facts.region)?;
    let rows = region_context_rows(facts);

    if rows.is_empty() {
        return None;
    }

    Some(PopupSpec {
        anchor: SpecRect { x: at.x, y: at.y, width: 0.0, height: 0.0 },
        confine: SpecRect { x: confine.x, y: confine.y, width: confine.width, height: confine.height },
        placement: PopupPlacement::BelowAnchor,
        opened_seconds: 0.0,
        closes_on_leave: false,
        anchor_shows_text: false,
        content: PopupContent::MenuList(MenuListSpec {
            title: Some(kind.title().to_owned()),
            rows,
            ..MenuListSpec::default()
        }),
    })
}

fn area_rows(facts: &RegionMenuFacts) -> Vec<MenuRow> {
    if facts.global {
        return Vec::new();
    }

    let area = facts.area;
    let maximize_title = if facts.maximized { RESTORE_AREAS_TITLE } else { MAXIMIZE_AREA_TITLE };
    let mut rows = vec![
        operator_row(area, OperatorId::SCREEN_AREA_JOIN, None, MOVE_SPLIT_AREA_TITLE, Some(MOVE_SPLIT_AREA_ICON)),
        grouped(operator_row(area, OperatorId::SCREEN_SCREEN_FULL_AREA, None, maximize_title, None)),
    ];

    if !facts.file_browser && !facts.maximized {
        let focus = Some(ChoiceWord::UseHidePanels);

        rows.push(operator_row(area, OperatorId::SCREEN_SCREEN_FULL_AREA, focus, FOCUS_MODE_TITLE, None));
    }

    rows.push(operator_row(area, OperatorId::SCREEN_AREA_DUPLI, None, DUPLICATE_AREA_TITLE, None));
    rows.push(grouped(operator_row(
        area,
        OperatorId::SCREEN_AREA_CLOSE,
        None,
        CLOSE_AREA_TITLE,
        Some(CLOSE_AREA_ICON),
    )));

    rows
}

fn flip_row(facts: &RegionMenuFacts) -> MenuRow {
    let operation = PressedOperation::FlipRegion { region: facts.region };

    in_area_row(facts.area, operation, flip_title(facts.alignment), None)
}

fn toggle_row(area: i64, region: RegionType, title: &str, shown: bool) -> MenuRow {
    let row = in_area_row(area, PressedOperation::ToggleAreaRegion { region }, title, None);

    MenuRow { checked: Some(shown), ..row }
}

fn visible_tab_row(area: i64, tab: PropertiesTab, shown: bool) -> MenuRow {
    let row = in_area_row(area, PressedOperation::ToggleVisibleTab { tab }, tab.title(), None);

    MenuRow { checked: Some(shown), ..row }
}

fn operator_row(area: i64, operator: OperatorId, word: Option<ChoiceWord>, title: &str, icon: Option<&str>) -> MenuRow {
    let choice = word.map(OperatorChoice::of_word).unwrap_or_default();

    in_area_row(area, PressedOperation::Operator { operator, choice }, title, icon)
}

fn in_area_row(area: i64, operation: PressedOperation, title: &str, icon: Option<&str>) -> MenuRow {
    MenuRow {
        key: operation.control_id(),
        label: title.to_owned(),
        icon: icon.map(str::to_owned),
        operation: Some(ChoiceMenuOperation::Session(PressedOperation::InArea {
            area,
            operation: Box::new(operation),
        })),
        ..MenuRow::default()
    }
}

fn grouped(row: MenuRow) -> MenuRow {
    MenuRow { starts_group: true, ..row }
}

fn grouped_first(mut rows: Vec<MenuRow>) -> Vec<MenuRow> {
    if let Some(first) = rows.first_mut() {
        first.starts_group = true;
    }

    rows
}
