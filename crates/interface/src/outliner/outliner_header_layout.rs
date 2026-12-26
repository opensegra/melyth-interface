use std::collections::HashMap;

use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::space_colours::SpaceKind;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::PointRect;

use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{TextEditing, WidgetKind, WidgetStates};
use crate::hit_path::pressed_operation::PressedOperation;
use crate::layout::default_theme::default_theme;
use crate::layout::header_side::HeaderSide;
use crate::layout::header_strip::HeaderShown;
use crate::layout::kept_header::{KeptHeader, lay_out_kept_header};
use crate::layout::region_view::RegionView;
use crate::layout::widget_identity::widget_id_of;
use crate::outliner::outliner_colours::{
    BUTTON_HOVER, POPOVER_OUTLINE, button_inner, field_outline, popover_back, text, text_dimmed, text_highlight,
};
use crate::outliner::outliner_filter_entries::display_mode_identifier;
use crate::outliner::outliner_geometry::{
    HeaderControl, ROW_HEIGHT_POINTS, TEXT_GAP_POINTS, UNIT_POINTS, header_bar_rect, icon_rect_at, popover_entry_top,
};
use crate::outliner::outliner_painter::OutlinerPainter;
use crate::outliner::outliner_snapshot::{
    FilterEntryControl, OVERRIDE_FORM_PROPERTIES, OutlinerSnapshot, override_form_choices,
};
use crate::panels::header_bars::{BarField, BarOperation, BarValues, header_bar_rows};
use crate::panels::panel_row::PanelRow;
use crate::panels::panel_state_context::PanelStateContext;
use crate::panels::row_look::RowLook;

const BUTTON_RADIUS_POINTS: f32 = 4.0;
pub const FILTER_ENTRY_PREFIX: &str = "filter.";
const OUTLINER_SPACE: &str = "outliner";
const HEADER_REGION: &str = "header";
const FIELD_TEXT_PAD_UNITS: f32 = 1.75;
const SEARCH_WIDTH_SAMPLE: &str = "non-empty text";
const EDITOR_TYPE_ICON: &str = "OUTLINER";
const SEARCH_ICON: &str = "VIEWZOOM";
const FILTER_ICON: &str = "FILTER";
const FILTER_ON_ICON: &str = "FILTER_FILLED";
const BLANK_ICON: &str = "BLANK1";
const NEW_COLLECTION_ICON: &str = "COLLECTION_NEW";
const DISPLAY_MODE_PATH: &str = "SpaceOutliner.display_mode";
const MENU_DISPLAY_MODE_PATH: &str = "Space.display_mode";
const SHOW_MENUS_PATH: &str = "Area.show_menus";
const OVERRIDE_FORM_PATH: &str = "SpaceOutliner.lib_override_view_mode";
const FILTER_TEXT_PATH: &str = "SpaceOutliner.filter_text";
const TYPE_FILTER_PATH: &str = "SpaceOutliner.use_filter_id_type";
const TYPE_KIND_PATH: &str = "SpaceOutliner.filter_id_type";
const ACTIVE_KEYING_SET_PATH: &str = "KeyingSets.active";
const FILTER_POPOVER_PANEL: &str = "OUTLINER_PT_filter";
const NEW_COLLECTION_OPERATOR: &str = "outliner.collection_new";
const PURGE_OPERATOR: &str = "outliner.orphans_purge";
const SEARCH_TOOLTIP: &str = "Search: show only what is named this, with its parents";
const FILTER_TOOLTIP: &str = "Options: search, restriction toggles, sorting and filters";
const TYPE_TOGGLE_TOOLTIP: &str = "Filter by Type: list only one type of data-block";
const NEW_COLLECTION_TOOLTIP: &str = "New Collection: add one inside the selected collection, or beside the others";
const PURGE_TOOLTIP: &str = "Purge All: delete the data-blocks nothing uses";
const OVERRIDE_FORM_TOOLTIP: &str = "Library Override View Mode: which way to show library override data";
const KEYING_SET_TOOLTIP: &str = "Active Keying Set: the one used to insert and delete keyframes";
const SEARCH_PLACEHOLDER: &str = "Search";

type ShownValues = HashMap<String, ShownValue>;

