use std::collections::HashSet;

use melyth_foundation::data_block_store::Store;
use melyth_foundation::data_block_store::StoredBlock;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ViewCollection {
    pub id: u64,
    pub parent: Option<u64>,
    pub objects: Vec<u64>,
    pub is_excluded: bool,
    pub is_hidden: bool,
    pub is_unselectable: bool,
    pub is_disabled_in_viewports: bool,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct ViewCollectionRow {
    pub collection: u64,
    pub parent: Option<u64>,
    pub starts_group: bool,
    pub mark: ViewCollectionMark,
    pub is_hidden: bool,
    pub is_shown: bool,
    pub is_parent_shown: bool,
}

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
#[serde(rename_all = "snake_case")]
pub enum ViewCollectionMark {
    HoldsSelected,
    HoldsObjects,
    HoldsNothing,
}

impl ViewCollectionMark {
    pub fn icon(self) -> Option<&'static str> {
        match self {
            ViewCollectionMark::HoldsSelected => Some("LAYER_ACTIVE"),
            ViewCollectionMark::HoldsObjects => Some("LAYER_USED"),
            ViewCollectionMark::HoldsNothing => None,
        }
    }
}

pub struct ViewCollections;

struct PanelListing<'listed> {
    collections: &'listed Store<ViewCollection>,
    selected: &'listed HashSet<u64>,
    hidden_here: Option<&'listed HashSet<u64>>,
}

impl ViewCollections {
    pub const NUMBER_KEY_COUNT: usize = 20;

    pub fn number_key_id(number: i64, extend: bool) -> String {
        format!("object.hide_collection.collection_index_{number}{}", if extend { ".extend" } else { "" })
    }

    pub fn number_key_order(collections: &Store<ViewCollection>) -> Vec<u64> {
        let mut numbered: Vec<u64> = Vec::new();
        let mut lists: Vec<Vec<u64>> = vec![
            collections
                .iter()
                .filter(|collection| collection.parent.is_none())
                .map(|collection| collection.id)
                .collect(),
        ];

        while !lists.is_empty() {
            let list = lists.remove(0);

            numbered.extend(list.iter().copied());

            let nested: Vec<Vec<u64>> = list.iter().map(|parent| Self::children_ids(*parent, collections)).collect();

            lists.splice(0..0, nested);
        }

        numbered.truncate(Self::NUMBER_KEY_COUNT);

        numbered
    }

    fn children_ids(parent: u64, collections: &Store<ViewCollection>) -> Vec<u64> {
        collections
            .iter()
            .filter(|collection| collection.parent == Some(parent))
            .map(|collection| collection.id)
            .collect()
    }

    pub fn panel_rows(
        collections: &Store<ViewCollection>,
        selected: &HashSet<u64>,
        hidden_here: Option<&HashSet<u64>>,
    ) -> Vec<ViewCollectionRow> {
        let mut rows = Vec::new();
        let listing = PanelListing { collections, selected, hidden_here };

        Self::append_panel_rows(None, &listing, &mut rows);

        rows
    }

    fn append_panel_rows(parent: Option<u64>, listing: &PanelListing, rows: &mut Vec<ViewCollectionRow>) {
        let children: Vec<&ViewCollection> =
            listing.collections.iter().filter(|collection| collection.parent == parent).collect();
        let mut starts_group = parent.is_some();

        for child in children.iter().filter(|child| Self::is_listed(child)) {
            rows.push(Self::panel_row(child, parent, starts_group, listing));
            starts_group = false;
        }

        for child in children {
            Self::append_panel_rows(Some(child.id), listing, rows);
        }
    }

    fn panel_row(
        child: &ViewCollection,
        parent: Option<u64>,
        starts_group: bool,
        listing: &PanelListing,
    ) -> ViewCollectionRow {
        let collections = listing.collections;
        let (is_shown, is_parent_shown) = match listing.hidden_here {
            Some(hidden_here) => (
                Self::is_visible_here(Some(child.id), hidden_here, collections),
                Self::is_visible_here(parent, hidden_here, collections),
            ),
            None => (!child.is_hidden, Self::is_visible_in_view_layer(parent, collections)),
        };

        ViewCollectionRow {
            collection: child.id,
            parent,
            starts_group,
            mark: Self::mark(child.id, listing.selected, collections),
            is_hidden: child.is_hidden,
            is_shown,
            is_parent_shown,
        }
    }

    pub fn popup_rows(collections: &Store<ViewCollection>) -> Vec<u64> {
        collections
            .iter()
            .filter(|collection| collection.parent.is_none() && Self::is_listed(collection))
            .map(|collection| collection.id)
            .collect()
    }

