use crate::glyph_atlas::text_measure::TextMeasure;
use crate::glyph_atlas::text_style_look::widget_text_points;
use crate::hit_path::hit_list::WidgetKind;
use crate::hit_path::region_event::{LogicalPointerButton, RegionEvent};
use melyth_interface_draw::draw_list::PictureId;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};
use melyth_render_core::interface_icons::brush_previews::brush_preview_picture;

use crate::hit_path::menu_choice::ChoiceMenuOperation;
use crate::hit_path::pressed_operation::PressedOperation;
use crate::operations::shelf_pick::ShelfPick;
use crate::popup::asset_shelf_spec::{AssetShelfSpec, LOCAL_SHELF_LIBRARY, ShelfEntry};
use crate::popup::menu_list_spec::{MenuListSpec, MenuRow};
use crate::popup::popup_colours::{
    BUTTON_INNER_HOVER, DISABLED_ALPHA, PREVIEW_TINT, TILE_OUTLINE_ACTIVE, TRANSPARENT, button_outline, field_inner,
    field_outline, field_radius, menu_back_inner, menu_back_outline, menu_item_selected, menu_text, menu_text_dimmed,
    shelf_back, shelf_header_back, widget_unit_points, with_alpha,
};
use crate::popup::popup_event::{DELETE_KEY, PopupEvent};
use crate::popup::popup_geometry::PopupPlacement;
use crate::popup::popup_painter::{LaidOutPopup, PopupPainter};
use crate::popup::popup_reply::{ChildPopupRequest, PickedValue, PopupPick, RegionPopupReply};
use crate::popup::popup_spec::PopupContent;
use crate::popup::shelf_view::{CATALOGS_CONTROL, DISPLAY_CONTROL, TAB_CONTROL};

pub const SHELF_HEADER_POINTS: f32 = 24.0;
pub const SHELF_PADDING_POINTS: f32 = 6.0;
pub const TILE_GAP_POINTS: f32 = 4.0;
pub const TILE_ROW_GAP_POINTS: f32 = 12.0;
pub const TILE_NAME_POINTS: f32 = 14.0;
pub const SEARCH_WIDTH_POINTS: f32 = 160.0;
pub const PREVIEW_SIZES_POINTS: [f32; 5] = [24.0, 48.0, 64.0, 96.0, 128.0];

fn shelf_operation(pick: ShelfPick) -> ChoiceMenuOperation {
    ChoiceMenuOperation::Region(PressedOperation::AssetShelf(pick))
}

fn shelf_picked(pick: ShelfPick) -> PickedValue {
    PickedValue::Operation(shelf_operation(pick))
}
pub const SEARCH_CONTROL: &str = "search";
const HEADER_BUTTON_POINTS: f32 = 22.0;
const TAB_PADDING_POINTS: f32 = 6.0;
const WIDGET_RADIUS_POINTS: f32 = 4.0;
const SEARCH_ICON_LEFT_SHARE: f32 = 0.2;
const SEARCH_ICON_POINTS: f32 = 11.0;
const TILE_RADIUS_POINTS: f32 = 6.0;
const ICON_SHARE: f32 = 0.45;
pub const DOCK_GRAB_POINTS: f32 = 4.0;

pub fn snapped_dock_height_points(spec: &AssetShelfSpec, requested_points: f32) -> f32 {
    let tile_points = spec.preview_points + if spec.shows_names { TILE_NAME_POINTS } else { 0.0 };
    let chrome_points = DOCK_GRAB_POINTS + SHELF_HEADER_POINTS + 2.0 * SHELF_PADDING_POINTS;
    let rows = ((requested_points - chrome_points + TILE_ROW_GAP_POINTS) / (tile_points + TILE_ROW_GAP_POINTS))
        .floor()
        .max(1.0);

    chrome_points + rows * tile_points + (rows - 1.0) * TILE_ROW_GAP_POINTS
}

#[derive(Clone, Debug, PartialEq)]
enum ShelfPart {
    Catalogs,
    Tab(String),
    Display,
    Search,
    Tile(usize),
}

pub struct AssetShelfRegion {
    spec: AssetShelfSpec,
    search: String,
    scroll_y_points: f32,
    tabs_scroll_points: f32,
    tabs_overflow_points: f32,
    hovered: Option<ShelfPart>,
    parts: Vec<(PointRect, ShelfPart)>,
    laid_out: Option<LaidOutPopup>,
}

