use melyth_application::engine_connection::connect_application_engine;
use std::collections::BTreeSet;
use std::path::PathBuf;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::io::export::property::PropertyKind;
use melyth_actions::interface::InterfaceAction;
use melyth_application::action_composition::apply_action;
use melyth_document_tools::history::execute::Source;
use melyth_document_tools::model::project_assembly::ProjectAssembly;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_hosting::interface_region_content::melyth_region_properties::melyth_region_content::properties_content_of;
use melyth_interface::panels::content_panels::rooted_row_path;
use melyth_interface::panels::properties_content::PropertiesContent;
use melyth_interface::panels::property_definitions::property_definition;
use melyth_interface::region::live_property_reading::{live_property_of, parse_engine_path};
use melyth_interface::region::property_press::property_action_of;
use melyth_interface::tree::interface_node::InterfaceNodeKind;
use melyth_interface::tree::interface_tree::InterfaceTree;
use melyth_interface::tree::node_id::TreePartId;
use melyth_interface::tree::node_rect::TreeNodeRect;
use melyth_interface::tree::paint_instance::PaintInstance;
use melyth_interface::tree::widget_content::WidgetContent;
use melyth_io_formats::project_core::project_package::read_project_package::{
    read_project_package, remove_project_package,
};
use melyth_io_formats::project_core::project_package::write_staging::write_project_package;
use melyth_actions::operator_ids::Action;
use melyth_operators::action_context::ActionContext;
use melyth_engine_session::property_reading::PropertyReading;
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_core::Engine;
use melyth_operators::select_core::engine::engine_reads::EngineReads;

const MAPPING_FOLDER: &str = "apps/melyth/docs/map/mapping";
const MAPPING_STEM: &str = "mapping-properties-controls";
const PANEL_TABLE_PREFIX: &str = "crates/interface/data/interface/panels/panels_";
const MAPPED_STATE: &str = "mapped";
const PROPERTY_PREFIX: &str = "property.";
const PANEL_LINE_PREFIX: &str = "panel\t";
const STEP: f64 = 0.25;
const WHOLE_STEP: f64 = 1.0;
const UNREAD_OWNER_STEP: u64 = 1;

struct TracedRow {
    control: String,
    family: String,
    panel_id: String,
    path: String,
}

#[derive(Clone, Copy)]
struct ReadingRow;

impl WidgetContent for ReadingRow {
    type Item = PaintInstance;
    type PaintContext<'frame> = ();

    fn measure_height(&self, _width: f32, _context: &mut ()) -> f32 {
        20.0
    }

    fn paint_items(&self, rect: TreeNodeRect, _context: &mut (), items: &mut Vec<PaintInstance>) {
        items.push(PaintInstance { rect: [rect.x, rect.y, rect.width, 12.0], ..PaintInstance::default() });
    }
}

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn mapped_property_rows() -> Vec<TracedRow> {
    let folder = workspace_root().join(MAPPING_FOLDER);
    let mut names: Vec<String> = std::fs::read_dir(&folder)
        .map(|entries| {
            entries
                .filter_map(Result::ok)
                .map(|entry| entry.file_name().to_string_lossy().into_owned())
                .filter(|name| name.starts_with(MAPPING_STEM))
                .collect()
        })
        .unwrap_or_default();

    names.sort();

    let mut rows = Vec::new();

    for name in names {
        let text = std::fs::read_to_string(folder.join(&name)).unwrap_or_default();

        for line in text.lines().skip(1) {
            let fields: Vec<&str> = line.split('\t').collect();
            if fields.len() != 10 || fields[9] != MAPPED_STATE || !fields[5].starts_with(PANEL_TABLE_PREFIX) {
                continue;
            }
            if let Some(row) = traced_row(fields[0], fields[5]) {
                rows.push(row);
            }
        }
    }

    rows
}

fn keyed_row_index(lines: &[&str], key: &str) -> Option<usize> {
    let (panel, rest) = key.split_once('/')?;
    let (kind, keyed) = rest.split_once('/')?;
    let (row_key, ordinal) = match keyed.rsplit_once('#') {
        Some((row_key, ordinal)) if ordinal.parse::<usize>().is_ok() => (row_key, ordinal.parse::<usize>().ok()?),
        _ => (keyed, 1),
    };
    let start =
        lines.iter().position(|line| line.starts_with(PANEL_LINE_PREFIX) && line.split('\t').nth(2) == Some(panel))?;
    let end = lines[start + 1..]
        .iter()
        .position(|line| line.starts_with(PANEL_LINE_PREFIX))
        .map_or(lines.len(), |offset| start + 1 + offset);

    (start + 1..end)
        .filter(|index| {
            let fields: Vec<&str> = lines[*index].split('\t').collect();

            fields.get(5) == Some(&kind) && fields.get(6) == Some(&row_key)
        })
        .nth(ordinal.checked_sub(1)?)
}

