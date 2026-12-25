use crate::data_browsers::file_browser_popover_kind::FileBrowserPopover;
use std::collections::HashMap;
use std::sync::LazyLock;

use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::header_strip::{EDGE_INSET_POINTS, HeaderShown, HeaderStrip};
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::layout::widget_identity::widget_id_of;
use crate::panels::header_bars::{
    BarField, BarOperation, BarValues, choice_menu_row, enabled_row, header_bar_rows, icon_keyed, operation_row,
    presented_row, property_row, tooltip_row,
};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::point_rect::PointRect;

use crate::data_browsers::browser_colours::{
    HOVER_HIGHLIGHT, active_outline, header_back, header_edge, row_text, row_text_highlight, selected_highlight,
    side_back, text_dimmed,
};
use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::file_browser_commands::{
    ASSET_LIBRARY_PATH, DIRECTORY_PATH, DISPLAY_MODE_PATH, SEARCH_PATH, USE_FILTER_PATH, go_to_operator_id,
};
use crate::data_browsers::file_browser_geometry::{
    BAR_GAP_POINTS, BAR_MARGIN_POINTS, BAR_PADDING_POINTS, PATH_MINIMUM_POINTS, SEARCH_MINIMUM_POINTS,
    SEARCH_NATURAL_POINTS, bar_arrow_points, bar_button_points, bar_row_pitch_points, filter_group_points,
    navigation_group_points, path_bar_rows,
};
use crate::data_browsers::file_browser_snapshot::{
    BrowserDisplayMode, BrowserKind, BrowserPlaceSection, FileBrowserSnapshot,
};
use crate::data_browsers::region_painter::{ICON_SIDE_POINTS, RegionPainter};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::layout_leaf::LeafNeighbours;
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

pub const PLACE_ROW_POINTS: f32 = 20.0;
const PLACES_TOP_POINTS: f32 = 4.0;
const PLACE_PADDING_POINTS: f32 = 4.0;
const CATALOGUE_INDENT_POINTS: f32 = 12.0;
const ASSET_DETAILS_TIP: &str = "Asset Details";
const HIGHLIGHT_RADIUS_POINTS: f32 = 3.0;
const FILE_BROWSER_SPACE: &str = "file_browser";
const HEADER_REGION: &str = "header";
const FILE_BROWSER_SPACE_TYPE: &str = "FILE_BROWSER";
const REGION_TOGGLE: &str = "screen.region_toggle";

struct BarCursor {
    x: f32,
    y: f32,
    enabled: bool,
}

impl BarCursor {
    fn button_rect(&self, width: f32) -> PointRect {
        PointRect::new(self.x, self.y, width, bar_button_points())
    }
}

static DISPLAY_MODE_OPTIONS: LazyLock<Vec<ChoiceOption>> = LazyLock::new(|| {
    BrowserDisplayMode::ALL
        .into_iter()
        .map(|mode| ChoiceOption {
            identifier: mode.identifier().to_owned(),
            label: mode.title().to_owned(),
            icon: Some(mode.icon().to_owned()),
            tooltip: None,
            arrives: None,
        })
        .collect()
});

fn place_navigation(painter: &mut RegionPainter<'_>, cursor: &mut BarCursor, snapshot: &FileBrowserSnapshot) {
    let buttons = [
        (FileBrowserCommand::GoBack, "BACK", "Back", snapshot.can_go_back),
        (FileBrowserCommand::GoForward, "FORWARD", "Forward", snapshot.can_go_forward),
        (FileBrowserCommand::GoUp, "FILE_PARENT", "Parent Directory", snapshot.can_go_up),
        (FileBrowserCommand::Refresh, "FILE_REFRESH", "Refresh File List", true),
    ];
    let count = buttons.len();

    for (index, (command, icon, tooltip, available)) in buttons.into_iter().enumerate() {
        painter.place_row(
            &enabled_row(
                tooltip_row(tooltip, operation_row(PressedOperation::FileBrowser(command), "", Some(icon))),
                available && cursor.enabled,
            ),
            cursor.button_rect(bar_button_points()),
            LeafNeighbours::in_row(index, count),
        );
        cursor.x += bar_button_points();
    }

    cursor.x += BAR_GAP_POINTS;
    painter.place_row(
        &enabled_row(
            tooltip_row(
                "Create New Directory",
                operation_row(PressedOperation::FileBrowser(FileBrowserCommand::NewFolder), "", Some("NEWFOLDER")),
            ),
            cursor.enabled,
        ),
        cursor.button_rect(bar_button_points()),
        LeafNeighbours::default(),
    );
    cursor.x += bar_button_points() + BAR_GAP_POINTS;
}

