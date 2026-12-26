use crate::hit_path::hit_list::{HitAction, HitTarget, WidgetKind};
use crate::layout::icon_classes::{IDLE_ICON_ALPHA, folder_icon_colour, typed_icon_colour};
use crate::layout::widget_identity::widget_id_of;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_theme::interface_scale::reference_scale_roots;
use melyth_interface_draw::draw_list::{DrawItem, PictureMark};
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::data_browsers::browser_colours::{
    BOX_SELECT_FILL, BOX_SELECT_OUTLINE, FILE_TYPE_MARK, HOVER_HIGHLIGHT, active_outline, header_edge, panel_back,
    panel_outline, text_dimmed, with_alpha,
};
use crate::data_browsers::file_browser_colours::{
    hovered_selected_highlight, region_back, row_alternate, row_text, row_text_highlight, selected_highlight,
    table_top_row_colour,
};
use crate::data_browsers::file_browser_commands::FileBrowserCommand;
use crate::data_browsers::file_browser_commands::{RENAME_PATH, sort_column_operator_id};
use crate::data_browsers::file_browser_geometry::{
    COMPACT_WIDTH_POINTS, DATE_COLUMN_POINTS, DATE_SHOWN_WIDTH_POINTS, EntryGrid, LIST_PADDING_POINTS,
    SIZE_COLUMN_POINTS, SIZE_SHOWN_WIDTH_POINTS, TileMetrics,
};
use crate::data_browsers::file_browser_snapshot::{
    BrowserDisplayMode, BrowserEntry, BrowserPrompt, BrowserSortColumn, FileBrowserSnapshot,
};
use crate::data_browsers::region_painter::{ICON_SIDE_POINTS, RegionPainter};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor::image_forms::recorded_tooltip;
use crate::layout::layout_colours::alert_fill;
use crate::layout::layout_leaf::LeafNeighbours;
use melyth_action_values::sequencer::strip::effect::TextAlignment;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

