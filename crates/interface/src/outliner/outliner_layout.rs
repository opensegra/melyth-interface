use crate::components::cell_widget::{CellShown, CellWidget, cell_row};
use crate::glyph_atlas::text_measure::TextMeasure;
use crate::hit_path::hit_list::{HitList, TextEditing, WidgetKind};
use crate::layout::default_theme::default_theme;
use crate::layout::kept_header::KeptHeader;
use crate::layout::laid_out_region::LaidOutRegion;
use crate::layout::region_frame::RegionType;
use crate::layout::region_view::RegionView;
use crate::layout::shown_row_values::ShownRowValues;
use crate::outliner::outliner_geometry::rows_top_points;
use crate::panels::row_look::RowLook;
use crate::tree::placed_tree::PlacedWidget;
use crate::tree::section_cuts::DrawnSection;
use melyth_foundation::interface_draw_list::rgba::Rgba;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_foundation::interface_theme::drawn_theme::DrawnTheme;
use melyth_interface_draw::draw_list::DrawList;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_interface_draw::point_rect::{PointRect, RegionPoint};

use crate::outliner::outliner_colours::{
    ACTIVE_HIGHLIGHT_OUTLINE, ALERT, BOX_FILL, DROP_MARK, FADED_ALPHA, HOVER_HIGHLIGHT, ICON_OBJECT, ICON_OBJECT_DATA,
    active_highlight, active_icon_back, active_icon_border, active_member_back, active_member_border,
    active_object_text, background, collection_tag_colour, hierarchy_line, icon_collection, icon_scene, row_alternate,
    search_match, selected_highlight, selected_object_text, text, text_dimmed, text_highlight, with_alpha,
};
use crate::outliner::outliner_geometry::{
    DISCLOSURE_TOP_POINTS, HIGHLIGHT_PADDING_X_POINTS, ICON_INSET_POINTS, ICON_POINTS, ROW_HEIGHT_POINTS,
    TEXT_GAP_POINTS, UNIT_POINTS, column_left_points, content_height_points, icon_rect_at, lock_left_points,
    popover_rect, row_left_points, row_region_top, rows_height_points, shown_columns, shows_disclosure,
    top_offset_points, tree_left_points, tree_right_points, users_left_points, value_column_points, value_left_points,
    warning_left_points,
};
use crate::outliner::outliner_header_layout::{OutlinerHeaderLook, lay_out_header, lay_out_popover};
use crate::outliner::outliner_operator::{ActivateFlags, OutlinerColumn, OutlinerOperator, RestrictionSpread};
use crate::outliner::outliner_painter::{OutlinerPainter, OutlinerRowPaint};
use crate::outliner::outliner_row_value::{RowValue, RowValueShown};
use crate::outliner::outliner_snapshot::{OutlinerRowKind, OutlinerSnapshot, ShownOutlinerRow};
use melyth_foundation::data_block_store::Store;
use melyth_foundation::names::name_words::leads_with;

const HIGHLIGHT_RADIUS_POINTS: f32 = ROW_HEIGHT_POINTS / 8.0;
const ACTIVE_ICON_RADIUS_POINTS: f32 = ROW_HEIGHT_POINTS / 4.0;
const HIERARCHY_LINE_PADDING_POINTS: f32 = ROW_HEIGHT_POINTS / 4.0;
const HIERARCHY_DASH_POINTS: f32 = 4.0;
const ACTIVE_MARK_INSET_POINTS: f32 = UNIT_POINTS / 20.0;
const DROP_MARK_POINTS: f32 = 2.0;
const MESSAGE_TOP_POINTS: f32 = 40.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DropZone {
    Before,
    Into,
    After,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropMark {
    pub index: usize,
    pub zone: DropZone,
}

pub struct LaidOutOutliner {
    pub region: LaidOutRegion,
    pub rows: Vec<PlacedWidget>,
    pub sections: Vec<DrawnSection>,
    pub header_hidden_points: f32,
    pub name_ends: Vec<(String, f32)>,
}

pub struct OutlinerOverlays<'state> {
    pub hovered_row: Option<usize>,
    pub header: OutlinerHeaderLook<'state>,
    pub rename: Option<(&'state str, &'state TextEditing)>,
    pub value_edit: Option<(&'state str, &'state TextEditing)>,
    pub drop_mark: Option<DropMark>,
    pub box_rect: Option<PointRect>,
    pub hierarchy_spans: &'state [HierarchySpan],
}

