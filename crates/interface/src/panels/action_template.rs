use melyth_action_values::operator_connection::choice::OperatorChoice;

use crate::panels::data_block_template::data_block_template;
use crate::panels::panel_row::PanelRow;
use crate::panels::properties_content::PropertiesContent;

pub const ACTION_FAMILY: &str = "action";
pub const ACTION_SLOT_FAMILY: &str = "action_slot";

pub fn action_row_key(family: &str, owner: &str) -> String {
    format!("{family}.{owner}")
}

pub fn action_template_rows(tab_family: &str, choice: &OperatorChoice, content: &PropertiesContent) -> Vec<PanelRow> {
    let subject = choice.first_name().unwrap_or(tab_family);
    let Some(owner) = content.animated_owner_of(subject) else { return Vec::new() };

    let action_key = action_row_key(ACTION_FAMILY, owner);
    let slot_key = action_row_key(ACTION_SLOT_FAMILY, owner);
    let action_name = content.data_block_name_of(&action_key);
    let mut rows = vec![data_block_template(&action_key, content, action_name)];

    if action_name.is_some() {
        rows.push(data_block_template(&slot_key, content, content.data_block_name_of(&slot_key)));
    }

    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn content_with(names: &[(&str, &str)]) -> PropertiesContent {
        PropertiesContent {
            animated_owners: vec![
                ("object".to_owned(), "object.5".to_owned()),
                ("shape_keys".to_owned(), "shape_keys.2".to_owned()),
            ],
            data_block_names: names.iter().map(|(key, path)| ((*key).to_owned(), (*path).to_owned())).collect(),
            data_block_choices: vec![(ACTION_FAMILY.to_owned(), Vec::new())],
            ..PropertiesContent::default()
        }
    }

    fn rows_text(tab_family: &str, choice: &str, content: &PropertiesContent) -> String {
        format!("{:?}", action_template_rows(tab_family, &OperatorChoice::parse_choice(choice), content))
    }

    #[test]
    fn a_tab_without_an_animated_owner_shows_nothing() {
        assert!(action_template_rows("material", &OperatorChoice::parse_choice(""), &content_with(&[])).is_empty());
    }

    #[test]
    fn an_owner_without_an_action_offers_only_new() {
        let content = content_with(&[]);
        let text = rows_text("object", "", &content);

        assert_eq!(action_template_rows("object", &OperatorChoice::parse_choice(""), &content).len(), 1);
        assert!(text.contains("template_id.action.object.5"));
        assert!(!text.contains("use_fake_user"));
    }

    #[test]
    fn an_assigned_action_shows_its_name_shield_and_slot() {
        let content = content_with(&[
            ("action.object.5", "action_block.7.name"),
            ("action_slot.object.5", "action_slot_block.7.1.name"),
        ]);
        let text = rows_text("object", "", &content);

        assert!(text.contains("action_block.7.name"));
        assert!(text.contains("action_block.7.use_fake_user"));
        assert!(text.contains("action_slot_block.7.1.name"));
        assert!(!text.contains("action_slot_block.7.1.use_fake_user"));
    }

    #[test]
    fn a_named_subject_wins_over_the_tab() {
        assert!(rows_text("data", "shape_keys", &content_with(&[])).contains("template_id.action.shape_keys.2"));
    }
}