pub struct OutlinerHeaderLook<'state> {
    pub hovered: Option<HeaderControl>,
    pub search_text: &'state str,
    pub search_editing: Option<&'state TextEditing>,
    pub popover_open: bool,
    pub popover_scroll_points: f32,
    pub hovered_entry: Option<usize>,
    pub header_scrolled_points: f32,
    pub shows_menus: bool,
    pub header_side: HeaderSide,
}

pub struct LaidOutOutlinerHeader {
    pub filter: Option<PointRect>,
    pub hidden_points: f32,
}

fn search_field_width_points(atlas: &mut TextMeasure) -> f32 {
    let theme = default_theme();
    let text_points = atlas.measure_width_points(SEARCH_WIDTH_SAMPLE, theme.text_size_points);

    text_points.ceil() + (theme.widget_unit_points * FIELD_TEXT_PAD_UNITS).ceil()
}

fn pressed(control: HeaderControl, icon: &str, tooltip: String, look: RowLook, enabled: bool) -> BarOperation {
    BarOperation::Pressed {
        operation: PressedOperation::OutlinerHeader(control),
        label: None,
        icon: Some(icon.to_owned()),
        tooltip,
        look: Some(look),
        enabled,
    }
}

fn override_form_of(snapshot: &OutlinerSnapshot) -> String {
    snapshot.header.override_form.clone().unwrap_or_else(|| OVERRIDE_FORM_PROPERTIES.to_owned())
}

fn read_values(snapshot: &OutlinerSnapshot, shows_menus: bool) -> ShownValues {
    let display = ShownValue::Choice(display_mode_identifier(&snapshot.display.id).to_owned());

    HashMap::from([
        (DISPLAY_MODE_PATH.to_owned(), display.clone()),
        (MENU_DISPLAY_MODE_PATH.to_owned(), display),
        (SHOW_MENUS_PATH.to_owned(), ShownValue::Flag(shows_menus)),
        (OVERRIDE_FORM_PATH.to_owned(), ShownValue::Choice(override_form_of(snapshot))),
        (TYPE_FILTER_PATH.to_owned(), ShownValue::Flag(snapshot.header.type_filter_on)),
        (ACTIVE_KEYING_SET_PATH.to_owned(), ShownValue::Flag(snapshot.header.active_keying_set.is_some())),
    ])
}

fn search_field(snapshot: &OutlinerSnapshot, atlas: &mut TextMeasure) -> BarField {
    let arrives = snapshot.header.search_arrives.as_deref();

    BarField {
        path: HeaderControl::Search.control_id().to_owned(),
        label: Some(if arrives.is_some() { "" } else { SEARCH_PLACEHOLDER }.to_owned()),
        icon: arrives.is_none().then(|| SEARCH_ICON.to_owned()),
        options: None,
        tooltip: Some(arrives.map_or_else(|| SEARCH_TOOLTIP.to_owned(), |id| format!("Search: arrives in {id}"))),
        control: Some(PropertyControl::Text),
        look: Some(RowLook::points(search_field_width_points(atlas)).clearing_text()),
        enabled: arrives.is_none(),
    }
}

fn override_form_field() -> BarField {
    BarField {
        options: Some(override_form_choices()),
        tooltip: Some(OVERRIDE_FORM_TOOLTIP.to_owned()),
        look: Some(RowLook::PLAIN.menu()),
        ..BarField::bound(HeaderControl::OverrideForm.control_id())
    }
}

fn bar_fields(snapshot: &OutlinerSnapshot, atlas: &mut TextMeasure) -> HashMap<String, BarField> {
    HashMap::from([
        (FILTER_TEXT_PATH.to_owned(), search_field(snapshot, atlas)),
        (OVERRIDE_FORM_PATH.to_owned(), override_form_field()),
    ])
}

fn filter_operation(snapshot: &OutlinerSnapshot, look: &OutlinerHeaderLook<'_>) -> BarOperation {
    let header = &snapshot.header;
    let tooltip = match &header.filter_arrives {
        Some(arrives) => format!("Filter: restriction toggles, sorting and object filters arrive in {arrives}"),
        None => FILTER_TOOLTIP.to_owned(),
    };
    let on = header.is_filtered || look.popover_open;

    pressed(
        HeaderControl::FilterPopover,
        FILTER_ICON,
        tooltip,
        RowLook::PLAIN.pressed(on),
        header.filter_arrives.is_none(),
    )
}