const ENTRY_NAME_PATH: &str = "FileSelectEntry.name";
const HIGHLIGHT_RADIUS_POINTS: f32 = 3.0;
const ICON_GAP_POINTS: f32 = 4.0;
const TILE_PADDING_UNITS: f32 = 0.1;
const NAME_EDGE_LINES: f32 = 1.0;
const PICTURE_TINT: Rgba = Rgba::new(1.0, 1.0, 1.0, 1.0);
const PROMPT_WIDTH_UNITS: f32 = 28.0;
const PROMPT_SPACING_POINTS: f32 = 8.0;
const FOLDER_LARGE_ICON: &str = "FILE_FOLDER_LARGE";
const FILE_LARGE_ICON: &str = "FILE_LARGE";
const PLAIN_FOLDER_ICON: &str = "FILE_FOLDER";
const PLAIN_FILE_ICON: &str = "FILE";
const HIDDEN_ALPHA: f32 = 0.3;
const SPECIAL_FOLDER_SECTIONS: [&str; 2] = ["Volumes", "System"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct DetailColumns {
    name_right: f32,
    date: Option<PointRect>,
    size: Option<PointRect>,
}

pub fn entry_control_id(index: usize) -> String {
    format!("file.entry:{index}")
}

fn detail_columns(area: PointRect, snapshot: &FileBrowserSnapshot, top: f32, height: f32) -> DetailColumns {
    let right = area.max_x() - LIST_PADDING_POINTS;
    let size = (snapshot.shows_size && area.width >= SIZE_SHOWN_WIDTH_POINTS)
        .then(|| PointRect::new(right - SIZE_COLUMN_POINTS, top, SIZE_COLUMN_POINTS, height));
    let date_right = size.map_or(right, |size| size.x - LIST_PADDING_POINTS);
    let date = (snapshot.shows_date && area.width >= DATE_SHOWN_WIDTH_POINTS)
        .then(|| PointRect::new(date_right - DATE_COLUMN_POINTS, top, DATE_COLUMN_POINTS, height));
    let name_right = date.map_or(date_right, |date| date.x - LIST_PADDING_POINTS);

    DetailColumns { name_right, date, size }
}

fn place_column_head(
    painter: &mut RegionPainter<'_>,
    title: &str,
    sort: BrowserSortColumn,
    rect: PointRect,
    alignment: TextAlignment,
    snapshot: &FileBrowserSnapshot,
) {
    let control_id = sort_column_operator_id(sort);
    let sorted_here = snapshot.sort == sort;
    let colour = if painter.is_hovered(widget_id_of(&control_id)) { row_text_highlight() } else { text_dimmed() };
    let text_rect = if sorted_here {
        PointRect::new(rect.x, rect.y, (rect.width - ICON_SIDE_POINTS).max(0.0), rect.height)
    } else {
        rect
    };

    painter.push_text(title, text_rect, alignment, colour);
    if sorted_here {
        let icon = if snapshot.reversed { "SORT_DESC" } else { "SORT_ASC" };
        let icon_rect = PointRect::new(
            rect.max_x() - ICON_SIDE_POINTS,
            rect.y + 0.5 * (rect.height - ICON_SIDE_POINTS),
            ICON_SIDE_POINTS,
            ICON_SIDE_POINTS,
        );

        painter.push_icon(icon_rect, icon, colour);
    }

    painter.push_hit(HitTarget {
        rect,
        widget: widget_id_of(&control_id),
        kind: WidgetKind::Button,
        tooltip: Some("Sort from Column".to_owned()),
        action: HitAction::RunOperator {
            operation: crate::hit_path::pressed_operation::PressedOperation::FileBrowser(
                FileBrowserCommand::SortByColumn(sort),
            ),
        },
        control_id,
        enabled: true,
        ..HitTarget::default()
    });
}

pub fn lay_out_column_heads(painter: &mut RegionPainter<'_>, heads: PointRect, snapshot: &FileBrowserSnapshot) {
    let columns = detail_columns(heads, snapshot, heads.y, heads.height);
    let name_rect = PointRect::new(
        heads.x + LIST_PADDING_POINTS,
        heads.y,
        (columns.name_right - heads.x - LIST_PADDING_POINTS).max(0.0),
        heads.height,
    );
    let date_title = if heads.width < COMPACT_WIDTH_POINTS { "Date" } else { "Date Modified" };

    painter.push_flat_box(heads, table_top_row_colour());
    painter.push_horizontal_line(heads.x, heads.max_x(), heads.max_y() - 0.5, header_edge());
    place_column_head(painter, "Name", BrowserSortColumn::Name, name_rect, TextAlignment::Left, snapshot);
    if let Some(date) = columns.date {
        place_column_head(painter, date_title, BrowserSortColumn::Modified, date, TextAlignment::Left, snapshot);
    }
    if let Some(size) = columns.size {
        place_column_head(painter, "Size", BrowserSortColumn::Size, size, TextAlignment::Right, snapshot);
    }
}

fn entry_background(
    painter: &mut RegionPainter<'_>,
    rect: PointRect,
    entry: &BrowserEntry,
    hovered: bool,
    active: bool,
) {
    if entry.selected {
        let fill = if hovered { hovered_selected_highlight() } else { selected_highlight() };
        let outline = if active { active_outline() } else { fill };

        painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, fill, outline);
    } else if hovered {
        painter.push_rounded_fill(rect, HIGHLIGHT_RADIUS_POINTS, HOVER_HIGHLIGHT, HOVER_HIGHLIGHT);
    }
}

fn tile_padding_points(unit: f32) -> f32 {
    TILE_PADDING_UNITS * unit
}

fn list_image_side(rect: PointRect, unit: f32) -> f32 {
    if rect.height > unit { rect.height - 2.0 * tile_padding_points(unit) } else { ICON_SIDE_POINTS }
}

fn list_icon_rect(rect: PointRect, unit: f32) -> PointRect {
    let side = list_image_side(rect, unit);

    PointRect::new(rect.x + tile_padding_points(unit), rect.y + 0.5 * (rect.height - side), side, side)
}