fn place_popup_arrow(painter: &mut RegionPainter<'_>, cursor: &BarCursor, popup: FileBrowserPopover, tooltip: &str) {
    let operation = PressedOperation::FileBrowser(FileBrowserCommand::OpenPopup { popup });

    painter.place_row(
        &enabled_row(
            tooltip_row(tooltip, presented_row(RowLook::PLAIN.with_arrow(), operation_row(operation, "", None))),
            cursor.enabled,
        ),
        cursor.button_rect(bar_arrow_points()),
        LeafNeighbours { left: true, right: false, ..LeafNeighbours::default() },
    );
}

fn place_filter_group(
    painter: &mut RegionPainter<'_>,
    cursor: &mut BarCursor,
    snapshot: &FileBrowserSnapshot,
    search_width: f32,
) {
    painter.show_value(SEARCH_PATH, ShownValue::Text(snapshot.search.to_owned()));
    painter.place_row(
        &enabled_row(
            tooltip_row("Filter by name", property_row(SEARCH_PATH, "Search", PropertyControl::Text, Some("VIEWZOOM"))),
            cursor.enabled,
        ),
        cursor.button_rect(search_width),
        LeafNeighbours::default(),
    );
    cursor.x += search_width + BAR_GAP_POINTS;

    let display_mode = property_row(
        DISPLAY_MODE_PATH,
        "",
        PropertyControl::Choice { options: DISPLAY_MODE_OPTIONS.clone(), expanded: true },
        None,
    );
    let display_mode_width = DISPLAY_MODE_OPTIONS.len() as f32 * bar_button_points();

    painter.show_value(DISPLAY_MODE_PATH, ShownValue::Choice(snapshot.display_mode.identifier().to_owned()));
    painter.place_row(
        &enabled_row(tooltip_row("Display Mode", display_mode), cursor.enabled),
        cursor.button_rect(display_mode_width),
        LeafNeighbours { right: true, ..LeafNeighbours::default() },
    );
    cursor.x += display_mode_width;
    place_popup_arrow(painter, cursor, FileBrowserPopover::DisplaySettings, "Display Settings");
    cursor.x += bar_arrow_points() + BAR_GAP_POINTS;
    painter.show_value(USE_FILTER_PATH, ShownValue::Flag(snapshot.filters_files));
    painter.place_row(
        &enabled_row(
            tooltip_row(
                "Filter Files",
                property_row(
                    USE_FILTER_PATH,
                    "",
                    PropertyControl::Toggle,
                    Some(if snapshot.filters_files { "FILTER_FILLED" } else { "FILTER" }),
                ),
            ),
            cursor.enabled,
        ),
        cursor.button_rect(bar_button_points()),
        LeafNeighbours::in_row(0, 2),
    );
    cursor.x += bar_button_points();
    place_popup_arrow(painter, cursor, FileBrowserPopover::FilterSettings, "Filter Settings");
}

fn place_options_toggle(painter: &mut RegionPainter<'_>, cursor: BarCursor, title: &str, shown: bool) {
    let operation = PressedOperation::FileBrowser(FileBrowserCommand::ToggleAssetDetails);
    let row = operation_row(operation, "", Some("PREFERENCES"));
    let row = tooltip_row(title, row);
    let look = RowLook::PLAIN.pressed(shown);

    painter.place_row(
        &enabled_row(presented_row(look, row), cursor.enabled),
        cursor.button_rect(bar_button_points()),
        LeafNeighbours::default(),
    );
}