impl AssetShelfRegion {
    pub fn spec(&self) -> &AssetShelfSpec {
        &self.spec
    }

    pub fn new(spec: AssetShelfSpec) -> Self {
        Self {
            spec,
            search: String::new(),
            scroll_y_points: 0.0,
            tabs_scroll_points: 0.0,
            tabs_overflow_points: 0.0,
            hovered: None,
            parts: Vec::new(),
            laid_out: None,
        }
    }

    pub fn adopt(&mut self, spec: AssetShelfSpec) {
        self.spec = spec;
        self.scroll_y_points = self.scroll_y_points.min(self.furthest_scroll_points());
        self.laid_out = None;
    }

    pub fn size_points(&self) -> (f32, f32) {
        (self.spec.width_points, self.spec.height_points)
    }

    pub fn search(&self) -> &str {
        &self.search
    }

    pub fn tab(&self) -> &str {
        &self.spec.tab
    }

    pub fn shown_entries(&self) -> Vec<usize> {
        let search = self.search.to_lowercase();

        self.spec
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.is_in_library(&self.spec.library)
                    && (self.spec.tab.is_empty() || entry.catalog == self.spec.tab)
                    && !self.spec.hidden_catalogs.contains(&entry.catalog)
                    && (search.is_empty() || entry.name.to_lowercase().contains(&search))
            })
            .map(|(index, _)| index)
            .collect()
    }

    fn library_catalogs(&self) -> impl Iterator<Item = &String> {
        let library = &self.spec.library;

        self.spec.catalogs.iter().filter(move |catalog| {
            self.spec.entries.iter().any(|entry| entry.catalog == **catalog && entry.is_in_library(library))
        })
    }

    fn shown_catalogs(&self) -> Vec<String> {
        self.library_catalogs().filter(|catalog| !self.spec.hidden_catalogs.contains(catalog)).cloned().collect()
    }

    fn top_inset(&self) -> f32 {
        if self.spec.docked { DOCK_GRAB_POINTS } else { 0.0 }
    }

    pub fn grab_rect(&self) -> Option<PointRect> {
        self.spec.docked.then(|| PointRect::new(0.0, 0.0, self.spec.width_points, DOCK_GRAB_POINTS))
    }

    pub fn set_size(&mut self, width_points: f32, height_points: f32) {
        if (width_points, height_points) == (self.spec.width_points, self.spec.height_points) {
            return;
        }

        self.spec.width_points = width_points;
        self.spec.height_points = height_points;
        self.scroll_y_points = self.scroll_y_points.min(self.furthest_scroll_points());
        self.laid_out = None;
    }

    pub fn entry(&self, index: usize) -> Option<&ShelfEntry> {
        self.spec.entries.get(index)
    }

    pub fn tile_entry_at(&self, point: RegionPoint) -> Option<(usize, PointRect)> {
        if !self.tiles_area().contains(point) {
            return None;
        }

        self.shown_entries()
            .into_iter()
            .enumerate()
            .map(|(shown_index, entry_index)| (entry_index, self.tile_rect(shown_index)))
            .find(|(_, rect)| rect.contains(point))
    }

    fn tiles_area(&self) -> PointRect {
        let inset = self.top_inset();

        PointRect::new(
            SHELF_PADDING_POINTS,
            inset + SHELF_HEADER_POINTS + SHELF_PADDING_POINTS,
            self.spec.width_points - 2.0 * SHELF_PADDING_POINTS,
            (self.spec.height_points - inset - SHELF_HEADER_POINTS - 2.0 * SHELF_PADDING_POINTS).max(0.0),
        )
    }

    fn tile_height_points(&self) -> f32 {
        self.spec.preview_points + if self.spec.shows_names { TILE_NAME_POINTS } else { 0.0 }
    }

    fn column_count(&self) -> usize {
        let area = self.tiles_area();

        (((area.width + TILE_GAP_POINTS) / (self.spec.preview_points + TILE_GAP_POINTS)).floor() as usize).max(1)
    }

    pub fn tile_rect(&self, shown_index: usize) -> PointRect {
        let area = self.tiles_area();
        let columns = self.column_count();
        let column = shown_index % columns;
        let row = shown_index / columns;

        PointRect::new(
            area.x + column as f32 * (self.spec.preview_points + TILE_GAP_POINTS),
            area.y + row as f32 * (self.tile_height_points() + TILE_ROW_GAP_POINTS) - self.scroll_y_points,
            self.spec.preview_points,
            self.tile_height_points(),
        )
    }

    fn furthest_scroll_points(&self) -> f32 {
        let rows = self.shown_entries().len().div_ceil(self.column_count());
        let content = rows as f32 * (self.tile_height_points() + TILE_ROW_GAP_POINTS) - TILE_ROW_GAP_POINTS;

        (content - self.tiles_area().height).max(0.0)
    }

    fn part_at(&self, point: RegionPoint) -> Option<ShelfPart> {
        let in_tiles = self.tiles_area().contains(point);

        self.parts
            .iter()
            .rev()
            .find(|(rect, part)| rect.contains(point) && (in_tiles || !matches!(part, ShelfPart::Tile(_))))
            .map(|(_, part)| part.clone())
    }

    fn forget_layout(&mut self) -> RegionPopupReply {
        self.laid_out = None;

        RegionPopupReply::redrawn(true)
    }

    pub fn adopt_pick(&mut self, picked: &PickedValue) -> bool {
        let PickedValue::Operation(ChoiceMenuOperation::Region(PressedOperation::AssetShelf(pick))) = picked else {
            return false;
        };

        self.adopt_shelf_pick(pick)
    }

    pub fn adopt_shelf_pick(&mut self, pick: &ShelfPick) -> bool {
        let mut view = self.spec.view();
        if !view.adopt(pick) {
            return false;
        }

        self.spec.adopt_view(&view);

        self.scroll_y_points = self.scroll_y_points.min(self.furthest_scroll_points());
        self.laid_out = None;

        true
    }

    pub fn respond(&mut self, event: &PopupEvent) -> RegionPopupReply {
        match event {
            PopupEvent::Region(RegionEvent::PointerMoved { point, .. }) => {
                let hovered = self.part_at(*point);
                if hovered == self.hovered {
                    return RegionPopupReply::default();
                }

                self.hovered = hovered;

                let mut reply = self.forget_layout();

                reply.tooltip = match &self.hovered {
                    Some(ShelfPart::Tile(index)) => self
                        .spec
                        .entries
                        .get(*index)
                        .map(|entry| entry.tooltip.clone().unwrap_or_else(|| entry.name.clone())),
                    _ => None,
                };

                reply
            }
            PopupEvent::Region(RegionEvent::PointerPressed {
                point, button: LogicalPointerButton::Primary, ..
            }) => self.press_at(*point),
            PopupEvent::Region(RegionEvent::Scrolled { point, delta_x_points, delta_y_points })
                if point.y < self.tiles_area().y =>
            {
                let sideways =
                    if delta_x_points.abs() > delta_y_points.abs() { delta_x_points } else { delta_y_points };
                let scrolled = (self.tabs_scroll_points - sideways).clamp(0.0, self.tabs_overflow_points);
                if scrolled == self.tabs_scroll_points {
                    return RegionPopupReply::default();
                }

                self.tabs_scroll_points = scrolled;

                self.forget_layout()
            }
            PopupEvent::Region(RegionEvent::Scrolled { delta_y_points, .. }) => {
                let scrolled = (self.scroll_y_points - delta_y_points).clamp(0.0, self.furthest_scroll_points());
                if scrolled == self.scroll_y_points {
                    return RegionPopupReply::default();
                }

                self.scroll_y_points = scrolled;

                self.forget_layout()
            }
            PopupEvent::Region(RegionEvent::TextTyped { text }) => {
                self.search.push_str(text);
                self.scroll_y_points = 0.0;

                self.forget_layout()
            }
            PopupEvent::Region(RegionEvent::KeyPressed { key, .. }) if key == DELETE_KEY => {
                if self.search.pop().is_none() {
                    return RegionPopupReply::default();
                }

                self.forget_layout()
            }
            _ => RegionPopupReply::default(),
        }
    }

    fn press_at(&mut self, point: RegionPoint) -> RegionPopupReply {
        let Some(part) = self.part_at(point) else { return RegionPopupReply::default() };

        let anchor = self.parts.iter().find(|(_, shown)| *shown == part).map(|(rect, _)| *rect).unwrap_or_default();

        match part {
            ShelfPart::Tab(catalog) => {
                self.spec.tab = catalog.clone();
                self.scroll_y_points = 0.0;
                self.laid_out = None;

                RegionPopupReply {
                    redraw: true,
                    picks: vec![PopupPick {
                        control_id: TAB_CONTROL.to_owned(),
                        picked: shelf_picked(ShelfPick::Tab(catalog)),
                    }],
                    ..RegionPopupReply::default()
                }
            }
            ShelfPart::Tile(index) => match self.spec.entries.get(index) {
                Some(entry) if entry.enabled => RegionPopupReply::picked(
                    entry.name.clone(),
                    shelf_picked(match &entry.asset {
                        Some(asset) => ShelfPick::BrushAsset(asset.clone()),
                        None => ShelfPick::Brush(entry.name.clone()),
                    }),
                    true,
                ),
                _ => RegionPopupReply::default(),
            },
            ShelfPart::Catalogs => self.open_child(CATALOGS_CONTROL, anchor, self.catalog_menu()),
            ShelfPart::Display => self.open_child(DISPLAY_CONTROL, anchor, self.display_menu()),
            ShelfPart::Search => RegionPopupReply::default(),
        }
    }

    fn open_child(&self, owner: &str, anchor: PointRect, menu: MenuListSpec) -> RegionPopupReply {
        RegionPopupReply {
            opens_child: Some(ChildPopupRequest {
                owner_control: owner.to_owned(),
                anchor,
                placement: PopupPlacement::BelowAnchor,
                content: PopupContent::MenuList(menu),
            }),
            ..RegionPopupReply::default()
        }
    }

    fn catalog_menu(&self) -> MenuListSpec {
        let libraries = self.spec.libraries.iter().map(|library| MenuRow {
            key: format!("library.{}", library.identifier),
            operation: Some(shelf_operation(ShelfPick::Library(library.identifier.clone()))),
            label: library.label.clone(),
            icon: None,
            shortcut: None,
            chord: None,
            enabled: library.arrives.is_none(),
            checked: Some(library.identifier == self.spec.library),
            one_of_many: true,
            starts_group: false,
            arrives: library.arrives.clone(),
            tooltip: None,
            ..MenuRow::default()
        });
        let catalogs = self.library_catalogs().enumerate().map(|(index, catalog)| MenuRow {
            key: format!("catalog.{catalog}"),
            operation: Some(shelf_operation(ShelfPick::Catalog(catalog.clone()))),
            label: catalog.clone(),
            icon: None,
            shortcut: None,
            chord: None,
            enabled: true,
            checked: Some(!self.spec.hidden_catalogs.contains(catalog)),
            starts_group: index == 0 && !self.spec.libraries.is_empty(),
            arrives: None,
            tooltip: None,
            ..MenuRow::default()
        });

        MenuListSpec { rows: libraries.chain(catalogs).collect(), ..MenuListSpec::default() }
    }

    fn display_menu(&self) -> MenuListSpec {
        let sizes = PREVIEW_SIZES_POINTS.iter().map(|size| MenuRow {
            key: format!("size.{}", *size as u32),
            operation: Some(shelf_operation(ShelfPick::PreviewSize { points: *size })),
            label: format!("{} px", *size as u32),
            icon: None,
            shortcut: None,
            chord: None,
            enabled: true,
            checked: Some(*size == self.spec.preview_points),
            one_of_many: true,
            starts_group: false,
            arrives: None,
            tooltip: None,
            ..MenuRow::default()
        });
        let names = std::iter::once(MenuRow {
            key: "names".to_owned(),
            operation: Some(shelf_operation(ShelfPick::Names)),
            label: "Names".to_owned(),
            icon: None,
            shortcut: None,
            chord: None,
            enabled: true,
            checked: Some(self.spec.shows_names),
            starts_group: true,
            arrives: None,
            tooltip: None,
            ..MenuRow::default()
        });

        MenuListSpec { title: Some("Size".to_owned()), rows: sizes.chain(names).collect(), ..MenuListSpec::default() }
    }

    pub fn forget_painting(&mut self) {
        self.laid_out = None;
    }

    pub fn laid_out(&mut self, atlas: &mut TextMeasure) -> &LaidOutPopup {
        if self.laid_out.is_none() {
            let (laid_out, parts, tabs_overflow_points) = self.lay_out(atlas);

            self.parts = parts;
            self.tabs_overflow_points = tabs_overflow_points;
            self.tabs_scroll_points = self.tabs_scroll_points.min(tabs_overflow_points);
            self.laid_out = Some(laid_out);
        }

        self.laid_out.get_or_insert_with(LaidOutPopup::default)
    }

    fn lay_out(&self, atlas: &mut TextMeasure) -> (LaidOutPopup, Vec<(PointRect, ShelfPart)>, f32) {
        let mut painter = PopupPainter::new(atlas);
        let mut parts = Vec::new();
        let (width, height) = self.size_points();

        if self.spec.docked {
            let header_bottom = (self.top_inset() + SHELF_HEADER_POINTS).min(height);
            let header = PointRect::new(0.0, 0.0, width, header_bottom);
            let tiles = PointRect::new(0.0, header_bottom, width, height - header_bottom);

            painter.round_box(tiles, 0.0, shelf_back(), shelf_back());
            painter.round_box(header, 0.0, shelf_header_back(), shelf_header_back());
            painter.line(RegionPoint { x: 0.0, y: 0.5 }, RegionPoint { x: width, y: 0.5 }, 1.0, menu_back_outline());
        } else {
            painter.panel(
                PointRect::new(0.0, 0.0, width, height),
                WIDGET_RADIUS_POINTS + 2.0,
                menu_back_inner(),
                menu_back_outline(),
            );
        }

        let tabs_overflow_points = self.paint_header(&mut painter, &mut parts);

        self.paint_tiles(&mut painter, &mut parts);

        (painter.finish(), parts, tabs_overflow_points)
    }

    fn header_button(&self, painter: &mut PopupPainter, rect: PointRect, icon: &str, part: ShelfPart, label: &str) {
        let hovered = self.hovered.as_ref() == Some(&part);

        if hovered {
            painter.round_box(rect, WIDGET_RADIUS_POINTS, BUTTON_INNER_HOVER, button_outline());
        }

        painter.icon_centred_in(rect, icon, 14.0, menu_text());
        painter.hit(rect, label, WidgetKind::Menu, label, true);
    }

    fn paint_header(&self, painter: &mut PopupPainter, parts: &mut Vec<(PointRect, ShelfPart)>) -> f32 {
        let top = self.top_inset() + (SHELF_HEADER_POINTS - HEADER_BUTTON_POINTS) * 0.5 + 2.0;
        let width = self.spec.width_points;
        let catalogs = PointRect::new(SHELF_PADDING_POINTS, top, HEADER_BUTTON_POINTS, HEADER_BUTTON_POINTS);
        let search = PointRect::new(
            width - SHELF_PADDING_POINTS - SEARCH_WIDTH_POINTS,
            top,
            SEARCH_WIDTH_POINTS,
            HEADER_BUTTON_POINTS,
        );
        let display = PointRect::new(
            search.x - TILE_GAP_POINTS - HEADER_BUTTON_POINTS,
            top,
            HEADER_BUTTON_POINTS,
            HEADER_BUTTON_POINTS,
        );

        self.header_button(painter, catalogs, "line.3.horizontal", ShelfPart::Catalogs, CATALOGS_CONTROL);
        parts.push((catalogs, ShelfPart::Catalogs));

        let tabs_room = PointRect::new(
            catalogs.max_x() + TILE_GAP_POINTS,
            top,
            display.x - catalogs.max_x() - 2.0 * TILE_GAP_POINTS,
            HEADER_BUTTON_POINTS,
        );
        let mut left = tabs_room.x - self.tabs_scroll_points;
        let tabs = std::iter::once((String::new(), "All".to_owned()))
            .chain(self.shown_catalogs().into_iter().map(|catalog| (catalog.clone(), catalog)));

        painter.clip_push(tabs_room);
        for (catalog, title) in tabs {
            let tab_width = painter.measure(&title, widget_text_points()).ceil() + 2.0 * TAB_PADDING_POINTS;
            let rect = PointRect::new(left, top, tab_width, HEADER_BUTTON_POINTS);
            let part = ShelfPart::Tab(catalog.clone());
            let chosen = self.spec.tab == catalog;
            let control = if catalog.is_empty() { "tab.all".to_owned() } else { format!("tab.{catalog}") };

            if chosen {
                painter.round_box(rect, WIDGET_RADIUS_POINTS, with_alpha(menu_item_selected(), 0.6), TRANSPARENT);
            } else if self.hovered.as_ref() == Some(&part) {
                painter.round_box(rect, WIDGET_RADIUS_POINTS, BUTTON_INNER_HOVER, TRANSPARENT);
            }

            painter.text_centred_in(rect, &title, menu_text());

            let shown_left = rect.x.max(tabs_room.x);
            let shown_right = rect.max_x().min(tabs_room.max_x());

            if shown_right > shown_left {
                let shown = PointRect::new(shown_left, rect.y, shown_right - shown_left, rect.height);

                painter.hit(shown, &control, WidgetKind::Tab, &title, true);
                parts.push((shown, part));
            }

            left = rect.max_x() + TILE_GAP_POINTS;
        }

        painter.clip_pop();

        let tabs_end = left - TILE_GAP_POINTS + self.tabs_scroll_points;
        let tabs_overflow_points = (tabs_end - tabs_room.max_x()).max(0.0).ceil();

        self.header_button(painter, display, "square.grid.2x2", ShelfPart::Display, DISPLAY_CONTROL);
        parts.push((display, ShelfPart::Display));

        painter.round_box(search, field_radius(), field_inner(), field_outline());

        let (shown, colour) =
            if self.search.is_empty() { ("Search", menu_text_dimmed()) } else { (self.search.as_str(), menu_text()) };
        let unit = widget_unit_points();

        painter.icon_centred_in(
            PointRect::new(search.x + SEARCH_ICON_LEFT_SHARE * unit, search.y, SEARCH_ICON_POINTS, search.height),
            "magnifyingglass",
            SEARCH_ICON_POINTS,
            menu_text_dimmed(),
        );
        painter.text_in(search, search.x + unit, shown, colour);
        painter.hit(search, SEARCH_CONTROL, WidgetKind::TextField, "Search", true);
        parts.push((search, ShelfPart::Search));

        tabs_overflow_points
    }

    fn paint_tiles(&self, painter: &mut PopupPainter, parts: &mut Vec<(PointRect, ShelfPart)>) {
        let area = self.tiles_area();
        let shown = self.shown_entries();
        let preview = self.spec.preview_points;

        if shown.is_empty() {
            let message =
                if self.spec.library == LOCAL_SHELF_LIBRARY { "No assets in this file" } else { "No assets match" };

            painter.text_centred_in(area, message, menu_text_dimmed());

            return;
        }

        painter.clip_push(area);
        for (shown_index, entry_index) in shown.into_iter().enumerate() {
            let Some(entry) = self.spec.entries.get(entry_index) else { continue };

            let tile = self.tile_rect(shown_index);
            if tile.max_y() < area.y || tile.y > area.max_y() {
                continue;
            }

            let face = PointRect::new(tile.x, tile.y, preview, preview);
            let active = self.spec.chosen.as_deref() == Some(entry.name.as_str());
            let hovered = self.hovered == Some(ShelfPart::Tile(entry_index));
            let alpha = if entry.enabled { 1.0 } else { DISABLED_ALPHA };
            let outline = if active { TILE_OUTLINE_ACTIVE } else { TRANSPARENT };
            let fill = if hovered { with_alpha(menu_text(), 0.08) } else { TRANSPARENT };

            painter.round_box(face, TILE_RADIUS_POINTS, fill, outline);

            let packed_preview = self.spec.shelf.as_deref().and_then(|shelf| brush_preview_picture(shelf, &entry.name));

            match (entry.picture, packed_preview) {
                (Some(picture), _) => painter.picture(face, PictureId(picture), with_alpha(menu_text(), alpha)),
                (None, Some(picture)) => painter.picture(face, PictureId(picture), with_alpha(PREVIEW_TINT, alpha)),
                (None, None) => painter.icon_centred_in(
                    face,
                    &entry.icon,
                    (preview * ICON_SHARE).round(),
                    with_alpha(menu_text_dimmed(), alpha),
                ),
            }

            if self.spec.shows_names {
                let name = PointRect::new(tile.x, face.max_y(), preview, TILE_NAME_POINTS);

                painter.text_centred_in(name, &entry.name, with_alpha(menu_text_dimmed(), alpha));
            }

            painter.hit(tile, &entry.name, WidgetKind::Button, &entry.name, entry.enabled);
            parts.push((tile, ShelfPart::Tile(entry_index)));
        }

        painter.clip_pop();
    }
}