struct RowPass<'pass, 'atlas> {
    snapshot: &'pass OutlinerSnapshot,
    view: RegionView,
    overlays: &'pass OutlinerOverlays<'pass>,
    tree_left: f32,
    tree_right: f32,
    top_offset_points: f32,
    painter: OutlinerPainter<'atlas>,
    theme: DrawnTheme,
    values: ShownRowValues,
    name_ends: Vec<(String, f32)>,
}

fn visible_row_span(view: &RegionView, total_rows: usize) -> (usize, usize) {
    let rows_height = rows_height_points(view.height_points);
    let first = ((view.scroll_y_points - 2.0) / ROW_HEIGHT_POINTS).floor().max(0.0) as usize;
    let last = ((view.scroll_y_points + rows_height) / ROW_HEIGHT_POINTS).ceil().max(0.0) as usize;

    (first.min(total_rows), last.max(first).min(total_rows))
}

const OBJECT_ICON_FAMILY: [&str; 2] = ["OUTLINER", "OB"];
const DATA_ICON_FAMILIES: [&[&str]; 2] = [&["OUTLINER", "DATA"], &["LIGHT"]];
const OBJECT_ICONS: [&str; 1] = ["OBJECT_DATA"];
const DATA_ICONS: [&str; 14] = [
    "MESH_DATA",
    "CURVE_DATA",
    "CURVES_DATA",
    "SURFACE_DATA",
    "FONT_DATA",
    "LATTICE_DATA",
    "META_DATA",
    "CAMERA_DATA",
    "POINTCLOUD_DATA",
    "VOLUME_DATA",
    "ARMATURE_DATA",
    "BONE_DATA",
    "GROUP_BONE",
    "POSE_HLT",
];
const COLLECTION_ICONS: [&str; 1] = ["OUTLINER_COLLECTION"];
const SCENE_ICONS: [&str; 3] = ["SCENE_DATA", "RENDERLAYERS", "WORLD_DATA"];

fn icon_tint_of(icon: &str) -> Rgba {
    if let Some(tagged) = collection_tag_colour(icon) {
        return tagged;
    }

    let in_family = |family: &[&str]| leads_with(icon, family, '_');

    if in_family(&OBJECT_ICON_FAMILY) || OBJECT_ICONS.contains(&icon) {
        ICON_OBJECT
    } else if DATA_ICON_FAMILIES.iter().any(|family| in_family(family)) || DATA_ICONS.contains(&icon) {
        ICON_OBJECT_DATA
    } else if COLLECTION_ICONS.contains(&icon) {
        icon_collection()
    } else if SCENE_ICONS.contains(&icon) {
        icon_scene()
    } else {
        text()
    }
}

fn name_colour_of(row: &ShownOutlinerRow) -> Rgba {
    let object_like = matches!(row.kind, OutlinerRowKind::Object | OutlinerRowKind::Bone);

    if matches!(row.kind, OutlinerRowKind::RnaProperty | OutlinerRowKind::RnaArrayElement) {
        return text_dimmed();
    }

    match (object_like, row.selected, row.active) {
        (true, true, true) => active_object_text(),
        (true, true, false) => selected_object_text(),
        (true, false, _) => text(),
        (false, _, true) => text_highlight(),
        _ if row.kind == OutlinerRowKind::DataBlockGroup && row.depth == 0 && !row.has_children => text_dimmed(),
        _ if row.users.is_some_and(|users| users.orphan) => text_dimmed(),
        _ => text(),
    }
}

pub fn column_icon_of(column: OutlinerColumn, restricted: bool) -> &'static str {
    match (column, restricted) {
        (OutlinerColumn::Exclude, true) => "CHECKBOX_DEHLT",
        (OutlinerColumn::Exclude, false) => "CHECKBOX_HLT",
        (OutlinerColumn::Selectable, true) => "RESTRICT_SELECT_ON",
        (OutlinerColumn::Selectable, false) => "RESTRICT_SELECT_OFF",
        (OutlinerColumn::Hide, true) => "HIDE_ON",
        (OutlinerColumn::Hide, false) => "HIDE_OFF",
        (OutlinerColumn::DisableInViewports, true) => "RESTRICT_VIEW_ON",
        (OutlinerColumn::DisableInViewports, false) => "RESTRICT_VIEW_OFF",
        (OutlinerColumn::DisableInRenders, true) => "RESTRICT_RENDER_ON",
        (OutlinerColumn::DisableInRenders, false) => "RESTRICT_RENDER_OFF",
        (OutlinerColumn::Holdout, true) => "HOLDOUT_ON",
        (OutlinerColumn::Holdout, false) => "HOLDOUT_OFF",
        (OutlinerColumn::IndirectOnly, true) => "INDIRECT_ONLY_ON",
        (OutlinerColumn::IndirectOnly, false) => "INDIRECT_ONLY_OFF",
    }
}

