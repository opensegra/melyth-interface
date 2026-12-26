use crate::data_browsers::spreadsheet_commands::{SpreadsheetCommand, SpreadsheetFilterEdit};
use crate::data_browsers::spreadsheet_snapshot::{
    SpreadsheetCell, SpreadsheetCellShown, SpreadsheetColumnShape, SpreadsheetDatasetRow, SpreadsheetFilterOperation,
    SpreadsheetFilterShown, SpreadsheetLoadedRows, SpreadsheetObject, SpreadsheetSnapshot,
};
use crate::hit_path::region_event::RegionCommand;
use crate::view_state::spreadsheet_view_settings::SpreadsheetViewSettings;
use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::geometry::mesh_spreadsheet::{MeshSpreadsheet, StrokeLayerCounts};
use melyth_action_values::geometry::spreadsheet_cell_text::SpreadsheetCellTooltip;
use melyth_action_values::geometry::spreadsheet_columns::{ColumnValues, MixedCell, SpreadsheetColumn};
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_actions::node_operations::mesh_spreadsheet::MeshDomain;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_engine_session::spreadsheet_fetch::SpreadsheetFetch;
use melyth_foundation::names::variant_names::named_variant;
use melyth_foundation::names::variant_names::variant_name_or_empty;
use melyth_screen_values::workspace::spreadsheet_column_layout::{
    SpreadsheetColumn as LayoutColumn, SpreadsheetColumnLayout, SpreadsheetColumnPlacement,
};
use melyth_screen_values::workspace::spreadsheet_filter_rule::SpreadsheetFilterRule;
use std::collections::BTreeMap;
use std::ops::Range;

pub const NARROWEST_COLUMN_POINTS: f64 = 20.0;

pub const BUNDLE_KEY_PREFIX: &str = "bundle_key:";

pub const BUNDLE_KEY_SEPARATOR: char = '\u{1f}';

const STROKE_POINT_PREFIX: &str = "stroke_point:";
const STROKE_PREFIX: &str = "stroke:";
const BYTE_COLOUR_HEADING: &str = "Byte Color (sRGB encoded):";

struct SpreadsheetPage {
    rows: usize,
    total_rows: usize,
    first_row: usize,
    row_indices: Option<Vec<u32>>,
    columns: Vec<SpreadsheetColumn>,
    counts: BTreeMap<String, usize>,
    bundle_keys: Vec<Vec<String>>,
    stroke_layers: Vec<StrokeLayerCounts>,
}

fn domain_identifier(domain: MeshDomain) -> String {
    match domain {
        MeshDomain::StrokePoint { layer } => format!("{STROKE_POINT_PREFIX}{layer}"),
        MeshDomain::Stroke { layer } => format!("{STROKE_PREFIX}{layer}"),
        _ => variant_name_or_empty(&domain),
    }
}

fn domain_of_identifier(identifier: &str) -> Option<MeshDomain> {
    if let Some(layer) = identifier.strip_prefix(STROKE_POINT_PREFIX) {
        return layer.parse().ok().map(|layer| MeshDomain::StrokePoint { layer });
    }

    if let Some(layer) = identifier.strip_prefix(STROKE_PREFIX) {
        return layer.parse().ok().map(|layer| MeshDomain::Stroke { layer });
    }

    named_variant(identifier)
}

fn page_of(sheet: &MeshSpreadsheet) -> SpreadsheetPage {
    let counts = sheet
        .counts
        .as_ref()
        .map(|counts| {
            [
                ("point", counts.point),
                ("edge", counts.edge),
                ("face", counts.face),
                ("corner", counts.corner),
                ("point_cloud", counts.point_cloud),
                ("control_point", counts.control_point),
                ("spline", counts.spline),
                ("instance", counts.instance),
                ("bundle", counts.bundle),
            ]
            .into_iter()
            .filter(|(domain, count)| *count > 0 || !matches!(*domain, "instance" | "bundle"))
            .map(|(domain, count)| (domain.to_owned(), count))
            .collect()
        })
        .unwrap_or_default();

    SpreadsheetPage {
        rows: sheet.rows,
        total_rows: sheet.total_rows,
        first_row: sheet.first_row,
        row_indices: sheet.row_indices.clone(),
        columns: sheet.columns.clone(),
        counts,
        bundle_keys: sheet.bundle_keys.iter().map(|key| key.path.clone()).collect(),
        stroke_layers: sheet.stroke_layers.clone(),
    }
}