pub fn lay_out_path_bar(
    painter: &mut RegionPainter<'_>,
    bar: PointRect,
    snapshot: &FileBrowserSnapshot,
    scroll: &mut HeaderStrip,
    options_shown: bool,
) {
    let enabled = true;
    let options_room = if snapshot.select.is_some() { BAR_GAP_POINTS + bar_button_points() } else { 0.0 };
    let needed = navigation_group_points()
        + PATH_MINIMUM_POINTS
        + BAR_GAP_POINTS
        + filter_group_points(SEARCH_MINIMUM_POINTS)
        + options_room
        + 2.0 * BAR_MARGIN_POINTS;

    scroll.adopt_measured(needed, bar.width);

    let left = bar.x + BAR_MARGIN_POINTS - scroll.offset_points();
    let right = bar.max_x() - BAR_MARGIN_POINTS + scroll.hidden_points() - scroll.offset_points();
    let first_y = bar.y + BAR_PADDING_POINTS + 0.5 * (bar_row_pitch_points() - bar_button_points());
    let one_row = path_bar_rows(bar.width) == 1;
    let filter_width = filter_group_points(SEARCH_NATURAL_POINTS) + options_room;
    let path_right = if one_row { right - filter_width - BAR_GAP_POINTS } else { right };
    let mut cursor = BarCursor { x: left, y: first_y, enabled };

    painter.push_flat_box(bar, header_back());
    painter.push_horizontal_line(bar.x, bar.max_x(), bar.max_y() - 0.5, header_edge());
    painter.push_clip(bar);
    place_navigation(painter, &mut cursor, snapshot);

    let path_width = (path_right - cursor.x).max(PATH_MINIMUM_POINTS);

    painter.show_value(DIRECTORY_PATH, ShownValue::Text(snapshot.directory.to_owned()));
    painter.place_row(
        &enabled_row(
            tooltip_row("Directory", property_row(DIRECTORY_PATH, "Directory", PropertyControl::Text, None)),
            enabled,
        ),
        cursor.button_rect(path_width),
        LeafNeighbours::default(),
    );

    let search_width = if one_row {
        cursor.x += path_width + BAR_GAP_POINTS;
        SEARCH_NATURAL_POINTS
    } else {
        cursor = BarCursor { x: left, y: first_y + bar_row_pitch_points(), enabled };
        (right - left - filter_group_points(0.0) - options_room).max(SEARCH_MINIMUM_POINTS)
    };

    place_filter_group(painter, &mut cursor, snapshot, search_width);
    if snapshot.select.is_some() {
        cursor.x += bar_arrow_points() + BAR_GAP_POINTS;
        place_options_toggle(painter, cursor, "Operator Properties", options_shown);
    }

    painter.pop_clip();
}

fn browse_mode(kind: BrowserKind) -> &'static str {
    match kind {
        BrowserKind::Files => "FILES",
        BrowserKind::Assets => "ASSETS",
    }
}

fn editor_icon(kind: BrowserKind) -> &'static str {
    match kind {
        BrowserKind::Files => "FILEBROWSER",
        BrowserKind::Assets => "ASSET_MANAGER",
    }
}

fn header_read(snapshot: &FileBrowserSnapshot, shows_menus: bool) -> HashMap<String, ShownValue> {
    let pairs = [
        ("SpaceFileBrowser.active_operator", ShownValue::Flag(snapshot.select.is_some())),
        ("context.space_data", ShownValue::Flag(true)),
        ("Space.type", ShownValue::Choice(FILE_BROWSER_SPACE_TYPE.to_owned())),
        ("SpaceFileBrowser.browse_mode", ShownValue::Choice(browse_mode(snapshot.kind).to_owned())),
        ("Area.show_menus", ShownValue::Flag(shows_menus)),
        ("Screen.show_statusbar", ShownValue::Flag(true)),
        ("FileSelectParams.asset_library_reference", ShownValue::Choice(snapshot.library.to_uppercase())),
    ];

    pairs.into_iter().map(|(path, shown)| (path.to_owned(), shown)).collect()
}

fn header_fields(snapshot: &FileBrowserSnapshot) -> HashMap<String, BarField> {
    let display = BarField {
        label: Some(String::new()),
        icon: Some(snapshot.display_mode.icon().to_owned()),
        options: Some(DISPLAY_MODE_OPTIONS.clone()),
        tooltip: Some("Display Mode".to_owned()),
        enabled: snapshot.unavailable_note.is_none(),
        ..BarField::bound(DISPLAY_MODE_PATH)
    };
    let search = BarField {
        label: Some("Search".to_owned()),
        tooltip: Some("Filter by name".to_owned()),
        control: Some(PropertyControl::Text),
        enabled: snapshot.unavailable_note.is_none(),
        ..BarField::bound(SEARCH_PATH)
    };

    HashMap::from([
        ("FileSelectParams.display_type".to_owned(), display),
        ("FileSelectParams.filter_search".to_owned(), search),
    ])
}

fn header_operations(snapshot: &FileBrowserSnapshot, options_shown: bool) -> HashMap<String, BarOperation> {
    let available = snapshot.unavailable_note.is_none();
    let filter = BarOperation::Pressed {
        operation: PressedOperation::FileBrowser(FileBrowserCommand::OpenPopup {
            popup: FileBrowserPopover::FilterSettings,
        }),
        icon: Some("FILTER".to_owned()),
        tooltip: "Filter Settings".to_owned(),
        look: Some(RowLook::PLAIN.menu()),
        label: None,
        enabled: available,
    };
    let details = BarOperation::Pressed {
        operation: PressedOperation::FileBrowser(FileBrowserCommand::ToggleAssetDetails),
        icon: Some("PREFERENCES".to_owned()),
        tooltip: ASSET_DETAILS_TIP.to_owned(),
        look: Some(RowLook::PLAIN.pressed(options_shown)),
        label: None,
        enabled: available,
    };

    HashMap::from([
        ("popover.ASSETBROWSER_PT_filter".to_owned(), filter),
        (icon_keyed(REGION_TOGGLE, "PREFERENCES"), details),
    ])
}