fn traced_row(control: &str, owner: &str) -> Option<TracedRow> {
    let (file, key) = owner.split_once('@')?;
    let text = std::fs::read_to_string(workspace_root().join(file)).ok()?;
    let lines: Vec<&str> = text.lines().collect();
    let at = keyed_row_index(&lines, key)?;
    let fields: Vec<&str> = lines.get(at)?.split('\t').collect();
    if fields.get(5) != Some(&"property") {
        return None;
    }

    let panel_line = lines[..at].iter().rev().find(|candidate| candidate.starts_with(PANEL_LINE_PREFIX))?;
    let panel_fields: Vec<&str> = panel_line.split('\t').collect();
    let tab = *panel_fields.get(1)?;
    let key = fields.get(6)?;
    let owned = fields.get(7).copied().unwrap_or_default();
    let path = match property_definition(owned) {
        Some(definition) => definition.path.clone(),
        None => key.strip_prefix(PROPERTY_PREFIX).unwrap_or(key).to_owned(),
    };

    Some(TracedRow {
        control: control.to_owned(),
        family: tab.split('.').next().unwrap_or(tab).to_owned(),
        panel_id: (*panel_fields.get(2)?).to_owned(),
        path,
    })
}

fn drawn_path(content: &PropertiesContent, row: &TracedRow) -> String {
    let panel_root = content.panel_root_of(&row.panel_id);

    rooted_row_path(content, &row.family, panel_root, &row.path).unwrap_or_else(|| row.path.clone())
}

fn step_inside_range(number: f64, step: f64, (lowest, highest): (f64, f64)) -> f64 {
    if number + step <= highest {
        return number + step;
    }

    if number - step >= lowest {
        return number - step;
    }

    if number < highest {
        return highest;
    }

    if number > lowest {
        return lowest;
    }

    number + step
}

fn range_of_control(control: Option<&PropertyControl>) -> Option<(f64, f64)> {
    match control? {
        PropertyControl::Number { minimum, maximum, .. }
        | PropertyControl::Slider { minimum, maximum, .. }
        | PropertyControl::Vector { minimum, maximum, .. } => Some((*minimum, *maximum)),
        _ => None,
    }
}

fn changed_value(
    shown: &ShownValue,
    control: Option<&PropertyControl>,
    reading: Option<&PropertyReading>,
) -> Option<ShownValue> {
    let range =
        reading.map(|found| found.hard_range).or_else(|| range_of_control(control)).unwrap_or((f64::MIN, f64::MAX));
    let element_kind = reading.map(|found| found.kind);

    match shown {
        ShownValue::Flag(flag) => Some(ShownValue::Flag(!flag)),
        ShownValue::Whole(whole) => Some(ShownValue::Whole(step_inside_range(*whole as f64, WHOLE_STEP, range) as i64)),
        ShownValue::Real(real) => Some(ShownValue::Real(step_inside_range(*real, STEP, range))),
        ShownValue::Reals(reals) => Some(ShownValue::Reals(
            reals
                .iter()
                .map(|real| match element_kind {
                    Some(PropertyKind::Int) => step_inside_range(*real, WHOLE_STEP, range),
                    _ => step_inside_range(*real, STEP, range),
                })
                .collect(),
        )),
        ShownValue::Flags(flags) => Some(ShownValue::Flags(flags.iter().map(|flag| !flag).collect())),
        ShownValue::Choice(chosen) => match control? {
            PropertyControl::Choice { options, .. } | PropertyControl::ChoiceGrid { options, .. } => options
                .iter()
                .find(|option| option.identifier != *chosen && option.arrives.is_none())
                .map(|option| ShownValue::Choice(option.identifier.clone())),
            _ => None,
        },
        ShownValue::Text(_) | ShownValue::Missing => None,
    }
}

pub(crate) fn startup_engine() -> Engine {
    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut engine = Engine::built_from(ProjectAssembly::startup().finish());

    engine.wait_for_evaluation();
    engine.history.published.take();

    engine
}

pub(crate) fn user_context() -> ActionContext<'static> {
    ActionContext { window: None, source: Source::User }
}

pub(crate) fn shown_value(engine: &mut Engine, path: &str) -> ShownValue {
    live_property_of(&*engine.published_snapshot(), path).value
}

fn history_failure(engine: &mut Engine, path: &str, before: &ShownValue, after: &ShownValue) -> Option<String> {
    if let Err(error) = apply_action(engine, user_context(), Action::Interface(InterfaceAction::Undo)) {
        return Some(format!("undoing `{path}` fails: {error}"));
    }

    let undone = shown_value(engine, path);

    if let Err(error) = apply_action(engine, user_context(), Action::Interface(InterfaceAction::Redo)) {
        return Some(format!("redoing `{path}` fails: {error}"));
    }

    let redone = shown_value(engine, path);

    if undone != *before {
        return Some(format!("undoing `{path}` shows {undone:?}, it was {before:?}"));
    }

    (redone != *after).then(|| format!("redoing `{path}` shows {redone:?}, it was set to {after:?}"))
}

fn reloaded(engine: &Engine, name: &str) -> Result<Engine, String> {
    let package = std::env::temp_dir().join(format!("melyth-{name}-{}.melyth", std::process::id()));
    let _ = remove_project_package(&package);

    write_project_package(&package, &engine.document.project, &[], 0).map_err(|error| error.to_string())?;

    let loaded = read_project_package(&package).map_err(|error| error.to_string());
    let _ = remove_project_package(&package);

    connect_application_engine().unwrap_or_else(|error| panic!("the contract matches the engine: {error}"));

    let mut reloaded = Engine::built_from(loaded?.project);

    reloaded.wait_for_evaluation();

    Ok(reloaded)
}