    fn is_listed(collection: &ViewCollection) -> bool {
        !collection.is_excluded && !collection.is_disabled_in_viewports
    }

    fn found(collection: u64, collections: &Store<ViewCollection>) -> Option<&ViewCollection> {
        collections.by_id(collection)
    }

    pub fn mark(collection: u64, selected: &HashSet<u64>, collections: &Store<ViewCollection>) -> ViewCollectionMark {
        let Some(found) = Self::found(collection, collections) else { return ViewCollectionMark::HoldsNothing };

        if Self::holds_selected(found, selected, collections) {
            return ViewCollectionMark::HoldsSelected;
        }

        if found.objects.is_empty() { ViewCollectionMark::HoldsNothing } else { ViewCollectionMark::HoldsObjects }
    }

    fn holds_selected(
        collection: &ViewCollection,
        selected: &HashSet<u64>,
        collections: &Store<ViewCollection>,
    ) -> bool {
        if collection.is_unselectable {
            return false;
        }

        if !collection.is_excluded && collection.objects.iter().any(|object| selected.contains(object)) {
            return true;
        }

        collections
            .iter()
            .filter(|child| child.parent == Some(collection.id))
            .any(|child| Self::holds_selected(child, selected, collections))
    }

    pub fn is_visible_in_view_layer(collection: Option<u64>, collections: &Store<ViewCollection>) -> bool {
        let Some(collection) = collection else { return true };
        let Some(found) = Self::found(collection, collections) else { return false };

        !found.is_excluded
            && !found.is_hidden
            && !found.is_disabled_in_viewports
            && Self::is_visible_in_view_layer(found.parent, collections)
    }

    pub fn is_visible_here(
        collection: Option<u64>,
        hidden_here: &HashSet<u64>,
        collections: &Store<ViewCollection>,
    ) -> bool {
        let Some(collection) = collection else { return true };

        !hidden_here.contains(&collection) && !Self::is_disabled_in_viewports(Some(collection), collections)
    }

    pub fn is_disabled_in_viewports(collection: Option<u64>, collections: &Store<ViewCollection>) -> bool {
        let Some(found) = collection.and_then(|collection| Self::found(collection, collections)) else { return false };

        found.is_disabled_in_viewports || Self::is_disabled_in_viewports(found.parent, collections)
    }

    pub fn starting_hidden_here(collections: &Store<ViewCollection>) -> HashSet<u64> {
        collections.iter().filter(|collection| collection.is_hidden).map(|collection| collection.id).collect()
    }

    pub fn toggled_here(
        collection: u64,
        hidden_here: &HashSet<u64>,
        collections: &Store<ViewCollection>,
    ) -> Option<HashSet<u64>> {
        if Self::found(collection, collections).is_none()
            || Self::is_disabled_in_viewports(Some(collection), collections)
        {
            return None;
        }

        let mut toggled = hidden_here.clone();

        if !toggled.remove(&collection) {
            toggled.insert(collection);
        }

        Some(toggled)
    }

    pub fn isolated_here(
        collection: u64,
        extend: bool,
        hidden_here: &HashSet<u64>,
        collections: &Store<ViewCollection>,
    ) -> Option<HashSet<u64>> {
        if Self::found(collection, collections).is_none()
            || Self::is_disabled_in_viewports(Some(collection), collections)
        {
            return None;
        }

        let hides_it = extend && !hidden_here.contains(&collection);
        let mut hidden: HashSet<u64> =
            if extend { hidden_here.clone() } else { collections.iter().map(|candidate| candidate.id).collect() };

        if hides_it {
            hidden.insert(collection);
        } else {
            for ancestor in Self::ancestors(collection, collections) {
                hidden.remove(&ancestor);
            }

            for member in Self::tree(collection, collections) {
                hidden.remove(&member);
            }
        }

        Some(hidden)
    }

    fn ancestors(collection: u64, collections: &Store<ViewCollection>) -> Vec<u64> {
        let Some(parent) = Self::found(collection, collections).and_then(|found| found.parent) else {
            return Vec::new();
        };

        let mut ancestors = vec![parent];

        ancestors.extend(Self::ancestors(parent, collections));

        ancestors
    }

    fn tree(collection: u64, collections: &Store<ViewCollection>) -> Vec<u64> {
        let mut tree = vec![collection];

        for child in collections.iter().filter(|child| child.parent == Some(collection)) {
            tree.extend(Self::tree(child.id, collections));
        }

        tree
    }
}

impl StoredBlock for ViewCollection {
    type Key = u64;

    fn store_key(&self) -> u64 {
        self.id
    }
}
