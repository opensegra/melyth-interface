use std::collections::{BTreeSet, HashMap};

use melyth_action_values::data_keys::DataKey;
use melyth_interface::hit_path::hit_list::HitAction;
use melyth_interface::hit_path::pressed_operation::PressedOperation;

use crate::graph_rows::{GraphRows, UI_LAYER, read_nodes};
use crate::hosted_window::{PlacedArea, ShownWindow, WINDOW_NODE};
use crate::tree_nodes::{TreeBuilds, add_walked_tree, walked_area};

pub fn add_window_tree(rows: &mut GraphRows, window: &ShownWindow, builds: &mut TreeBuilds) -> BTreeSet<String> {
    let mut parts = BTreeSet::new();

    for hosted in &window.screens {
        rows.add_edge(UI_LAYER, WINDOW_NODE, "contains", hosted.workspace_node());

        for placed in hosted.placed_areas() {
            parts.insert(format!("part:{}", placed.area.part().name()));
            add_area(rows, builds, &placed);
        }
    }

    parts
}

fn add_area(rows: &mut GraphRows, builds: &mut TreeBuilds, placed: &PlacedArea<'_>) {
    let PlacedArea { holder, place, area, window } = placed;
    let area_node = format!("area:{place}");
    let reads_of_control: HashMap<&str, &[DataKey]> = area
        .widget_tree()
        .widgets()
        .iter()
        .map(|widget| (widget.place.control_id.as_str(), widget.reads.as_slice()))
        .collect();

    rows.add_edge(UI_LAYER, holder.as_str(), "contains", area_node.as_str());
    rows.add_edge(UI_LAYER, area_node.as_str(), "shows", format!("part:{}", area.part().name()));
    add_walked_tree(rows, builds, place, &walked_area(window, area));

    for target in area.targets() {
        let widget_node = format!("widget:{place}/{}", target.control_id);
        let reads = reads_of_control.get(target.control_id.as_str()).copied().unwrap_or_default();

        rows.add_edge(UI_LAYER, area_node.as_str(), "holds", widget_node.as_str());

        for read in reads {
            for key in read_nodes(*read) {
                rows.add_edge(UI_LAYER, widget_node.as_str(), "reads", key);
            }
        }

        if let Some((edge, intent)) = intent_of(&target.action) {
            rows.add_edge(UI_LAYER, widget_node.as_str(), edge, intent);
        }
    }
}

fn intent_of(action: &HitAction) -> Option<(&'static str, String)> {
    match action {
        HitAction::RunOperator { operation: PressedOperation::Operator { operator, .. } } => {
            Some(("runs", format!("operator:{}", operator.idname())))
        }
        HitAction::RunOperator { operation } => {
            Some(("produces", format!("intent:{}", variant_path(&format!("{operation:?}")))))
        }
        HitAction::SetProperty { field, .. } => Some(("sets", format!("setting:{}", field.path()))),
        HitAction::ChooseOperation { .. } => Some(("produces", "intent:ChooseOperation".to_owned())),
        HitAction::TogglePanel { .. } | HitAction::Scroll | HitAction::DragArea { .. } | HitAction::ShowTooltip => None,
    }
}

fn variant_path(described: &str) -> String {
    described
        .split(['(', '{', ' ', ','])
        .map(|segment| segment.trim_matches(|letter: char| letter == ')' || letter == '}'))
        .filter(|segment| !segment.is_empty())
        .take(3)
        .collect::<Vec<&str>>()
        .join("/")
}