fn bar_operations(snapshot: &OutlinerSnapshot, look: &OutlinerHeaderLook<'_>) -> HashMap<String, BarOperation> {
    let header = &snapshot.header;
    let kind = header.type_kind.as_ref();
    let kind_tooltip = format!("Filter by Type: {}", kind.map_or("", |kind| kind.label.as_str()));
    let kind_icon = kind.and_then(|kind| kind.icon.as_deref()).unwrap_or(BLANK_ICON);
    let toggle_icon = if header.type_filter_on { FILTER_ON_ICON } else { FILTER_ICON };
    let display_tooltip = format!("Display Mode: {}", snapshot.display.title);
    let popover = PressedOperation::Popover { panel: FILTER_POPOVER_PANEL.to_owned() };

    HashMap::from([
        (
            DISPLAY_MODE_PATH.to_owned(),
            pressed(HeaderControl::DisplayMode, &snapshot.display.icon, display_tooltip, RowLook::PLAIN.menu(), true),
        ),
        (popover.control_id(), filter_operation(snapshot, look)),
        (
            TYPE_FILTER_PATH.to_owned(),
            pressed(
                HeaderControl::TypeFilterToggle,
                toggle_icon,
                TYPE_TOGGLE_TOOLTIP.to_owned(),
                RowLook::PLAIN.pressed(header.type_filter_on),
                true,
            ),
        ),
        (
            TYPE_KIND_PATH.to_owned(),
            pressed(HeaderControl::TypeFilterKind, kind_icon, kind_tooltip, RowLook::PLAIN.menu(), true),
        ),
        (
            NEW_COLLECTION_OPERATOR.to_owned(),
            pressed(
                HeaderControl::NewCollection,
                NEW_COLLECTION_ICON,
                NEW_COLLECTION_TOOLTIP.to_owned(),
                RowLook::PLAIN,
                true,
            ),
        ),
        (
            ACTIVE_KEYING_SET_PATH.to_owned(),
            BarOperation::Pressed {
                operation: PressedOperation::OutlinerHeader(HeaderControl::KeyingSet),
                label: header.active_keying_set.clone(),
                icon: None,
                tooltip: KEYING_SET_TOOLTIP.to_owned(),
                look: Some(RowLook::PLAIN.menu()),
                enabled: true,
            },
        ),
        (
            PURGE_OPERATOR.to_owned(),
            BarOperation::Pressed {
                operation: PressedOperation::OutlinerHeader(HeaderControl::Purge),
                label: None,
                icon: None,
                tooltip: PURGE_TOOLTIP.to_owned(),
                look: None,
                enabled: true,
            },
        ),
    ])
}

fn shown_values(snapshot: &OutlinerSnapshot, look: &OutlinerHeaderLook<'_>) -> ShownValues {
    let search = match &snapshot.header.search_arrives {
        Some(arrives) => format!("Search — {arrives}"),
        None => look.search_text.to_owned(),
    };

    HashMap::from([
        (HeaderControl::Search.control_id().to_owned(), ShownValue::Text(search)),
        (HeaderControl::OverrideForm.control_id().to_owned(), ShownValue::Choice(override_form_of(snapshot))),
    ])
}

pub fn header_rows(
    snapshot: &OutlinerSnapshot,
    look: &OutlinerHeaderLook<'_>,
    atlas: &mut TextMeasure,
    shown: &mut ShownValues,
) -> Vec<PanelRow> {
    let read = read_values(snapshot, look.shows_menus);
    let fields = bar_fields(snapshot, atlas);
    let operations = bar_operations(snapshot, look);
    let data_blocks = HashMap::new();
    let states = PanelStateContext::default();
    let values = BarValues {
        editor_icon: EDITOR_TYPE_ICON,
        read: &read,
        states: &states,
        fields: &fields,
        operations: &operations,
        data_blocks: &data_blocks,
    };

    shown.extend(shown_values(snapshot, look));

    header_bar_rows(OUTLINER_SPACE, HEADER_REGION, &values)
}

fn header_states(look: &OutlinerHeaderLook<'_>) -> WidgetStates {
    let editing = look.search_editing.map(|editing| TextEditing {
        widget: Some(widget_id_of(HeaderControl::Search.control_id())),
        ..editing.clone()
    });

    WidgetStates {
        hovered: look.hovered.map(|control| widget_id_of(control.control_id())),
        pressed: None,
        dragging: None,
        landing: None,
        editing: editing.unwrap_or_default(),
    }
}

