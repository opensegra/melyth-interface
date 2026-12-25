use std::collections::BTreeSet;

use melyth_action_values::data_keys::DataKey;
use melyth_action_values::data_keys::data_field::DataField;
use melyth_action_values::data_keys::data_owner::{
    ACTIVE_SCENE_OWNER, HISTORY_OWNER, INTERFACE_OWNER, JOBS_OWNER, LOCAL_OWNERS_START, PREFERENCES_OWNER,
    PRODUCTION_OWNER, PROJECT_OWNER, VIEW_OWNER, WORKSPACES_OWNER,
};

use melyth_interface::tree::read_keys::{ANY_BLOCK_OWNER, ANY_OWNER};

const GRAPH_MARK: &str = "GRAPH";
pub const BLOCK_OWNER_SAMPLE: u64 = 1;

pub const OWNER_SAMPLES: [u64; 11] = [
    PROJECT_OWNER,
    ACTIVE_SCENE_OWNER,
    WORKSPACES_OWNER,
    HISTORY_OWNER,
    JOBS_OWNER,
    INTERFACE_OWNER,
    PREFERENCES_OWNER,
    VIEW_OWNER,
    PRODUCTION_OWNER,
    LOCAL_OWNERS_START,
    BLOCK_OWNER_SAMPLE,
];

pub const UI_LAYER: &str = "ui";
pub const ENGINE_LAYER: &str = "engine";
pub const COORDINATION_LAYER: &str = "coordination";

#[derive(Default)]
pub struct GraphRows {
    edges: BTreeSet<(String, String, String, String)>,
}

impl GraphRows {
    pub fn add_edge(&mut self, layer: &str, from: impl Into<String>, edge: &str, to: impl Into<String>) {
        self.edges.insert((layer.to_owned(), from.into(), edge.to_owned(), to.into()));
    }

    pub fn is_empty(&self) -> bool {
        self.edges.is_empty()
    }

    pub fn print_rows(&self) {
        for (layer, from, edge, to) in &self.edges {
            println!("{GRAPH_MARK}\t{layer}\t{from}\t{edge}\t{to}");
        }
    }
}

pub fn owner_class_name(owner_id: u64) -> &'static str {
    match owner_id {
        PROJECT_OWNER => "project",
        ACTIVE_SCENE_OWNER => "active-scene",
        WORKSPACES_OWNER => "workspaces",
        HISTORY_OWNER => "history",
        JOBS_OWNER => "jobs",
        INTERFACE_OWNER => "interface",
        PREFERENCES_OWNER => "preferences",
        VIEW_OWNER => "view",
        PRODUCTION_OWNER => "production",
        local if local >= LOCAL_OWNERS_START => "local",
        _ => "block",
    }
}

const OWNER_CLASSES: [&str; 11] = [
    "project",
    "active-scene",
    "workspaces",
    "history",
    "jobs",
    "interface",
    "preferences",
    "view",
    "production",
    "local",
    "block",
];

pub fn read_nodes(read: DataKey) -> Vec<String> {
    let field = field_name(read.field);

    match read.owner_id {
        ANY_OWNER => OWNER_CLASSES.iter().map(|class| format!("key:{class}/{field}")).collect(),
        ANY_BLOCK_OWNER => vec![format!("key:block/{field}")],
        owner => vec![format!("key:{}/{field}", owner_class_name(owner))],
    }
}

fn field_name(field: u32) -> String {
    DataField::of_number(field).map_or_else(|| format!("field-{field}"), |known| format!("{known:?}"))
}

pub fn key_node(key: impl Into<DataKey>) -> String {
    let key = key.into();

    format!("key:{}/{}", owner_class_name(key.owner_id), field_name(key.field))
}