fn list_name_rect(rect: PointRect, columns: Option<DetailColumns>, unit: f32) -> PointRect {
    let icon = list_icon_rect(rect, unit);
    let edge_points = NAME_EDGE_LINES * f32::from(reference_scale_roots().pixel_size_lines);
    let name_left = icon.max_x() + tile_padding_points(unit) + edge_points;
    let name_right = columns.map_or(rect.max_x() - ICON_GAP_POINTS, |columns| columns.name_right);

    PointRect::new(name_left, rect.y, (name_right - name_left).max(0.0), rect.height)
}

fn thumbnail_label_rect(rect: PointRect, side: f32, tile: TileMetrics) -> PointRect {
    PointRect::new(
        rect.x + ICON_GAP_POINTS,
        rect.y + tile.padding_points + side,
        (rect.width - 2.0 * ICON_GAP_POINTS).max(0.0),
        tile.label_points,
    )
}

fn place_list_entry(
    painter: &mut RegionPainter<'_>,
    rect: PointRect,
    entry: &BrowserEntry,
    columns: Option<DetailColumns>,
    renamed: bool,
) {
    let colour = if entry.selected { row_text_highlight() } else { row_text() };
    let unit = painter.unit();
    let icon_rect = list_icon_rect(rect, unit);

    match entry.thumbnail.filter(|_| rect.height > unit) {
        Some(picture) => painter.draw.push(DrawItem::Picture(PictureMark {
            rect: icon_rect,
            picture,
            tint: dimmed_if_hidden(PICTURE_TINT, entry),
        })),
        None => {
            let tint = typed_icon_colour(&entry.icon)
                .map_or(colour, |typed| if entry.selected { typed } else { with_alpha(typed, IDLE_ICON_ALPHA) });

            painter.push_icon(icon_rect, &entry.icon, dimmed_if_hidden(tint, entry));
        }
    }
    if !renamed {
        painter.push_text(&entry.name, list_name_rect(rect, columns, unit), TextAlignment::Left, colour);
    }

    let Some(columns) = columns else { return };

    if let Some(date) = columns.date {
        painter.push_text(
            &entry.date_text,
            PointRect::new(date.x, rect.y, date.width, rect.height),
            TextAlignment::Left,
            text_dimmed(),
        );
    }
    if let Some(size) = columns.size {
        painter.push_text(
            &entry.size_text,
            PointRect::new(size.x, rect.y, size.width, rect.height),
            TextAlignment::Right,
            text_dimmed(),
        );
    }
}

fn special_folder_icon<'snapshot>(
    snapshot: &'snapshot FileBrowserSnapshot,
    entry: &BrowserEntry,
) -> Option<&'snapshot str> {
    let path = entry.path.trim_end_matches('/');

    snapshot
        .places
        .iter()
        .filter(|section| SPECIAL_FOLDER_SECTIONS.contains(&section.title.as_str()))
        .flat_map(|section| section.places.iter())
        .find(|place| place.path.trim_end_matches('/') == path)
        .map(|place| place.icon.as_str())
        .filter(|icon| *icon != PLAIN_FOLDER_ICON)
}

fn file_type_mark<'entry>(snapshot: &'entry FileBrowserSnapshot, entry: &'entry BrowserEntry) -> Option<&'entry str> {
    if entry.is_directory {
        return special_folder_icon(snapshot, entry);
    }

    (entry.icon != PLAIN_FILE_ICON).then_some(entry.icon.as_str())
}

fn dimmed_if_hidden(colour: Rgba, entry: &BrowserEntry) -> Rgba {
    if entry.is_hidden { with_alpha(colour, HIDDEN_ALPHA) } else { colour }
}

fn centred_square(image_rect: PointRect, side: f32, drop_points: f32) -> PointRect {
    PointRect::new(
        image_rect.x + 0.5 * (image_rect.width - side),
        image_rect.y + 0.5 * (image_rect.height - side) + drop_points,
        side,
        side,
    )
}