pub fn lay_out_header(
    painter: &mut OutlinerPainter<'_>,
    snapshot: &OutlinerSnapshot,
    view: RegionView,
    look: &OutlinerHeaderLook<'_>,
    kept: &mut KeptHeader,
) -> LaidOutOutlinerHeader {
    let bar = header_bar_rect(look.header_side, view.width_points, view.height_points);
    let theme = default_theme();
    let mut shown_values = HashMap::new();
    let rows = header_rows(snapshot, look, painter.atlas, &mut shown_values);

    kept.hold_rows(rows, shown_values, &theme, painter.atlas);

    let states = header_states(look);
    let hovered = kept.show_states(&states);
    let shown = HeaderShown {
        scrolled_points: look.header_scrolled_points,
        hovered: hovered.as_deref(),
        space: SpaceKind::Outliner,
    };
    let laid = lay_out_kept_header(bar, kept, shown, &theme, painter.atlas);
    let filter = laid
        .targets
        .iter()
        .find(|target| target.control_id == HeaderControl::FilterPopover.control_id())
        .map(|target| target.rect);
    let hidden_points = laid.hidden_points();

    painter.draw.items.extend(laid.draw.items);
    if painter.records_hits {
        painter.hits.targets.extend(laid.targets);
    }

    LaidOutOutlinerHeader { filter, hidden_points }
}

fn entry_colour(enabled: bool, heading: bool) -> Rgba {
    match (enabled, heading) {
        (false, _) => text_dimmed(),
        (true, true) => text_highlight(),
        (true, false) => text(),
    }
}

pub fn lay_out_popover(
    painter: &mut OutlinerPainter<'_>,
    snapshot: &OutlinerSnapshot,
    look: &OutlinerHeaderLook<'_>,
    popover: PointRect,
) {
    painter.push_framed_box(popover, BUTTON_RADIUS_POINTS, popover_back(), POPOVER_OUTLINE);
    painter.push_clip(popover);

    for (index, entry) in snapshot.filter_entries.iter().enumerate() {
        let top = popover_entry_top(popover, index, look.popover_scroll_points);
        if top + ROW_HEIGHT_POINTS < popover.y || top > popover.max_y() {
            continue;
        }

        let left = popover.x + TEXT_GAP_POINTS;
        let row = PointRect::new(popover.x, top, popover.width, ROW_HEIGHT_POINTS);
        let heading = matches!(entry.control, FilterEntryControl::Heading);
        let colour = entry_colour(entry.enabled, heading);

        if entry.enabled && !heading && look.hovered_entry == Some(index) {
            painter.push_box(row, 0.0, BUTTON_HOVER);
        }

        match &entry.control {
            FilterEntryControl::Heading => {
                painter.push_text_in_row(left, top, popover.width, &entry.label, colour);
            }
            FilterEntryControl::Toggle { on } => {
                let icon = if *on { "CHECKBOX_HLT" } else { "CHECKBOX_DEHLT" };

                painter.push_icon(icon_rect_at(left, top), icon, colour);
                painter.push_text_in_row(left + UNIT_POINTS, top, popover.width - UNIT_POINTS, &entry.label, colour);
            }
            FilterEntryControl::Choice { chosen, options } => {
                let shown = options
                    .iter()
                    .find(|option| option.identifier == *chosen)
                    .map_or(chosen.as_str(), |option| option.label.as_str());
                let half = popover.width / 2.0;
                let field =
                    PointRect::new(popover.x + half, top + 1.0, half - TEXT_GAP_POINTS, ROW_HEIGHT_POINTS - 2.0);

                painter.push_text_in_row(left, top, half, &entry.label, colour);
                painter.push_framed_box(field, BUTTON_RADIUS_POINTS, button_inner(), field_outline());
                painter.push_text_in_row(field.x + TEXT_GAP_POINTS, top, field.width - UNIT_POINTS, shown, colour);
                painter.push_icon(icon_rect_at(field.max_x() - UNIT_POINTS, top), "DOWNARROW_HLT", colour);
            }
            FilterEntryControl::Arrives { id } => {
                painter.push_icon(icon_rect_at(left, top), "CHECKBOX_HLT", text_dimmed());
                painter.push_text_in_row(
                    left + UNIT_POINTS,
                    top,
                    popover.width - UNIT_POINTS,
                    &format!("{} — {id}", entry.label),
                    text_dimmed(),
                );
            }
        }

        if !heading {
            let tooltip = match &entry.control {
                FilterEntryControl::Arrives { id } => Some(format!("{}: arrives in {id}", entry.label)),
                _ => entry.tooltip.clone(),
            };
            let kind = match entry.control {
                FilterEntryControl::Choice { .. } => WidgetKind::Menu,
                _ => WidgetKind::Toggle,
            };
            let enabled = entry.enabled && !matches!(entry.control, FilterEntryControl::Arrives { .. });

            painter.push_entry_hit(row, format!("{FILTER_ENTRY_PREFIX}{}", entry.key), kind, tooltip, enabled);
        }
    }

    painter.pop_clip();
}