pub fn spreadsheet_fetch(part: u64, settings: &SpreadsheetViewSettings, wanted_rows: Range<usize>) -> SpreadsheetFetch {
    let rule_filters = match settings.uses_filter {
        true => settings.filter_rules.iter().filter_map(SpreadsheetFilterRule::row_filter).collect(),
        false => Vec::new(),
    };

    SpreadsheetFetch {
        part: PartId(part),
        domain: settings.domain,
        shows_internal: settings.shows_internal_attributes,
        selected_only: settings.shows_only_selected,
        evaluation: settings.evaluation,
        bundle_path: if settings.domain == MeshDomain::Bundle { settings.bundle_path.clone() } else { Vec::new() },
        rule_filters,
        wanted_rows,
    }
}

pub fn numbers_cell(texts: Vec<String>, tooltip: Option<String>) -> SpreadsheetCell {
    SpreadsheetCell { shown: SpreadsheetCellShown::Numbers(texts), tooltip }
}

pub fn mixed_cell(cell: &MixedCell) -> SpreadsheetCellShown {
    match cell {
        MixedCell::Number(number) => SpreadsheetCellShown::Numbers(vec![format!("{number:.3}")]),
        MixedCell::Whole(number) => SpreadsheetCellShown::Numbers(vec![number.to_string()]),
        MixedCell::Flag(flag) => SpreadsheetCellShown::Flag(*flag),
        MixedCell::Numbers(numbers) => {
            SpreadsheetCellShown::Numbers(numbers.iter().map(|number| format!("{number:.3}")).collect())
        }
        MixedCell::Text(text) | MixedCell::Name(text) => SpreadsheetCellShown::Text(text.clone()),
        MixedCell::Undrawable => SpreadsheetCellShown::Ellipsis,
    }
}

pub fn tooltip_text(tooltip: SpreadsheetCellTooltip) -> String {
    match tooltip {
        SpreadsheetCellTooltip::ByteColor { bytes } => format!("{BYTE_COLOUR_HEADING}\n{bytes}"),
        SpreadsheetCellTooltip::Matrix { rows } => rows,
    }
}

pub fn cell_of(column: &SpreadsheetColumn, offset: usize) -> SpreadsheetCell {
    let tooltip = column.tooltip(offset).map(tooltip_text);
    let shown = match &column.values {
        ColumnValues::Bool(flags) => flags.get(offset).map(|flag| SpreadsheetCellShown::Flag(*flag)),
        ColumnValues::String(texts) => texts.get(offset).map(|text| SpreadsheetCellShown::Text(text.clone())),
        ColumnValues::Float4x4(matrices) => matrices.get(offset).map(|_| SpreadsheetCellShown::Ellipsis),
        ColumnValues::Mixed(cells) => cells.get(offset).map(mixed_cell),
        _ => column.texts(offset).map(SpreadsheetCellShown::Numbers),
    };

    match shown {
        Some(SpreadsheetCellShown::Numbers(texts)) => numbers_cell(texts, tooltip),
        Some(shown) => SpreadsheetCell { shown, tooltip },
        None => SpreadsheetCell { shown: SpreadsheetCellShown::Empty, tooltip: None },
    }
}

pub fn is_decimal(column: &SpreadsheetColumn) -> bool {
    matches!(
        column.values,
        ColumnValues::Float(_)
            | ColumnValues::Float2(_)
            | ColumnValues::Float3(_)
            | ColumnValues::Float4(_)
            | ColumnValues::Color(_)
            | ColumnValues::ByteColor(_)
            | ColumnValues::Float4x4(_)
    )
}