fn place_large_file_image(
    painter: &mut RegionPainter<'_>,
    image_rect: PointRect,
    entry: &BrowserEntry,
    mark: Option<&str>,
) {
    let side = image_rect.width;
    let (large_icon, tint, large_drop, mark_scale, mark_drop) = if entry.is_directory {
        (FOLDER_LARGE_ICON, folder_icon_colour(), 0.02, 0.375, 0.035)
    } else {
        (FILE_LARGE_ICON, row_text(), 0.0, 0.5, 0.135)
    };

    painter.push_icon(centred_square(image_rect, side, large_drop * side), large_icon, dimmed_if_hidden(tint, entry));

    if let Some(mark) = mark {
        painter.push_icon(centred_square(image_rect, mark_scale * side, mark_drop * side), mark, FILE_TYPE_MARK);
    }
}

fn place_thumbnail_entry(
    painter: &mut RegionPainter<'_>,
    rect: PointRect,
    entry: &BrowserEntry,
    snapshot: &FileBrowserSnapshot,
    side: f32,
    tile: TileMetrics,
    renamed: bool,
) {
    let colour = if entry.selected { row_text_highlight() } else { row_text() };
    let image_rect = PointRect::new(rect.x + 0.5 * (rect.width - side), rect.y + tile.padding_points, side, side);
    let label_rect = thumbnail_label_rect(rect, side, tile);

    match entry.thumbnail {
        Some(picture) => painter.draw.push(DrawItem::Picture(PictureMark {
            rect: image_rect,
            picture,
            tint: dimmed_if_hidden(PICTURE_TINT, entry),
        })),
        None => place_large_file_image(painter, image_rect, entry, file_type_mark(snapshot, entry)),
    }

    if !renamed {
        painter.push_text(&entry.name, label_rect, TextAlignment::Center, colour);
    }
}

pub fn lay_out_entries(
    painter: &mut RegionPainter<'_>,
    grid: &EntryGrid,
    snapshot: &FileBrowserSnapshot,
    selection_box: Option<PointRect>,
) {
    let area = grid.area;
    let columns =
        (grid.mode == BrowserDisplayMode::VerticalList).then(|| detail_columns(area, snapshot, area.y, area.height));

    painter.push_flat_box(area, region_back());
    painter.push_clip(area);
    for index in grid.visible_entries(snapshot.entries.len()) {
        let Some(entry) = snapshot.entries.get(index) else { continue };

        let rect = grid.entry_rect(index);
        let control_id = entry_control_id(index);
        let widget = widget_id_of(&control_id);

        if grid.mode == BrowserDisplayMode::VerticalList && index % 2 == 1 {
            painter.push_flat_box(rect, row_alternate());
        }

        let renamed = snapshot.renaming == Some(index);
        let shown_columns = if grid.mode == BrowserDisplayMode::VerticalList { columns } else { None };

        entry_background(painter, rect, entry, painter.is_hovered(widget), snapshot.active == Some(index));
        match grid.mode {
            BrowserDisplayMode::Thumbnails => {
                place_thumbnail_entry(painter, rect, entry, snapshot, grid.thumbnail_points, grid.tile, renamed)
            }
            BrowserDisplayMode::VerticalList | BrowserDisplayMode::HorizontalList => {
                place_list_entry(painter, rect, entry, shown_columns, renamed)
            }
        }

        painter.push_hit(HitTarget {
            rect,
            widget,
            kind: WidgetKind::Button,
            tooltip: Some(entry.tooltip.clone()),
            action: HitAction::Scroll,
            control_id,
            enabled: true,
            ..HitTarget::default()
        });

        if renamed {
            let field_rect = match grid.mode {
                BrowserDisplayMode::Thumbnails => thumbnail_label_rect(rect, grid.thumbnail_points, grid.tile),
                _ => list_name_rect(rect, shown_columns, painter.unit()),
            };

            painter.show_value(RENAME_PATH, ShownValue::Text(entry.name.clone()));

            let entry_name_label = recorded_tooltip(ENTRY_NAME_PATH).unwrap_or_default();

            painter.place_row(
                &cell_row(
                    CellWidget::field(RENAME_PATH, &entry_name_label, PropertyControl::Text),
                    &CellShown::described(&entry_name_label),
                ),
                field_rect,
                LeafNeighbours::default(),
            );
        }
    }

    if let Some(warning) = &snapshot.warning {
        let warning_rect = PointRect::new(
            area.x + LIST_PADDING_POINTS,
            area.y + LIST_PADDING_POINTS,
            (area.width - 2.0 * LIST_PADDING_POINTS).max(0.0),
            ICON_SIDE_POINTS,
        );

        painter.push_text(warning, warning_rect, TextAlignment::Left, alert_fill());
    }

    let note = snapshot
        .unavailable_note
        .as_deref()
        .or_else(|| snapshot.entries.is_empty().then_some(snapshot.empty_note.as_str()));

    if let Some(note) = note {
        painter.push_text(note, area, TextAlignment::Center, text_dimmed());
    }
    if let Some(selection_box) = selection_box {
        painter.push_rounded_fill(selection_box, 0.0, BOX_SELECT_FILL, BOX_SELECT_OUTLINE);
    }
    if let Some(prompt) = &snapshot.prompt {
        place_prompt(painter, area, prompt);
    }

    painter.pop_clip();
}