#[cfg(test)]
mod tests {
    use crate::glyph_atlas::GlyphAtlas;
    use crate::hit_path::hit_list::HitList;
    use crate::layout::header_strip::HeaderItem;
    use melyth_interface_draw::draw_list::DrawList;

    use super::*;
    use crate::outliner::outliner_filter_entries::display_shown;
    use crate::outliner::outliner_snapshot::OutlinerHeaderShown;
    use melyth_screen_values::screen_layout::editor_kind::OutlinerDisplay;

    const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
    const VIEW: RegionView = RegionView { width_points: 480.0, height_points: 300.0, scroll_y_points: 0.0 };

    fn system_atlas() -> GlyphAtlas {
        let font_bytes = std::fs::read(SYSTEM_FONT_PATH).unwrap_or_default();

        GlyphAtlas::new(&font_bytes, 2.0).unwrap_or_else(|error| panic!("the system font is needed: {error}"))
    }

    fn snapshot_showing(display: OutlinerDisplay) -> OutlinerSnapshot {
        OutlinerSnapshot {
            display: display_shown(display),
            header: OutlinerHeaderShown {
                shows_search: true,
                shows_filter_popover: true,
                ..OutlinerHeaderShown::default()
            },
            ..OutlinerSnapshot::default()
        }
    }

    fn searching_snapshot() -> OutlinerSnapshot {
        snapshot_showing(OutlinerDisplay::ViewLayer)
    }