pub fn domain_dataset(
    domain: MeshDomain,
    icon: &str,
    depth: u32,
    settings: &SpreadsheetViewSettings,
    counts: &BTreeMap<String, usize>,
) -> SpreadsheetDatasetRow {
    let identifier = domain_identifier(domain);

    SpreadsheetDatasetRow {
        count: Some(counts.get(&identifier).copied().unwrap_or(0)),
        id: Some(identifier),
        label: domain.title().to_owned(),
        icon: icon.to_owned(),
        depth,
        active: settings.domain == domain && domain != MeshDomain::Bundle,
        enabled: true,
        tooltip: None,
    }
}

pub fn label_dataset(label: &str, icon: &str, depth: u32, active: bool) -> SpreadsheetDatasetRow {
    SpreadsheetDatasetRow {
        id: None,
        label: label.to_owned(),
        icon: icon.to_owned(),
        depth,
        count: None,
        active,
        enabled: true,
        tooltip: None,
    }
}

pub fn arriving_dataset(label: &str, icon: &str, arrives: &str) -> SpreadsheetDatasetRow {
    SpreadsheetDatasetRow {
        enabled: false,
        tooltip: Some(format!("Arrives with {arrives}")),
        ..label_dataset(label, icon, 0, false)
    }
}

pub fn component_dataset(label: &str, icon: &str, present: bool) -> SpreadsheetDatasetRow {
    SpreadsheetDatasetRow { enabled: present, ..label_dataset(label, icon, 0, false) }
}

fn stroke_datasets(settings: &SpreadsheetViewSettings, layers: &[StrokeLayerCounts]) -> Vec<SpreadsheetDatasetRow> {
    let mut datasets = vec![component_dataset("Grease Pencil", "OUTLINER_DATA_GREASEPENCIL", !layers.is_empty())];

    if layers.is_empty() {
        return datasets;
    }

    let counted = |domain: MeshDomain, icon: &str, depth: u32, count: usize| SpreadsheetDatasetRow {
        count: Some(count),
        ..domain_dataset(domain, icon, depth, settings, &BTreeMap::new())
    };

    datasets.push(counted(MeshDomain::StrokeLayer, "OUTLINER_DATA_GP_LAYER", 1, layers.len()));

    for (layer, counts) in layers.iter().enumerate() {
        datasets.extend([
            label_dataset(&counts.name, "CURVE_DATA", 2, false),
            counted(MeshDomain::StrokePoint { layer }, "CURVE_BEZCIRCLE", 3, counts.points),
            counted(MeshDomain::Stroke { layer }, "CURVE_PATH", 3, counts.strokes),
        ]);
    }

    datasets
}

fn spreadsheet_datasets(settings: &SpreadsheetViewSettings, page: &SpreadsheetPage) -> Vec<SpreadsheetDatasetRow> {
    let counts = &page.counts;
    let holds = |domain: MeshDomain| counts.get(&domain_identifier(domain)).is_some_and(|count| *count > 0);
    let bundle_count = counts.get("bundle").copied().unwrap_or(0);
    let holds_mesh = holds(MeshDomain::Point);
    let holds_curves = holds(MeshDomain::ControlPoint);
    let holds_points = holds(MeshDomain::PointCloud);
    let holds_instances = holds(MeshDomain::Instance);
    let mut datasets = vec![
        label_dataset("Geometry", "DOWNARROW_HLT", 0, false),
        label_dataset("(Geometry)", "GEOMETRY_NODES", 0, true),
        label_dataset("Domain", "DOWNARROW_HLT", 0, false),
        component_dataset("Mesh", "MESH_DATA", holds_mesh),
    ];

    if holds_mesh {
        datasets.extend([
            domain_dataset(MeshDomain::Point, "VERTEXSEL", 1, settings, counts),
            domain_dataset(MeshDomain::Edge, "EDGESEL", 1, settings, counts),
            domain_dataset(MeshDomain::Face, "FACESEL", 1, settings, counts),
            domain_dataset(MeshDomain::Corner, "FACE_CORNER", 1, settings, counts),
        ]);
    }

    datasets.push(component_dataset("Curve", "CURVE_DATA", holds_curves));

    if holds_curves {
        datasets.extend([
            domain_dataset(MeshDomain::ControlPoint, "CURVE_BEZCIRCLE", 1, settings, counts),
            domain_dataset(MeshDomain::Spline, "CURVE_PATH", 1, settings, counts),
        ]);
    }

    datasets.extend(stroke_datasets(settings, &page.stroke_layers));
    datasets.push(component_dataset("Point Cloud", "POINTCLOUD_DATA", holds_points));

    if holds_points {
        datasets.push(domain_dataset(MeshDomain::PointCloud, "POINTCLOUD_POINT", 1, settings, counts));
    }

    datasets.push(arriving_dataset("Volume Grids", "VOLUME_DATA", "#155"));

    let instances = domain_dataset(MeshDomain::Instance, "EMPTY_AXIS", 0, settings, counts);

    datasets.push(SpreadsheetDatasetRow {
        count: instances.count.filter(|_| holds_instances),
        enabled: holds_instances,
        ..instances
    });
    datasets.push(SpreadsheetDatasetRow {
        enabled: bundle_count > 0,
        active: settings.domain == MeshDomain::Bundle && settings.bundle_path.is_empty(),
        ..domain_dataset(MeshDomain::Bundle, "PACKAGE", 0, settings, counts)
    });

    datasets.extend(page.bundle_keys.iter().map(|path| SpreadsheetDatasetRow {
        id: Some(format!("{BUNDLE_KEY_PREFIX}{}", path.join(&BUNDLE_KEY_SEPARATOR.to_string()))),
        label: path.last().cloned().unwrap_or_default(),
        icon: "DOT".to_owned(),
        depth: u32::try_from(path.len()).unwrap_or(u32::MAX),
        count: None,
        active: settings.domain == MeshDomain::Bundle && settings.bundle_path == *path,
        enabled: true,
        tooltip: None,
    }));

    datasets
}