pub fn prompt_rect(area: PointRect, unit: f32) -> PointRect {
    let width = (PROMPT_WIDTH_UNITS * unit).min(area.width);
    let height = 3.0 * unit + 4.0 * PROMPT_SPACING_POINTS;

    PointRect::new(
        (area.x + 0.5 * (area.width - width)).floor(),
        (area.y + 0.5 * (area.height - height)).floor(),
        width,
        height,
    )
}

fn place_prompt(painter: &mut RegionPainter<'_>, area: PointRect, prompt: &BrowserPrompt) {
    let unit = painter.unit();
    let panel = prompt_rect(area, unit);
    let inner_left = panel.x + PROMPT_SPACING_POINTS;
    let inner_width = (panel.width - 2.0 * PROMPT_SPACING_POINTS).max(0.0);
    let row = |index: f32| {
        PointRect::new(
            inner_left,
            panel.y + PROMPT_SPACING_POINTS + index * (unit + PROMPT_SPACING_POINTS),
            inner_width,
            unit,
        )
    };
    let (title, message, buttons): (&str, &str, Vec<(FileBrowserCommand, &str)>) = match prompt {
        BrowserPrompt::CreateDirectory { path } => (
            "Create new directory?",
            path.as_str(),
            vec![
                (FileBrowserCommand::DismissPrompt, "Cancel"),
                (FileBrowserCommand::CreateDirectory, "Create New Directory"),
            ],
        ),
        BrowserPrompt::Problem { message } => {
            ("Could not finish", message.as_str(), vec![(FileBrowserCommand::DismissPrompt, "OK")])
        }
    };
    let button_row = row(2.0);
    let button_width = (button_row.width - PROMPT_SPACING_POINTS * (buttons.len() as f32 - 1.0)) / buttons.len() as f32;

    painter.push_rounded_fill(panel, HIGHLIGHT_RADIUS_POINTS, panel_back(), panel_outline());
    painter.push_text(title, row(0.0), TextAlignment::Left, row_text_highlight());
    painter.push_text(message, row(1.0), TextAlignment::Left, row_text());

    for (position, (command, label)) in buttons.into_iter().enumerate() {
        let rect = PointRect::new(
            button_row.x + position as f32 * (button_width + PROMPT_SPACING_POINTS),
            button_row.y,
            button_width,
            button_row.height,
        );

        painter.place_row(
            &cell_row(CellWidget::pressed(PressedOperation::FileBrowser(command), label, None), &CellShown::PLAIN),
            rect,
            LeafNeighbours::default(),
        );
    }
}
