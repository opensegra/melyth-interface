use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct PropertiesTabVisibilityRow {
    pub property: String,
    pub tab: Option<PropertiesTab>,
    pub arrives: Option<String>,
}

#[derive(
    Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema, melyth_field_reflect_derive::FieldReflect,
)]
pub struct PropertiesTabVisibilityLabel {
    pub title: String,
    pub icon: String,
    pub menu_title: String,
}

const UNTABBED_ICON: &str = "SEQ_SEQUENCER";

impl PropertiesTabVisibilityRow {
    pub fn id(&self) -> &str {
        &self.property
    }

    pub fn label(&self) -> PropertiesTabVisibilityLabel {
        let title = self.title();
        let menu_title =
            self.arrives.as_ref().map_or_else(|| title.to_owned(), |arrives| format!("{title} — {arrives}"));

        PropertiesTabVisibilityLabel { title: title.to_owned(), icon: self.icon().to_owned(), menu_title }
    }

    fn title(&self) -> &str {
        if let Some(tab) = self.tab {
            return tab.title();
        }

        match self.property.as_str() {
            "show_properties_effects" => "Effects",
            "show_properties_strip" => "Strip",
            "show_properties_strip_modifier" => "Strip Modifiers",
            _ => &self.property,
        }
    }

    fn icon(&self) -> &str {
        if let Some(tab) = self.tab {
            return tab.icon();
        }

        match self.property.as_str() {
            "show_properties_effects" => "SHADERFX",
            "show_properties_strip_modifier" => "SEQ_STRIP_MODIFIER",
            _ => UNTABBED_ICON,
        }
    }

    pub fn shown(tab: PropertiesTab, property: &str) -> Self {
        Self { property: format!("show_properties_{property}"), tab: Some(tab), arrives: None }
    }

    pub fn planned(property: &str, arrives: &str) -> Self {
        Self { property: format!("show_properties_{property}"), tab: None, arrives: Some(arrives.to_owned()) }
    }

    pub fn all() -> Vec<PropertiesTabVisibilityRow> {
        vec![
            Self::shown(PropertiesTab::Tool, "tool"),
            Self::shown(PropertiesTab::Render, "render"),
            Self::shown(PropertiesTab::Output, "output"),
            Self::shown(PropertiesTab::ViewLayer, "view_layer"),
            Self::shown(PropertiesTab::Scene, "scene"),
            Self::shown(PropertiesTab::World, "world"),
            Self::shown(PropertiesTab::Collection, "collection"),
            Self::shown(PropertiesTab::Object, "object"),
            Self::shown(PropertiesTab::Modifiers, "modifiers"),
            Self::planned("effects", "#158"),
            Self::shown(PropertiesTab::Particles, "particles"),
            Self::shown(PropertiesTab::Physics, "physics"),
            Self::shown(PropertiesTab::Constraints, "constraints"),
            Self::shown(PropertiesTab::Data, "data"),
            Self::shown(PropertiesTab::Bone, "bone"),
            Self::shown(PropertiesTab::BoneConstraints, "bone_constraints"),
            Self::shown(PropertiesTab::Material, "material"),
            Self::shown(PropertiesTab::Texture, "texture"),
            Self::shown(PropertiesTab::Strip, "strip"),
            Self::shown(PropertiesTab::StripModifiers, "strip_modifier"),
        ]
    }
}