pub fn shown_filters(settings: &SpreadsheetViewSettings, columns: &[SpreadsheetColumn]) -> Vec<SpreadsheetFilterShown> {
    settings
        .filter_rules
        .iter()
        .map(|rule| {
            let column = columns.iter().find(|column| column.name == rule.column);

            SpreadsheetFilterShown {
                column: rule.column.clone(),
                operation: SpreadsheetFilterOperation::of_identifier(&rule.operation).unwrap_or_default(),
                values: rule.values.clone(),
                threshold: rule.threshold,
                enabled: rule.is_enabled,
                expanded: rule.is_expanded,
                column_found: column.is_some(),
                is_flag: column.is_some_and(|column| matches!(column.values, ColumnValues::Bool(_))),
                is_decimal: column.is_some_and(is_decimal),
            }
        })
        .collect()
}

pub fn domain_key(settings: &SpreadsheetViewSettings) -> String {
    match settings.domain {
        MeshDomain::StrokePoint { .. } => STROKE_POINT_PREFIX.to_owned(),
        MeshDomain::Stroke { .. } => STROKE_PREFIX.to_owned(),
        _ => domain_identifier(settings.domain),
    }
}

pub fn column_placements(
    settings: &SpreadsheetViewSettings,
    columns: &[SpreadsheetColumn],
) -> Vec<SpreadsheetColumnPlacement> {
    let key = domain_key(settings);
    let layout_columns: Vec<LayoutColumn> = columns
        .iter()
        .map(|column| LayoutColumn { name: column.name.clone(), automatic_width: column.automatic_width() })
        .collect();
    let stored_widths = settings.column_widths.get(&key).cloned().unwrap_or_default();
    let stored_order = settings.column_orders.get(&key).cloned().unwrap_or_default();

    SpreadsheetColumnLayout::resolved(&layout_columns, &stored_widths, &stored_order)
}

fn loaded_rows(pages: &[SpreadsheetPage], placements: &[SpreadsheetColumnPlacement]) -> SpreadsheetLoadedRows {
    let first_row = pages.first().map_or(0, |page| page.first_row);
    let mut loaded = SpreadsheetLoadedRows {
        first_row,
        row_labels: Vec::new(),
        cells_by_column: vec![Vec::new(); placements.len()],
    };

    for page in pages {
        let row_count = page.columns.first().map_or(0, SpreadsheetColumn::row_count);
        let page_first = u32::try_from(page.first_row).unwrap_or(u32::MAX);

        loaded.row_labels.extend((0..row_count).map(|offset| {
            let fallback = page_first.saturating_add(u32::try_from(offset).unwrap_or(u32::MAX));

            page.row_indices.as_ref().and_then(|indices| indices.get(offset).copied()).unwrap_or(fallback)
        }));

        for (shown, placement) in loaded.cells_by_column.iter_mut().zip(placements) {
            let Some(column) = page.columns.get(placement.engine_index) else { continue };

            shown.extend((0..row_count).map(|offset| cell_of(column, offset)));
        }
    }

    loaded
}