fn area_header_rows(snapshot: &FileBrowserSnapshot, shows_menus: bool, options_shown: bool) -> Vec<PanelRow> {
    let read = header_read(snapshot, shows_menus);
    let fields = header_fields(snapshot);
    let operations = header_operations(snapshot, options_shown);
    let states = PanelStateContext::default();
    let data_blocks = HashMap::new();
    let values = BarValues {
        editor_icon: editor_icon(snapshot.kind),
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    header_bar_rows(FILE_BROWSER_SPACE, HEADER_REGION, &values)
}

fn area_header_shown(snapshot: &FileBrowserSnapshot) -> HashMap<String, ShownValue> {
    HashMap::from([
        (SEARCH_PATH.to_owned(), ShownValue::Text(snapshot.search.to_owned())),
        (DISPLAY_MODE_PATH.to_owned(), ShownValue::Choice(snapshot.display_mode.identifier().to_owned())),
    ])
}

pub fn lay_out_area_header(
    painter: &mut RegionPainter<'_>,
    header: PointRect,
    (snapshot, shows_menus, options_shown): (&FileBrowserSnapshot, bool, bool),
    strip: &mut HeaderStrip,
    kept: &mut KeptHeader,
) {
    kept.hold_rows(
        area_header_rows(snapshot, shows_menus, options_shown),
        area_header_shown(snapshot),
        painter.theme,
        painter.atlas,
    );

    let hovered = kept.show_states(painter.states);
    let shown = HeaderShown {
        scrolled_points: strip.offset_points(),
        hovered: hovered.as_deref(),
        space: SpaceKind::FileBrowser,
    };
    let laid = lay_out_kept_header(header, kept, shown, painter.theme, painter.atlas);

    strip.adopt_laid(&laid);
    strip.adopt_measured(laid.content_width_points + 2.0 * EDGE_INSET_POINTS, header.width);
    painter.draw.items.extend(laid.draw.items);
    painter.hits.targets.extend(laid.targets);
}

fn section_is_headed(section: &BrowserPlaceSection) -> bool {
    !section.title.is_empty() || section.adds_bookmark
}

pub fn places_rows(snapshot: &FileBrowserSnapshot) -> usize {
    let chooser_rows = usize::from(snapshot.kind == BrowserKind::Assets);
    let section_rows: usize =
        snapshot.places.iter().map(|section| usize::from(section_is_headed(section)) + section.places.len()).sum();

    chooser_rows + section_rows
}

pub fn places_content_height(snapshot: &FileBrowserSnapshot) -> f32 {
    2.0 * PLACES_TOP_POINTS + places_rows(snapshot) as f32 * PLACE_ROW_POINTS
}

fn library_options(snapshot: &FileBrowserSnapshot) -> Vec<ChoiceOption> {
    snapshot
        .libraries
        .iter()
        .map(|library| ChoiceOption {
            identifier: library.identifier.clone(),
            label: library.title.clone(),
            icon: None,
            tooltip: None,
            arrives: library.arrives.clone(),
        })
        .collect()
}

fn lay_out_library_chooser(painter: &mut RegionPainter<'_>, area: PointRect, snapshot: &FileBrowserSnapshot, y: f32) {
    let options = library_options(snapshot);
    let unit = painter.unit();
    let row_width = (area.width - 2.0 * PLACE_PADDING_POINTS).max(0.0);
    let refreshes = !snapshot.library_is_editable;
    let chooser_width = if refreshes { (row_width - unit).max(0.0) } else { row_width };

    painter.show_value(ASSET_LIBRARY_PATH, ShownValue::Choice(snapshot.library.to_owned()));
    painter.place_row(
        &enabled_row(
            tooltip_row("Asset Library", choice_menu_row(ASSET_LIBRARY_PATH, "", options.to_vec(), None)),
            true,
        ),
        PointRect::new(area.x + PLACE_PADDING_POINTS, y, chooser_width, PLACE_ROW_POINTS),
        LeafNeighbours::default(),
    );

    if refreshes {
        painter.place_row(
            &enabled_row(
                tooltip_row(
                    "Refresh Asset Library",
                    operation_row(PressedOperation::FileBrowser(FileBrowserCommand::Refresh), "", Some("FILE_REFRESH")),
                ),
                true,
            ),
            PointRect::new(area.x + PLACE_PADDING_POINTS + chooser_width, y, unit, PLACE_ROW_POINTS),
            LeafNeighbours { left: true, right: false, ..LeafNeighbours::default() },
        );
    }
}

pub fn lay_out_places(
    painter: &mut RegionPainter<'_>,
    area: PointRect,
    snapshot: &FileBrowserSnapshot,
    scroll_points: f32,
) {
    let unit = painter.unit();
    let row_width = (area.width - 2.0 * PLACE_PADDING_POINTS).max(0.0);
    let mut y = area.y + PLACES_TOP_POINTS - scroll_points;

    painter.push_flat_box(area, side_back());
    painter.push_vertical_line(area.max_x() - 0.5, area.y, area.max_y(), header_edge());
    painter.push_clip(area);
    if snapshot.kind == BrowserKind::Assets {
        lay_out_library_chooser(painter, area, snapshot, y);
        y += PLACE_ROW_POINTS;
    }

    for section in &snapshot.places {
        if section_is_headed(section) {
            let title_rect = PointRect::new(area.x + 2.0 * PLACE_PADDING_POINTS, y, row_width - unit, PLACE_ROW_POINTS);

            painter.push_text(&section.title, title_rect, TextAlignment::Left, text_dimmed());
            if section.adds_bookmark {
                painter.place_row(
                    &enabled_row(
                        tooltip_row(
                            "Add Bookmark",
                            operation_row(
                                PressedOperation::FileBrowser(FileBrowserCommand::AddBookmark),
                                "",
                                Some("ADD"),
                            ),
                        ),
                        snapshot.kind == BrowserKind::Files,
                    ),
                    PointRect::new(area.x + PLACE_PADDING_POINTS + row_width - unit, y, unit, unit),
                    LeafNeighbours::default(),
                );
            }

            y += PLACE_ROW_POINTS;
        }

        for place in &section.places {
            let indent = place.depth as f32 * CATALOGUE_INDENT_POINTS;
            let rect = PointRect::new(
                area.x + PLACE_PADDING_POINTS + indent,
                y,
                (row_width - indent).max(0.0),
                PLACE_ROW_POINTS,
            );
            let control_id = go_to_operator_id(&place.path);
            let widget = widget_id_of(&control_id);
            let colour = match (place.enabled, place.current) {
                (false, _) => text_dimmed(),
                (true, true) => row_text_highlight(),
                (true, false) => row_text(),
            };
            let icon_rect = PointRect::new(
                rect.x + PLACE_PADDING_POINTS,
                rect.y + 0.5 * (rect.height - ICON_SIDE_POINTS),
                ICON_SIDE_POINTS,
                ICON_SIDE_POINTS,
            );
            let text_left = icon_rect.max_x() + PLACE_PADDING_POINTS;

            if place.current {
                painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, selected_highlight(), active_outline());
            } else if painter.is_hovered(widget) {
                painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, HOVER_HIGHLIGHT, HOVER_HIGHLIGHT);
            }

            painter.push_icon(icon_rect, &place.icon, colour);
            painter.push_text(
                &place.title,
                PointRect::new(text_left, rect.y, (rect.max_x() - text_left).max(0.0), rect.height),
                TextAlignment::Left,
                colour,
            );
            painter.push_hit(HitTarget {
                rect,
                widget,
                kind: WidgetKind::Button,
                tooltip: Some(place.path.clone()),
                action: HitAction::RunOperator {
                    operation: crate::hit_path::pressed_operation::PressedOperation::FileBrowser(
                        FileBrowserCommand::GoTo { path: place.path.clone() },
                    ),
                },
                control_id,
                enabled: place.enabled,
                ..HitTarget::default()
            });

            if section.adds_bookmark {
                painter.place_row(
                    &enabled_row(
                        tooltip_row(
                            "Delete Bookmark",
                            operation_row(
                                PressedOperation::FileBrowser(FileBrowserCommand::RemoveBookmark {
                                    path: place.path.clone(),
                                }),
                                "",
                                Some("REMOVE"),
                            ),
                        ),
                        snapshot.kind == BrowserKind::Files,
                    ),
                    PointRect::new(rect.max_x() - unit - PLACE_PADDING_POINTS, rect.y, unit, unit),
                    LeafNeighbours::default(),
                );
            }

            y += PLACE_ROW_POINTS;
        }
    }

    painter.pop_clip();
}

#[cfg(test)]
#[path = "file_browser_header_tests.rs"]
mod file_browser_header_tests;
