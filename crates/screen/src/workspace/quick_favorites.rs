use std::collections::BTreeMap;

use melyth_json_edge::embedded_data::decoded_document;
use melyth_json_edge::embedded_data::encoded_document;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(
    Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct QuickFavorites {
    lists: BTreeMap<String, Vec<String>>,
}

impl QuickFavorites {
    pub const MENU_ID: &'static str = "SCREEN_MT_user_menu";
    pub const DEFAULTS_KEY: &'static str = "quickFavorites";
    pub const TITLE: &'static str = "Quick Favorites";

    pub fn loaded(saved_json: Option<&str>) -> Self {
        let lists = saved_json.and_then(|saved| decoded_document(saved).ok()).unwrap_or_default();

        Self { lists }
    }

    pub fn saved_json(&self) -> Option<String> {
        encoded_document(&self.lists).ok()
    }

    pub fn contexts(editor: &str, mode: &str) -> Vec<String> {
        let mut shown = vec![format!("{editor}.{mode}"), format!("topbar.{mode}")];

        if editor == "viewport" {
            shown.push(format!("properties.{mode}"));
        }

        shown
    }

    pub fn contains(&self, key: &str, contexts: &[String]) -> bool {
        contexts
            .iter()
            .any(|context| self.lists.get(context).is_some_and(|list| list.iter().any(|listed| listed == key)))
    }

    pub fn toggle(&mut self, key: &str, contexts: &[String]) {
        if self.contains(key, contexts) {
            for context in contexts {
                if let Some(list) = self.lists.get_mut(context) {
                    list.retain(|listed| listed != key);
                }
            }
        } else if let Some(target) = contexts.first() {
            self.lists.entry(target.clone()).or_default().push(key.to_owned());
        }

        self.lists.retain(|_, list| !list.is_empty());
    }
}