fn readers_of(changed: &BTreeSet<DataKey>) -> InterfaceTree<ReadingRow> {
    let part = TreePartId::TEST;
    let mut tree = InterfaceTree::with_capacity(changed.len() * 2 + 8);
    let window = tree.add_window(part);
    let workspace = tree
        .add_container(window, InterfaceNodeKind::Workspace, part)
        .unwrap_or_else(|error| panic!("workspace: {error}"));
    let area =
        tree.add_container(workspace, InterfaceNodeKind::Area, part).unwrap_or_else(|error| panic!("area: {error}"));
    let region =
        tree.add_container(area, InterfaceNodeKind::Region, part).unwrap_or_else(|error| panic!("region: {error}"));
    let panel =
        tree.add_container(region, InterfaceNodeKind::Panel, part).unwrap_or_else(|error| panic!("panel: {error}"));

    for key in changed {
        let unread = DataKey { owner_id: key.owner_id.wrapping_add(UNREAD_OWNER_STEP), field: key.field };

        tree.add_widget(panel, part, ReadingRow, &[*key]).unwrap_or_else(|error| panic!("a reading widget: {error}"));

        if !changed.contains(&unread) {
            tree.add_widget(panel, part, ReadingRow, &[unread])
                .unwrap_or_else(|error| panic!("a widget reading another owner: {error}"));
        }
    }

    tree.set_region_rect(region, TreeNodeRect { x: 0.0, y: 0.0, width: 400.0, height: 100_000.0 }, &mut ())
        .unwrap_or_else(|error| panic!("the region's rect: {error}"));
    tree.clear_frame_changes();

    tree
}

#[test]
fn a_traced_property_row_sets_its_value_in_one_undo_step_kept_by_save_and_load_and_reaches_only_its_readers() {
    let mut engine = startup_engine();
    let mut failures = Vec::new();
    let mut edited_paths = Vec::new();
    let startup = engine.published_snapshot();
    let content = properties_content_of(&*startup, startup.project().active_part(), None);

    for row in mapped_property_rows() {
        let path = drawn_path(&content, &row);
        let control = row.control;
        let snapshot = engine.published_snapshot();
        let live = live_property_of(&*snapshot, &path);
        if !live.settable {
            continue;
        }

        let reading = parse_engine_path(&path).ok().and_then(|parsed| snapshot.property(&parsed).ok());
        let Some(edited) = changed_value(&live.value, live.control.as_ref(), reading.as_ref()) else { continue };
        let Some(action) = property_action_of(&*snapshot, &path, &edited, None) else {
            failures.push(format!("{control}: `{path}` is settable and builds no action"));
            continue;
        };

        let recorded = engine.history.undo_history.steps_recorded();
        let performed = match apply_action(&mut engine, user_context(), action) {
            Ok(performed) => performed,
            Err(error) => {
                failures.push(format!("{control}: `{path}` fails: {error}"));
                continue;
            }
        };
        let changed: BTreeSet<DataKey> = performed.changed().iter().map(|field| field.key).collect();

        if changed.is_empty() {
            failures.push(format!("{control}: setting `{path}` publishes no key"));
            continue;
        }

        let mut tree = readers_of(&changed);
        let readers = u32::try_from(performed.changed().len()).unwrap_or(u32::MAX);
        let radius = tree.apply_change_set(performed.changed(), |_, _, _| {}, &mut ());

        if radius.widgets_refreshed != readers {
            failures.push(format!(
                "{control}: setting `{path}` refreshed {} widgets, its readers are {readers}",
                radius.widgets_refreshed
            ));
        }

        let steps = engine.history.undo_history.steps_recorded() - recorded;

        if steps != 1 {
            failures.push(format!("{control}: setting `{path}` records {steps} undo steps"));
        }

        let after = shown_value(&mut engine, &path);

        if let Some(failure) = history_failure(&mut engine, &path, &live.value, &after) {
            failures.push(format!("{control}: {failure}"));
        }

        edited_paths.push((control, path));
    }

    let saved: Vec<(String, String, ShownValue)> = edited_paths
        .into_iter()
        .map(|(control, path)| {
            let shown = shown_value(&mut engine, &path);

            (control, path, shown)
        })
        .collect();

    match reloaded(&engine, "properties-rows") {
        Ok(mut loaded) => {
            for (control, path, shown) in &saved {
                let read = shown_value(&mut loaded, path);

                if read != *shown {
                    failures.push(format!("{control}: `{path}` saved as {shown:?} loads as {read:?}"));
                }
            }
        }
        Err(error) => failures.push(format!("saving and loading the edited project fails: {error}")),
    }

    assert!(!saved.is_empty(), "a traced row of the startup scene is settable");
    assert!(failures.is_empty(), "{} of the traced property edits fail:\n{}", failures.len(), failures.join("\n"));
}
