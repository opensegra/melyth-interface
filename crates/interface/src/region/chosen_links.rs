use std::collections::HashMap;

use crate::panels::light_link_rows::is_light_link_list;
use crate::panels::properties_content::{ListContent, ListRowOperator, PropertiesContent};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct ChosenLinks {
    members: HashMap<String, (String, Option<String>)>,
}

fn member_at(list: &ListContent, index: usize) -> Option<(String, Option<String>)> {
    Some((list.rows.get(index)?.clone(), list.icons.get(index).cloned()))
}

impl ChosenLinks {
    pub fn choose(&mut self, content: &PropertiesContent, row: &ListRowOperator) {
        if let Some(member) = content.list(&row.list).and_then(|list| member_at(list, row.index)) {
            self.members.insert(row.list.clone(), member);
        }
    }

    pub fn mark_active(&self, content: &mut PropertiesContent) {
        for (name, list) in content.lists.iter_mut().filter(|(name, _)| is_light_link_list(name)) {
            let chosen = self.members.get(name);

            list.active = (0..list.rows.len()).find(|index| member_at(list, *index).as_ref() == chosen);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panels::light_link_rows::LIGHT_RECEIVERS;
    use std::collections::BTreeMap;

    fn content(names: &[&str]) -> PropertiesContent {
        let list =
            ListContent { rows: names.iter().map(|name| (*name).to_owned()).collect(), ..ListContent::default() };

        PropertiesContent {
            lists: BTreeMap::from([(LIGHT_RECEIVERS.to_owned(), list)]),
            ..PropertiesContent::default()
        }
    }

    fn active_after(names: &[&str], chosen: &ChosenLinks) -> Option<usize> {
        let mut shown = content(names);

        chosen.mark_active(&mut shown);
        shown.list(LIGHT_RECEIVERS).and_then(|list| list.active)
    }

    #[test]
    fn the_chosen_member_stays_active_when_the_list_changes() {
        let mut chosen = ChosenLinks::default();

        assert_eq!(active_after(&["Lamp", "Wall"], &chosen), None);

        chosen.choose(&content(&["Lamp", "Wall"]), &ListRowOperator { list: LIGHT_RECEIVERS.to_owned(), index: 1 });

        assert_eq!(active_after(&["Wall", "Floor"], &chosen), Some(0));
        assert_eq!(active_after(&["Floor"], &chosen), None);
    }
}