    fn look_hovering(hovered: Option<HeaderControl>) -> OutlinerHeaderLook<'static> {
        OutlinerHeaderLook {
            hovered,
            search_text: "",
            search_editing: None,
            popover_open: false,
            popover_scroll_points: 0.0,
            hovered_entry: None,
            header_scrolled_points: 0.0,
            shows_menus: true,
            header_side: HeaderSide::Top,
        }
    }

    fn laid_out_once(
        snapshot: &OutlinerSnapshot,
        look: &OutlinerHeaderLook<'_>,
        kept: &mut KeptHeader,
        atlas: &mut GlyphAtlas,
    ) -> usize {
        let mut painter = OutlinerPainter::new(DrawList::default(), HitList::default(), true, atlas);

        lay_out_header(&mut painter, snapshot, VIEW, look, kept);

        painter.hits.targets.len()
    }

    #[test]
    fn the_header_measures_its_labels_once_and_keeps_them_while_its_shape_holds() {
        let mut atlas = system_atlas();
        let snapshot = searching_snapshot();
        let mut kept = KeptHeader::default();
        let first_targets = laid_out_once(&snapshot, &look_hovering(None), &mut kept, &mut atlas);
        let measured = kept.measured_widths().as_ptr();
        let held = kept.items().as_ptr();
        let hovered_targets =
            laid_out_once(&snapshot, &look_hovering(Some(HeaderControl::Purge)), &mut kept, &mut atlas);

        assert_eq!(first_targets, hovered_targets);
        assert_eq!(kept.measured_widths().as_ptr(), measured, "hovering measured the labels again");
        assert_eq!(kept.items().as_ptr(), held, "hovering built the items again");
    }

    #[test]
    fn the_header_builds_its_items_again_when_a_control_comes_or_goes() {
        let mut atlas = system_atlas();
        let mut kept = KeptHeader::default();
        let with_new_collection = laid_out_once(&searching_snapshot(), &look_hovering(None), &mut kept, &mut atlas);
        let scenes = snapshot_showing(OutlinerDisplay::Scenes);
        let without = laid_out_once(&scenes, &look_hovering(None), &mut kept, &mut atlas);

        assert_eq!(without + 1, with_new_collection);
        assert_eq!(kept.measured_widths().len(), kept.items().len());
    }

    fn widths_in(snapshot: &OutlinerSnapshot, atlas: &mut GlyphAtlas, kept: &mut KeptHeader) -> Vec<(String, f32)> {
        let look = look_hovering(None);
        let mut painter = OutlinerPainter::new(DrawList::default(), HitList::default(), true, atlas);

        lay_out_header(&mut painter, snapshot, VIEW, &look, kept);

        painter.hits.targets.iter().map(|target| (target.control_id.clone(), target.rect.width)).collect()
    }

    #[test]
    fn the_header_draws_the_recorded_controls_of_each_display_mode() {
        let mut atlas = system_atlas();
        let ids_in = |display: OutlinerDisplay, atlas: &mut GlyphAtlas| -> Vec<String> {
            let mut kept = KeptHeader::default();

            widths_in(&snapshot_showing(display), atlas, &mut kept).into_iter().map(|(id, _)| id).collect()
        };

        assert_eq!(
            ids_in(OutlinerDisplay::ViewLayer, &mut atlas),
            ["menu.editor_type", "display_mode", "search", "options", "new_collection"]
        );
        assert_eq!(
            ids_in(OutlinerDisplay::UnusedData, &mut atlas),
            ["menu.editor_type", "display_mode", "search", "filter_by_type", "type", "purge"]
        );
        assert_eq!(
            ids_in(OutlinerDisplay::Scenes, &mut atlas),
            ["menu.editor_type", "display_mode", "search", "options"]
        );
    }

    #[test]
    fn every_header_control_takes_the_reference_s_width_for_its_widget_kind() {
        let mut atlas = system_atlas();
        let mut kept = KeptHeader::default();
        let mut widths = widths_in(&searching_snapshot(), &mut atlas, &mut kept);
        let items = kept.items();
        let flexible_at: Vec<usize> = items
            .iter()
            .enumerate()
            .filter(|(_, placed)| matches!(placed, HeaderItem::Flexible))
            .map(|(index, _)| index)
            .collect();
        let field_at = items.iter().position(|placed| matches!(placed, HeaderItem::Field { .. }));
        let mut unused_kept = KeptHeader::default();

        widths.extend(widths_in(&snapshot_showing(OutlinerDisplay::UnusedData), &mut atlas, &mut unused_kept));

        let width_of_control =
            |control_id: &str| widths.iter().find(|(held, _)| held == control_id).map(|(_, width)| *width);
        let text_points = default_theme().text_size_points;
        let purge_text = atlas.measure_width_points("Purge", text_points);
        let search_sample = atlas.measure_width_points(SEARCH_WIDTH_SAMPLE, text_points);

        assert_eq!(width_of_control("menu.editor_type"), Some(32.0), "the editor-type switch is 1.6 widget units");
        assert_eq!(width_of_control("display_mode"), Some(32.0), "an icon-only enum menu is a unit plus a chevron");
        assert_eq!(width_of_control("options"), Some(20.0), "an icon-less popover in a header is one unit");
        assert_eq!(width_of_control("filter_by_type"), Some(20.0), "an icon-only toggle is one unit");
        assert_eq!(width_of_control("type"), Some(32.0), "the type-filter kind is an icon-only enum menu too");
        assert_eq!(width_of_control("new_collection"), Some(20.0), "an icon-only operator button is one unit");
        assert_eq!(
            width_of_control("purge"),
            Some(purge_text.trunc() + 30.0),
            "a labelled operator button is its truncated text plus 1.5 units"
        );
        assert_eq!(
            width_of_control("search"),
            Some(search_sample.ceil() + 35.0),
            "the search field is the reference's dummy string plus 1.75 units"
        );
        assert_eq!(flexible_at.len(), 2, "the reference's two separator_spacer calls");
        assert!(
            field_at.is_some_and(|at| flexible_at[0] < at && at < flexible_at[1]),
            "the search field floats between the two spacers"
        );
    }
}