pub fn shown_spreadsheet_part(engine: &dyn SnapshotReads, settings: &SpreadsheetViewSettings) -> Option<u64> {
    let active = engine.active_part();
    let kept = settings.shown_part.filter(|part| engine.object_row_facts(PartId(*part)).is_some());

    match settings.is_pinned {
        true => kept,
        false => active.map(|part| part.0),
    }
}

pub const SPREADSHEET_READ_FIELDS: [DataField; 5] =
    [DataField::Name, DataField::Mesh, DataField::ObjectData, DataField::Modifiers, DataField::Selection];

pub fn spreadsheet_snapshot(
    engine: &dyn SnapshotReads,
    settings: &SpreadsheetViewSettings,
    wanted_rows: Range<usize>,
) -> SpreadsheetSnapshot {
    let part = settings.shown_part.filter(|part| engine.object_row_facts(PartId(*part)).is_some());

    let mut snapshot = SpreadsheetSnapshot {
        evaluation: settings.evaluation,
        shows_only_selected: settings.shows_only_selected,
        shows_internal_attributes: settings.shows_internal_attributes,
        uses_filter: settings.uses_filter,
        shows_datasets: settings.shows_datasets,
        shows_filters_panel: settings.shows_filters_panel,
        is_pinned: settings.is_pinned,
        ..SpreadsheetSnapshot::default()
    };
    let Some(part) = part else {
        snapshot.filters = shown_filters(settings, &[]);

        return snapshot;
    };

    snapshot.reads = SPREADSHEET_READ_FIELDS.iter().map(|field| DataKey::of(part, *field)).collect();
    snapshot.selection_filter_available = selection_filter_available(engine, part);
    snapshot.object = engine
        .object_facts(PartId(part))
        .map(|found| SpreadsheetObject { name: found.name, icon: "OBJECT_DATA".to_owned() });

    let fetch = spreadsheet_fetch(part, settings, wanted_rows);
    let Some(fetched) = engine.spreadsheet(&fetch) else { return snapshot };

    let probe = page_of(&fetched.probe);
    let counted = fetched.counted.as_ref().map(page_of);
    let rows = counted.as_ref().map_or(probe.rows, |page| page.rows);
    let pages: Vec<SpreadsheetPage> = fetched.pages.iter().map(page_of).collect();
    let placements = column_placements(settings, &probe.columns);

    snapshot.engine_columns = probe.columns.iter().map(|column| (column.name.clone(), column.width())).collect();
    snapshot.datasets = spreadsheet_datasets(settings, &probe);
    snapshot.columns = placements
        .iter()
        .map(|placement| SpreadsheetColumnShape {
            name: placement.name.clone(),
            width_points: placement.width_points as f32,
            components: probe.columns.get(placement.engine_index).map_or(1, SpreadsheetColumn::width),
        })
        .collect();
    snapshot.total_rows = rows;
    snapshot.unfiltered_rows = counted
        .as_ref()
        .filter(|page| page.row_indices.is_some() || page.rows != page.total_rows)
        .map(|page| page.total_rows);
    snapshot.loaded = loaded_rows(&pages, &placements);
    snapshot.filters = shown_filters(settings, &probe.columns);

    snapshot
}

pub fn selection_filter_available(engine: &dyn SnapshotReads, part: u64) -> bool {
    let part = PartId(part);
    let Some(found) = engine.object_facts(part) else {
        return false;
    };

    let editing = engine.edited_parts().contains(&part);
    let sculpting_curves = engine.curves_sculpted_parts().contains(&part);

    match found.kind {
        ObjectKind::Mesh | ObjectKind::PointCloud { .. } => editing,
        ObjectKind::HairCurves { .. } => editing || sculpting_curves,
        _ => false,
    }
}

