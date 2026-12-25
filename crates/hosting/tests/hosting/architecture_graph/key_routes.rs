use std::collections::{BTreeSet, HashMap};
use std::time::Instant;

use melyth_action_values::data_keys::DataKey;
use melyth_document::data_keys::evaluation_reach::key_reaches_evaluation;
use melyth_interface::tree::interface_node::NodeRevisions;
use melyth_interface::tree::read_keys::{ANY_BLOCK_OWNER, ANY_OWNER};

use crate::evaluation_layer::EVALUATION_NODE;
use crate::graph_rows::{BLOCK_OWNER_SAMPLE, COORDINATION_LAYER, ENGINE_LAYER, GraphRows, OWNER_SAMPLES, key_node};
use crate::hosted_window::{PlacedArea, ShownWindow};
use crate::tree_nodes::{TreeBuilds, WalkedNode, WalkedTree, add_walked_tree, node_name, walked_area};

struct AreaObservation {
    prepared_regions: u32,
    tree: WalkedTree,
    widgets: HashMap<(u32, u32), NodeRevisions>,
    build: u32,
}

impl AreaObservation {
    fn of(placed: &PlacedArea<'_>, rows: &mut GraphRows, builds: &mut TreeBuilds, before: Option<&Self>) -> Self {
        let tree = walked_area(placed.window, placed.area);
        let prepared_regions = placed.area.part_work().prepared_region_count();
        let widgets = tree.widgets().map(|widget| ((widget.index, widget.generation), widget.revisions)).collect();
        let build = match before.filter(|kept| kept.tree.has_same_graph(&tree)) {
            Some(kept) => kept.build,
            None => add_walked_tree(rows, builds, &placed.place, &tree),
        };

        Self { prepared_regions, tree, widgets, build }
    }

    fn reached(&self, after: &Self, widget: &WalkedNode) -> bool {
        after.prepared_regions > self.prepared_regions
            || after.tree.fingerprint != self.tree.fingerprint
            || self.widgets.get(&(widget.index, widget.generation)) != Some(&widget.revisions)
    }
}

fn keys_of_read(read: DataKey) -> Vec<DataKey> {
    match read.owner_id {
        ANY_OWNER => OWNER_SAMPLES.iter().map(|owner| DataKey { owner_id: *owner, field: read.field }).collect(),
        ANY_BLOCK_OWNER => vec![DataKey { owner_id: BLOCK_OWNER_SAMPLE, field: read.field }],
        _ => vec![read],
    }
}

pub fn add_key_routes(
    rows: &mut GraphRows,
    published: &BTreeSet<DataKey>,
    window: &mut ShownWindow,
    builds: &mut TreeBuilds,
) {
    let mut observations: Vec<HashMap<i64, AreaObservation>> = window
        .screens
        .iter()
        .map(|hosted| {
            hosted
                .placed_areas()
                .into_iter()
                .map(|placed| (placed.area.id, AreaObservation::of(&placed, rows, builds, None)))
                .collect()
        })
        .collect();
    let mut keys = published.clone();

    for observation in observations.iter().flat_map(HashMap::values) {
        keys.extend(observation.tree.widgets().flat_map(|widget| widget.reads.iter().copied()).flat_map(keys_of_read));
    }

    let mut routed = BTreeSet::new();

    for key in keys {
        let changed = key_node(key);

        if !routed.insert(changed.clone()) {
            continue;
        }

        let key_started = Instant::now();

        window.melyth.shown_changes.deliver(vec![key]);

        for (position, observed) in observations.iter_mut().enumerate() {
            let reached = window.refreshed_turn(position);

            for area_id in reached {
                let Some(placed) = window.screens[position].placed_area(area_id) else { continue };

                let before = observed.get(&area_id);
                let after = AreaObservation::of(&placed, rows, builds, before);

                add_reached_widgets(rows, &changed, &placed.place, before, &after);
                observed.insert(area_id, after);
            }
        }

        if key_reaches_evaluation(key) {
            rows.add_edge(COORDINATION_LAYER, changed.as_str(), "re-evaluates", EVALUATION_NODE);
            rows.add_edge(ENGINE_LAYER, EVALUATION_NODE, "reads", changed.as_str());
        }

        println!("KEY\t{changed}\t{:.3} ms", key_started.elapsed().as_secs_f64() * 1000.0);
    }
}

fn add_reached_widgets(
    rows: &mut GraphRows,
    changed: &str,
    place: &str,
    before: Option<&AreaObservation>,
    after: &AreaObservation,
) {
    for widget in after.tree.widgets() {
        let reached = before.is_none_or(|kept| kept.reached(after, widget));

        if let (true, Some(widget_node)) = (reached, node_name(place, after.build, widget)) {
            rows.add_edge(COORDINATION_LAYER, changed, "refreshes", widget_node);
        }
    }
}