pub fn column_tooltip_of(column: OutlinerColumn, restricted: bool, kind: OutlinerRowKind) -> String {
    let title = match (column, restricted) {
        (OutlinerColumn::Exclude, _) => "Exclude from View Layer: nothing in it is drawn or can be clicked",
        (OutlinerColumn::Selectable, false) => "Disable Selection",
        (OutlinerColumn::Selectable, true) => "Enable Selection",
        (OutlinerColumn::Hide, false) => "Hide in Viewport",
        (OutlinerColumn::Hide, true) => "Show in Viewport",
        (OutlinerColumn::DisableInViewports, false) => "Disable in Viewports",
        (OutlinerColumn::DisableInViewports, true) => "Enable in Viewports",
        (OutlinerColumn::DisableInRenders, false) => "Disable in Renders",
        (OutlinerColumn::DisableInRenders, true) => "Enable in Renders",
        (OutlinerColumn::Holdout, _) => "Holdout: mask out objects in the collection from the view layer",
        (OutlinerColumn::IndirectOnly, _) => {
            "Indirect Only: objects in the collection only light others through shadows and reflections"
        }
    };
    let hint = match (kind, column) {
        (OutlinerRowKind::Collection, OutlinerColumn::Holdout | OutlinerColumn::IndirectOnly) => {
            " · ⇧-click to set the collections inside"
        }
        (OutlinerRowKind::Collection, OutlinerColumn::Exclude) => {
            " · ⌘-click to isolate the collection · ⇧-click to set the collections inside"
        }
        (OutlinerRowKind::Collection, _) => {
            " · ⌘-click to isolate the collection · ⇧-click to set everything inside · drag across rows to set each"
        }
        _ => " · ⇧-click to set its children too · drag across rows to set each",
    };

    format!("{title}{hint}")
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HierarchySpan {
    pub parent: usize,
    pub last_descendant: usize,
    pub dashed: bool,
}

struct OpenParent {
    index: usize,
    depth: u32,
    kind: OutlinerRowKind,
    has_object_child: bool,
}

fn finished_span(open: &OpenParent, last_descendant: usize) -> Option<HierarchySpan> {
    let dashed = match open.kind {
        OutlinerRowKind::Collection => false,
        OutlinerRowKind::Object if open.has_object_child => true,
        OutlinerRowKind::Bone => true,
        _ => return None,
    };

    (last_descendant > open.index).then_some(HierarchySpan { parent: open.index, last_descendant, dashed })
}

pub fn hierarchy_spans_of(rows: &[ShownOutlinerRow]) -> Vec<HierarchySpan> {
    let mut spans = Vec::new();
    let mut open_parents: Vec<OpenParent> = Vec::new();

    for (index, row) in rows.iter().enumerate() {
        while open_parents.last().is_some_and(|open| open.depth >= row.depth) {
            if let Some(open) = open_parents.pop() {
                spans.extend(finished_span(&open, index - 1));
            }
        }

        if let Some(parent) = open_parents.last_mut()
            && parent.depth + 1 == row.depth
            && row.kind == OutlinerRowKind::Object
        {
            parent.has_object_child = true;
        }
        if row.expanded && row.has_children {
            open_parents.push(OpenParent { index, depth: row.depth, kind: row.kind, has_object_child: false });
        }
    }

    while let Some(open) = open_parents.pop() {
        spans.extend(finished_span(&open, rows.len().saturating_sub(1)));
    }

    spans.sort_by_key(|span| span.parent);

    spans
}

impl RowPass<'_, '_> {
    fn row_top(&self, index: usize) -> f32 {
        row_region_top(index, self.view.scroll_y_points, self.top_offset_points, self.overlays.header.header_side)
    }

    fn push_backdrops(&mut self, first: usize, last: usize) {
        let rows = &self.snapshot.rows;

        for index in first..=last {
            let top = self.row_top(index);
            let full = PointRect::new(0.0, top, self.view.width_points, ROW_HEIGHT_POINTS);

            if index % 2 == 1 {
                self.painter.push_box(full, 0.0, row_alternate());
            }

            let Some(row) = rows.get(index) else { continue };

            let band = PointRect::new(
                HIGHLIGHT_PADDING_X_POINTS,
                top + 1.0,
                (self.view.width_points - 2.0 * HIGHLIGHT_PADDING_X_POINTS).max(0.0),
                ROW_HEIGHT_POINTS - 2.0,
            );

            let highlights = !self.snapshot.tree_selection_unsynced;

            if highlights && row.active && row.selected {
                self.painter.push_box(band, HIGHLIGHT_RADIUS_POINTS, active_highlight());
                self.painter.push_outline(band, HIGHLIGHT_RADIUS_POINTS, ACTIVE_HIGHLIGHT_OUTLINE);
            } else if highlights && row.selected {
                self.painter.push_box(band, HIGHLIGHT_RADIUS_POINTS, selected_highlight());
            }

            if self.overlays.drop_mark.is_some_and(|mark| mark.index == index) {
                continue;
            }

            if row.highlighted {
                self.painter.push_box(band, HIGHLIGHT_RADIUS_POINTS, search_match());
            } else if self.overlays.hovered_row == Some(index) {
                self.painter.push_box(band, HIGHLIGHT_RADIUS_POINTS, HOVER_HIGHLIGHT);
            }
        }
    }

    fn push_hierarchy_lines(&mut self, first: usize, last: usize) {
        for span in self.overlays.hierarchy_spans.iter().copied() {
            if span.last_descendant < first || span.parent > last {
                continue;
            }

            let Some(parent_row) = self.snapshot.rows.get(span.parent) else { continue };

            let x = row_left_points(self.tree_left, parent_row) + ICON_INSET_POINTS + 0.5 * ICON_POINTS - 1.0;
            let top = self.row_top(span.parent + 1) + HIERARCHY_LINE_PADDING_POINTS;
            let bottom = self.row_top(span.last_descendant) + ROW_HEIGHT_POINTS - HIERARCHY_LINE_PADDING_POINTS;
            let tint = collection_tag_colour(&parent_row.icon).unwrap_or(hierarchy_line());
            let colour = if parent_row.faded { Rgba { alpha: FADED_ALPHA, ..tint } } else { tint };

            if !span.dashed {
                self.painter.push_line(RegionPoint { x, y: top }, RegionPoint { x, y: bottom }, 1.0, colour);

                continue;
            }

            let mut dash_top = top;

            while dash_top < bottom {
                let dash_bottom = (dash_top + HIERARCHY_DASH_POINTS).min(bottom);

                self.painter.push_line(RegionPoint { x, y: dash_top }, RegionPoint { x, y: dash_bottom }, 1.0, colour);
                dash_top += 2.0 * HIERARCHY_DASH_POINTS;
            }
        }
    }

    fn push_row_icons(&mut self, row: &ShownOutlinerRow, top: f32, alpha: f32) {
        let left = row_left_points(self.tree_left, row);

        if row.active {
            let rect = PointRect::new(left + UNIT_POINTS, top + 1.0, UNIT_POINTS, ROW_HEIGHT_POINTS - 2.0);

            self.painter.push_box(rect, ACTIVE_ICON_RADIUS_POINTS, active_icon_back());
            self.painter.push_outline(rect, ACTIVE_ICON_RADIUS_POINTS, active_icon_border());
        }
        if shows_disclosure(row) {
            let icon = if row.expanded { "DOWNARROW_HLT" } else { "RIGHTARROW" };
            let rect = PointRect::new(left + ICON_INSET_POINTS, top + DISCLOSURE_TOP_POINTS, ICON_POINTS, ICON_POINTS);
            let tint = if self.snapshot.locks_arrows { text_dimmed() } else { text() };

            self.painter.push_icon(rect, icon, with_alpha(tint, alpha));
        }
        if !row.icon.is_empty() {
            self.painter.push_icon(
                icon_rect_at(left + UNIT_POINTS, top),
                &row.icon,
                with_alpha(icon_tint_of(&row.icon), alpha),
            );
        }
        if let Some(editing) = row.editing_mode.filter(|_| self.snapshot.columns.shows_mode) {
            let icon = if editing { "EDITMODE_HLT" } else { "DOT" };
            let tint = if editing { text_highlight() } else { text_dimmed() };

            self.painter.push_icon(icon_rect_at(0.0, top), icon, tint);
        }
        if row.warning.is_some()
            && let Some(warning_left) = warning_left_points(self.snapshot.columns)
        {
            self.painter.push_icon(icon_rect_at(warning_left, top), "ERROR", ALERT);
        }
    }

    fn push_collapsed_icons(&mut self, row: &ShownOutlinerRow, top: f32, start: f32, name_right: f32) {
        let mut x = start;

        for member in &row.collapsed_icons {
            if x + UNIT_POINTS > name_right {
                break;
            }

            let rect = PointRect::new(x, top + ICON_INSET_POINTS, ICON_POINTS, ICON_POINTS);
            let tint = if member.is_data { ICON_OBJECT_DATA } else { ICON_OBJECT };

            if member.holds_active {
                let mark = PointRect::new(
                    x,
                    top + ACTIVE_MARK_INSET_POINTS,
                    UNIT_POINTS,
                    ROW_HEIGHT_POINTS - 2.0 * ACTIVE_MARK_INSET_POINTS,
                );

                self.painter.push_framed_box(
                    mark,
                    ACTIVE_ICON_RADIUS_POINTS,
                    active_member_back(),
                    active_member_border(),
                );
            }

            self.painter.push_icon(rect, &member.icon, tint);

            if member.count > 1 {
                self.painter.push_count_overlay(rect, &member.count.to_string(), text());
            }

            let member_id = OutlinerOperator::ActivateIconMember { member: member.member.clone(), extend: false };
            let hit = PointRect::new(x, top, UNIT_POINTS, ROW_HEIGHT_POINTS);

            self.painter.push_hit(hit, member_id, WidgetKind::Button, Some(member.tooltip.clone()));

            x += UNIT_POINTS;
        }
    }

    fn push_row_content(&mut self, index: usize, row: &ShownOutlinerRow, name_right: f32) {
        let top = self.row_top(index);
        let alpha = if row.faded { FADED_ALPHA } else { 1.0 };
        let left = row_left_points(self.tree_left, row);
        let text_left = left + 2.0 * UNIT_POINTS + TEXT_GAP_POINTS;
        let name_end = text_left + UNIT_POINTS + self.painter.measure(&row.name);

        self.name_ends.push((row.id.clone(), name_end));
        self.push_row_icons(row, top, alpha);

        if let Some((renamed, editing)) = self.overlays.rename
            && renamed == row.id
        {
            let field = PointRect::new(
                text_left - 2.0,
                top + 1.0,
                (name_right - text_left).max(UNIT_POINTS),
                ROW_HEIGHT_POINTS - 2.0,
            );

            self.painter.push_text_field(field, editing, None);

            return;
        }

        let colour = with_alpha(name_colour_of(row), alpha);

        if row.collapsed_icons.is_empty() {
            self.painter.push_text_in_row(text_left, top, name_right - text_left, &row.name, colour);
            return;
        }

        let name_width = self.painter.push_measured_text(text_left, top, name_right - text_left, &row.name, colour);

        self.push_collapsed_icons(row, top, text_left + name_width + UNIT_POINTS, name_right);
    }

    fn push_row_hits(&mut self, index: usize, row: &ShownOutlinerRow) {
        let top = self.row_top(index);
        let left = row_left_points(self.tree_left, row);
        let activate = OutlinerOperator::Activate { row: row.id.clone(), flags: ActivateFlags::default() };

        self.painter.push_hit(
            PointRect::new(0.0, top, self.tree_right.max(0.0), ROW_HEIGHT_POINTS),
            activate,
            WidgetKind::Button,
            row.tooltip.clone().or_else(|| Some(row.name.clone())),
        );

        if shows_disclosure(row) {
            let tooltip = if self.snapshot.locks_arrows {
                "Every match is shown while searching"
            } else {
                "Show or hide what is inside. ⇧-click to open or close everything inside too, or drag over arrows to open or close many"
            };

            self.painter.push_hit(
                PointRect::new(left, top, UNIT_POINTS, ROW_HEIGHT_POINTS),
                OutlinerOperator::OpenClose { row: row.id.clone() },
                WidgetKind::Toggle,
                Some(tooltip.to_owned()),
            );
        }
    }

    fn push_row_columns(&mut self, index: usize, row: &ShownOutlinerRow) {
        let top = self.row_top(index);
        let width = self.view.width_points;
        let columns = self.snapshot.columns;

        for column in shown_columns(columns) {
            let Some(restricted) = row.restriction(column) else { continue };
            let Some(left) = column_left_points(columns, column, width) else { continue };

            let restrict = OutlinerOperator::Restrict { row: row.id.clone(), column, spread: RestrictionSpread::Row };
            let tooltip = column_tooltip_of(column, restricted, row.kind);

            self.place_icon_toggle(restrict, column_icon_of(column, restricted), &tooltip, RowLook::PLAIN, (left, top));
        }

        if let Some(locked) = row.locked {
            let left = lock_left_points(columns, width);
            let (icon, look, tooltip) = if locked {
                ("LOCKED", RowLook::PLAIN, "Unlock")
            } else {
                ("UNLOCKED", RowLook::PLAIN.dimmed(), "Lock against edits")
            };

            self.place_icon_toggle(
                OutlinerOperator::ToggleLock { row: row.id.clone() },
                icon,
                tooltip,
                look,
                (left, top),
            );
        }
        if let Some(users) = row.users.filter(|_| columns.shows_users) {
            let left = users_left_points(width);
            let colour = if users.orphan { ALERT } else { text_dimmed() };
            let count = users.shown_users.to_string();

            match users.fake_user {
                Some(fake_user) => {
                    let icon = if fake_user { "FAKE_USER_ON" } else { "FAKE_USER_OFF" };
                    let tooltip = match (fake_user, users.orphan) {
                        (true, _) => "Click to remove protection from deletion",
                        (false, true) => "Item has no users and will be removed.\nClick to protect from deletion",
                        (false, false) => "Click to add protection from deletion",
                    };

                    let look = if users.orphan { RowLook::PLAIN.alert(true) } else { RowLook::PLAIN.dimmed() };
                    let protect = OutlinerOperator::ToggleFakeUser { row: row.id.clone() };

                    self.place_icon_toggle(protect, icon, tooltip, look, (left, top));
                    self.painter.push_text_in_row(left + UNIT_POINTS, top, 1.5 * UNIT_POINTS, &count, colour);
                }
                None => {
                    self.painter.push_text_in_row(left + UNIT_POINTS, top, 1.5 * UNIT_POINTS, &count, colour);
                }
            }
        }
    }

    fn push_override_editable(&mut self, row: &ShownOutlinerRow, left: f32, top: f32, system_override: bool) {
        let icon = if system_override { "LIBRARY_DATA_OVERRIDE_NONEDITABLE" } else { "LIBRARY_DATA_OVERRIDE" };
        let tooltip = if system_override {
            "System override: the file needs it and it cannot be edited. Click to make it editable"
        } else {
            "Editable override. Click to make it a system override, which resets it"
        };

        let toggle = OutlinerOperator::OverrideEditableToggle { row: row.id.clone() };

        self.place_icon_toggle(toggle, icon, tooltip, RowLook::PLAIN, (left, top));
    }

    fn place_icon_toggle(
        &mut self,
        operator: OutlinerOperator,
        icon: &str,
        tooltip: &str,
        look: RowLook,
        at: (f32, f32),
    ) {
        let (left, top) = at;
        let shown = CellShown { look: Some(look.flat()), ..CellShown::described(tooltip) };
        let toggle = cell_row(CellWidget::pressed(operator.into(), "", Some(icon)), &shown);
        let paint = OutlinerRowPaint { theme: &self.theme, values: &self.values, editing: None };

        self.painter.place_row(&toggle, PointRect::new(left, top, UNIT_POINTS, ROW_HEIGHT_POINTS), &paint);
    }

    fn place_value_row(
        &mut self,
        path: &str,
        control: PropertyControl,
        shown: ShownValue,
        cell_value: (&RowValue, PointRect),
    ) {
        let (shown_value, field) = cell_value;
        let editing =
            self.overlays.value_edit.filter(|(editing_path, _)| *editing_path == path).map(|(_, editing)| editing);
        let shown_cell = CellShown { tooltip: shown_value.tooltip.clone(), look: None, enabled: shown_value.settable };
        let row = cell_row(CellWidget::field(path, "", control), &shown_cell);

        self.values.show(path, shown);

        let paint = OutlinerRowPaint { theme: &self.theme, values: &self.values, editing };

        self.painter.place_row(&row, field, &paint);
    }

    fn push_value_cell(&mut self, row: &ShownOutlinerRow, shown_value: &RowValue, cell: PointRect) {
        let room = cell.width - 2.0 * TEXT_GAP_POINTS;

        match &shown_value.shown {
            RowValueShown::OverrideEditable { system_override } => {
                self.push_override_editable(row, cell.x, cell.y, *system_override);
            }
            RowValueShown::Note { text: note, alerts } => {
                let tint = if *alerts { ALERT } else { text_dimmed() };

                self.painter.push_text_in_row(cell.x + TEXT_GAP_POINTS, cell.y, room, note, tint);
            }
            RowValueShown::Flag { path, on } => {
                let field = PointRect::new(cell.x, cell.y, UNIT_POINTS, ROW_HEIGHT_POINTS);

                self.place_value_row(path, PropertyControl::Toggle, ShownValue::Flag(*on), (shown_value, field));
            }
            RowValueShown::Typed { path, text: typed, .. } => {
                let field = PointRect::new(cell.x, cell.y + 1.0, cell.width, ROW_HEIGHT_POINTS - 2.0);

                self.place_value_row(
                    path,
                    PropertyControl::Text,
                    ShownValue::Text(typed.clone()),
                    (shown_value, field),
                );
            }
            RowValueShown::Chosen { path, chosen, options } => {
                let field = PointRect::new(cell.x, cell.y + 1.0, cell.width, ROW_HEIGHT_POINTS - 2.0);
                let control = PropertyControl::Choice { options: options.clone(), expanded: false };

                self.place_value_row(path, control, ShownValue::Choice(chosen.clone()), (shown_value, field));
            }
        }
    }

    fn push_row_value(&mut self, index: usize, row: &ShownOutlinerRow) {
        let Some(shown_value) = &row.value else { return };
        let Some(left) = value_left_points(self.snapshot.columns, self.view.width_points) else { return };

        let top = self.row_top(index);
        let cell = PointRect::new(left, top, value_column_points(self.snapshot.columns), ROW_HEIGHT_POINTS);

        self.push_value_cell(row, shown_value, cell);
    }

    fn push_drop_mark(&mut self, mark: DropMark) {
        let top = self.row_top(mark.index);
        let rect = PointRect::new(
            HIGHLIGHT_PADDING_X_POINTS,
            top,
            self.tree_right - HIGHLIGHT_PADDING_X_POINTS,
            ROW_HEIGHT_POINTS,
        );

        match mark.zone {
            DropZone::Into => self.painter.push_outline(rect, HIGHLIGHT_RADIUS_POINTS, DROP_MARK),
            DropZone::Before => {
                self.painter.push_box(PointRect::new(rect.x, rect.y, rect.width, DROP_MARK_POINTS), 0.0, DROP_MARK)
            }
            DropZone::After => self.painter.push_box(
                PointRect::new(rect.x, rect.max_y() - DROP_MARK_POINTS, rect.width, DROP_MARK_POINTS),
                0.0,
                DROP_MARK,
            ),
        }
    }

    fn push_message(&mut self) {
        let (title, detail) = match (&self.snapshot.display.arrives, &self.snapshot.message) {
            (Some(arrives), _) => (format!("{} arrives in {arrives}", self.snapshot.display.title), String::new()),
            (None, Some(message)) => (message.title.clone(), message.detail.clone()),
            (None, None) => return,
        };
        let room = self.view.width_points - 4.0 * TEXT_GAP_POINTS;
        let top = rows_top_points(self.overlays.header.header_side) + MESSAGE_TOP_POINTS;

        for (line, (text, colour)) in [(title, text_highlight()), (detail, text_dimmed())].into_iter().enumerate() {
            let width = self.painter.measure(&text).min(room);
            let left = ((self.view.width_points - width) / 2.0).max(2.0 * TEXT_GAP_POINTS);

            self.painter.push_text_in_row(left, top + line as f32 * ROW_HEIGHT_POINTS, room, &text, colour);
        }
    }

    fn push_footnote(&mut self) {
        let Some(footnote) = &self.snapshot.footnote else { return };

        let top = self.row_top(self.snapshot.rows.len());
        let room = self.tree_right - 2.0 * TEXT_GAP_POINTS;

        self.painter.push_text_in_row(2.0 * TEXT_GAP_POINTS, top, room, footnote, text_dimmed());
    }
}

pub fn lay_out_outliner(
    snapshot: &OutlinerSnapshot,
    view: RegionView,
    overlays: &OutlinerOverlays<'_>,
    atlas: &mut TextMeasure,
    reused_hits: Option<HitList>,
    kept_header: &mut KeptHeader,
) -> LaidOutOutliner {
    let row_count = snapshot.rows.len();
    let top_offset = top_offset_points(atlas.pixels_per_point());
    let (first, last) = visible_row_span(&view, row_count);
    let columns = snapshot.columns;
    let tree_right = tree_right_points(columns, view.width_points);
    let lock_room = if snapshot.rows[first..last].iter().any(|row| row.locked.is_some()) { UNIT_POINTS } else { 0.0 };
    let name_right = tree_right - lock_room - if tree_right < view.width_points { UNIT_POINTS - 1.0 } else { 0.0 };
    let records_hits = reused_hits.is_none();
    let painter = OutlinerPainter::new(
        DrawList { background: Some(background()), items: Vec::with_capacity(10 * (last - first) + 48) },
        reused_hits.unwrap_or_else(|| HitList { targets: Store::with_capacity(4 * (last - first) + 16) }),
        records_hits,
        atlas,
    );
    let mut pass = RowPass {
        snapshot,
        view,
        overlays,
        tree_left: tree_left_points(snapshot),
        tree_right,
        top_offset_points: top_offset,
        painter,
        theme: default_theme(),
        values: ShownRowValues::default(),
        name_ends: Vec::with_capacity(last - first),
    };
    let rows_top = rows_top_points(overlays.header.header_side);
    let rows_area = PointRect::new(0.0, rows_top, view.width_points, rows_height_points(view.height_points));

    pass.painter.push_clip(rows_area);
    pass.push_backdrops(first, last);
    pass.painter.push_clip(PointRect::new(0.0, rows_top, tree_right + 1.0, rows_area.height));
    pass.push_hierarchy_lines(first, last);

    let mut placed_rows: Vec<PlacedWidget> = if records_hits {
        snapshot.rows[first..last]
            .iter()
            .map(|row| PlacedWidget {
                control_id: OutlinerOperator::Activate { row: row.id.clone(), flags: ActivateFlags::default() }
                    .operator_id(),
                reads: row.reads.clone(),
                ..PlacedWidget::default()
            })
            .collect()
    } else {
        Vec::new()
    };

    for index in first..last {
        let row = &snapshot.rows[index];
        let from = pass.painter.placed_lengths();

        pass.push_row_hits(index, row);
        pass.push_row_content(index, row, name_right);

        if let Some(placed) = placed_rows.get_mut(index - first) {
            pass.painter.note_ranges(placed, from);
        }
    }

    if last == row_count {
        pass.push_footnote();
    }
    if let Some(mark) = overlays.drop_mark.filter(|mark| mark.index >= first && mark.index < last) {
        pass.push_drop_mark(mark);
    }

    pass.painter.pop_clip();
    for index in first..last {
        let from = pass.painter.placed_lengths();

        pass.push_row_columns(index, &snapshot.rows[index]);
        pass.push_row_value(index, &snapshot.rows[index]);

        if let Some(placed) = placed_rows.get_mut(index - first) {
            pass.painter.note_ranges(placed, from);
        }
    }

    if let Some(box_rect) = overlays.box_rect {
        pass.painter.push_box(box_rect, 0.0, BOX_FILL);
        pass.painter.push_outline(box_rect, 0.0, DROP_MARK);
    }
    if row_count == 0 {
        pass.push_message();
    }

    pass.painter.pop_clip();

    let name_ends = std::mem::take(&mut pass.name_ends);
    let mut painter = pass.painter;

    painter.cut_section(RegionType::Window);

    let laid_header = lay_out_header(&mut painter, snapshot, view, &overlays.header, kept_header);

    if let Some(filter) = laid_header.filter.filter(|_| overlays.header.popover_open) {
        let shown = (view.width_points, view.height_points);
        let popover = popover_rect(filter, snapshot.filter_entries.len(), shown, overlays.header.header_side);

        lay_out_popover(&mut painter, snapshot, &overlays.header, popover);
    }

    painter.cut_section(RegionType::Header);

    let footnote_rows = usize::from(snapshot.footnote.is_some());
    let draw = std::mem::take(&mut painter.draw);
    let hits = std::mem::take(&mut painter.hits);
    let sections = painter.into_sections();

    LaidOutOutliner {
        region: LaidOutRegion {
            draw,
            hits,
            content_height_points: content_height_points(row_count + footnote_rows, top_offset),
        },
        rows: placed_rows,
        sections,
        header_hidden_points: laid_header.hidden_points,
        name_ends,
    }
}

#[cfg(test)]
mod tests {

    use super::HierarchySpan;
    use super::hierarchy_spans_of;
    use crate::outliner::outliner_snapshot::{OutlinerRowKind, ShownOutlinerRow};

    fn row(depth: u32, kind: OutlinerRowKind, expanded: bool, has_children: bool) -> ShownOutlinerRow {
        ShownOutlinerRow { depth, kind, expanded, has_children, ..ShownOutlinerRow::default() }
    }

    #[test]
    fn hierarchy_lines_follow_the_reference_rules() {
        let rows = vec![
            row(0, OutlinerRowKind::SceneCollection, true, true),
            row(1, OutlinerRowKind::Collection, true, true),
            row(2, OutlinerRowKind::Object, true, true),
            row(3, OutlinerRowKind::ObjectData, false, false),
            row(2, OutlinerRowKind::Object, true, true),
            row(3, OutlinerRowKind::Object, true, true),
            row(4, OutlinerRowKind::ObjectData, false, false),
            row(1, OutlinerRowKind::Object, false, false),
        ];

        assert_eq!(
            hierarchy_spans_of(&rows),
            vec![
                HierarchySpan { parent: 1, last_descendant: 6, dashed: false },
                HierarchySpan { parent: 4, last_descendant: 6, dashed: true },
            ]
        );
    }
}