pub enum ChosenDataset {
    Bundle(Vec<String>),
    Domain(MeshDomain),
}

pub fn parse_dataset(id: &str) -> Option<ChosenDataset> {
    match id.strip_prefix(BUNDLE_KEY_PREFIX) {
        Some(joined) => Some(ChosenDataset::Bundle(joined.split(BUNDLE_KEY_SEPARATOR).map(str::to_owned).collect())),
        None => domain_of_identifier(id).map(ChosenDataset::Domain),
    }
}

pub fn choose_dataset(settings: &mut SpreadsheetViewSettings, id: &str) -> bool {
    let domain = match parse_dataset(id) {
        Some(ChosenDataset::Bundle(path)) => {
            settings.domain = MeshDomain::Bundle;
            settings.bundle_path = path;

            return true;
        }
        Some(ChosenDataset::Domain(domain)) => domain,
        None => return false,
    };

    settings.domain = domain;
    settings.bundle_path.clear();

    true
}

pub fn add_row_filter(settings: &mut SpreadsheetViewSettings, shown: &SpreadsheetSnapshot) {
    let mut rule = SpreadsheetFilterRule::new(&format!("filter.{}", settings.next_filter_number));

    settings.next_filter_number += 1;
    if let Some((name, width)) = shown.engine_columns.first() {
        rule.column = name.clone();
        rule.values = vec![0.0; (*width).max(1)];
    }

    settings.filter_rules.push(rule);
}

pub fn edit_row_filter(settings: &mut SpreadsheetViewSettings, index: usize, edit: SpreadsheetFilterEdit) -> bool {
    let Some(rule) = settings.filter_rules.get_mut(index) else { return false };

    match edit {
        SpreadsheetFilterEdit::Enabled(enabled) => rule.is_enabled = enabled,
        SpreadsheetFilterEdit::Expanded(expanded) => rule.is_expanded = expanded,
        SpreadsheetFilterEdit::Column(column) => rule.column = column,
        SpreadsheetFilterEdit::Operation(operation) => rule.operation = operation.identifier().to_owned(),
        SpreadsheetFilterEdit::Value { component, number } => {
            if rule.values.len() <= component {
                rule.values.resize(component + 1, 0.0);
            }

            rule.values[component] = number;
        }
        SpreadsheetFilterEdit::Threshold(threshold) => rule.threshold = threshold.max(0.0),
    }

    true
}

pub fn apply_spreadsheet_command(
    settings: &mut SpreadsheetViewSettings,
    shown: &SpreadsheetSnapshot,
    command: &RegionCommand,
) -> bool {
    let Some(command) = SpreadsheetCommand::of_region_command(command) else { return false };

    let key = domain_key(settings);

    match command {
        SpreadsheetCommand::ChooseDataset { id } => return choose_dataset(settings, &id),
        SpreadsheetCommand::TogglePin => settings.is_pinned = !settings.is_pinned && settings.shown_part.is_some(),
        SpreadsheetCommand::SetEvaluation(evaluation) => settings.evaluation = evaluation,
        SpreadsheetCommand::SetSelectedOnly(shown) => settings.shows_only_selected = shown,
        SpreadsheetCommand::SetUseFilter(used) => settings.uses_filter = used,
        SpreadsheetCommand::SetShowsInternalAttributes(shown) => settings.shows_internal_attributes = shown,
        SpreadsheetCommand::AddRowFilter => add_row_filter(settings, shown),
        SpreadsheetCommand::RemoveRowFilter { index } => {
            if index >= settings.filter_rules.len() {
                return false;
            }

            settings.filter_rules.remove(index);
        }
        SpreadsheetCommand::EditRowFilter { index, edit } => return edit_row_filter(settings, index, edit),
        SpreadsheetCommand::SetColumnWidth { name, width_points } => {
            if width_points < NARROWEST_COLUMN_POINTS {
                return false;
            }

            settings.column_widths.entry(key).or_default().insert(name, width_points);
        }
        SpreadsheetCommand::MoveColumn { name, target } => {
            let shown_names: Vec<String> = shown.columns.iter().map(|column| column.name.clone()).collect();
            let order = SpreadsheetColumnLayout::moved(&name, target, &shown_names);

            settings.column_orders.insert(key, order);
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page_with(counts: &[(&str, usize)]) -> SpreadsheetPage {
        SpreadsheetPage {
            rows: 0,
            total_rows: 0,
            first_row: 0,
            row_indices: None,
            columns: Vec::new(),
            counts: counts.iter().map(|(domain, count)| ((*domain).to_owned(), *count)).collect(),
            bundle_keys: Vec::new(),
            stroke_layers: Vec::new(),
        }
    }

    fn listed(rows: &[SpreadsheetDatasetRow]) -> Vec<(String, Option<usize>, bool)> {
        rows.iter().map(|row| (row.label.clone(), row.count, row.enabled)).collect()
    }

    #[test]
    fn a_mesh_lists_only_its_own_domains_under_greyed_component_headings_in_reference_order() {
        let cube = page_with(&[
            ("point", 8),
            ("edge", 12),
            ("face", 6),
            ("corner", 24),
            ("point_cloud", 0),
            ("control_point", 0),
            ("spline", 0),
        ]);
        let rows = spreadsheet_datasets(&SpreadsheetViewSettings::default(), &cube);
        let owned = |label: &str, count: Option<usize>, enabled: bool| (label.to_owned(), count, enabled);

        assert_eq!(
            listed(&rows)[3..],
            [
                owned("Mesh", None, true),
                owned("Vertex", Some(8), true),
                owned("Edge", Some(12), true),
                owned("Face", Some(6), true),
                owned("Face Corner", Some(24), true),
                owned("Curve", None, false),
                owned("Grease Pencil", None, false),
                owned("Point Cloud", None, false),
                owned("Volume Grids", None, false),
                owned("Instances", None, false),
                owned("Bundle", Some(0), false),
            ]
        );
    }

    #[test]
    fn curves_list_their_domains_and_the_mesh_heading_greys() {
        let curve = page_with(&[("control_point", 12), ("spline", 1)]);
        let rows = spreadsheet_datasets(&SpreadsheetViewSettings::default(), &curve);
        let labels: Vec<&str> = rows.iter().map(|row| row.label.as_str()).collect();

        assert!(!labels.contains(&"Vertex"));
        assert_eq!(labels[3..7], ["Mesh", "Curve", "Control Point", "Spline"]);
        assert!(rows.iter().find(|row| row.label == "Mesh").is_some_and(|row| !row.enabled));
    }

    #[test]
    fn stroke_layers_list_their_points_and_strokes_and_can_be_chosen() {
        let layer =
            |name: &str, points: usize, strokes: usize| StrokeLayerCounts { name: name.to_owned(), points, strokes };
        let page =
            SpreadsheetPage { stroke_layers: vec![layer("Color", 0, 0), layer("Lines", 5, 2)], ..page_with(&[]) };
        let mut settings = SpreadsheetViewSettings::default();
        let rows = spreadsheet_datasets(&settings, &page);
        let start = rows.iter().position(|row| row.label == "Grease Pencil").unwrap_or_default();
        let shown: Vec<(&str, Option<usize>, u32)> =
            rows[start..start + 8].iter().map(|row| (row.label.as_str(), row.count, row.depth)).collect();

        assert_eq!(
            shown,
            [
                ("Grease Pencil", None, 0),
                ("Layer", Some(2), 1),
                ("Color", None, 2),
                ("Control Point", Some(0), 3),
                ("Spline", Some(0), 3),
                ("Lines", None, 2),
                ("Control Point", Some(5), 3),
                ("Spline", Some(2), 3),
            ]
        );

        let points = rows[start + 6].id.clone().unwrap_or_default();

        assert!(choose_dataset(&mut settings, &points));
        assert_eq!(settings.domain, MeshDomain::StrokePoint { layer: 1 });
        assert!(spreadsheet_datasets(&settings, &page)[start + 6].active);
        assert!(!spreadsheet_datasets(&settings, &page)[start + 3].active);
    }
}
