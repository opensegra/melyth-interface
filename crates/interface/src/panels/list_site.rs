use melyth_foundation::names::name_words::words_after;

pub const LIST_FAMILY: &str = "list";

pub const LIST_PREFIX: &str = "list.";

const CARD_MARK: char = '@';

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListSite {
    pub list: String,
    pub card: Option<usize>,
    pub rows: usize,
}

impl ListSite {
    pub fn key(&self) -> String {
        card_list_key(self.card, &self.list)
    }

    pub fn id(&self) -> String {
        format!("{LIST_PREFIX}{}.{}", self.key(), self.rows)
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::of_rest(words_after(id, &[LIST_FAMILY], '.')?)
    }

    pub fn of_rest(rest: &str) -> Option<Self> {
        let (key, rows) = rest.rsplit_once('.')?;
        let (list, card) = list_of_key(key);

        Some(Self { list: list.to_owned(), card, rows: rows.parse().ok()? })
    }
}

pub fn card_list_key(card: Option<usize>, list: &str) -> String {
    match card {
        Some(card) => format!("{list}{CARD_MARK}{card}"),
        None => list.to_owned(),
    }
}

pub fn list_of_key(key: &str) -> (&str, Option<usize>) {
    let Some((list, card)) = key.rsplit_once(CARD_MARK) else { return (key, None) };
    let Ok(card) = card.parse() else { return (key, None) };

    (list, Some(card))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_without_a_card_keeps_its_bare_name() {
        let site = ListSite { list: "vertex_groups".to_owned(), card: None, rows: 3 };

        assert_eq!(site.key(), "vertex_groups");
        assert_eq!(site.id(), "list.vertex_groups.3");
        assert_eq!(ListSite::parse(&site.id()), Some(site));
    }

    #[test]
    fn a_cards_list_carries_its_card() {
        let site = ListSite { list: "point_caches".to_owned(), card: Some(4), rows: 1 };

        assert_eq!(site.key(), "point_caches@4");
        assert_eq!(site.id(), "list.point_caches@4.1");
        assert_eq!(ListSite::parse(&site.id()), Some(site));
    }

    #[test]
    fn two_cards_of_one_kind_give_two_keys() {
        let first = ListSite { list: "point_caches".to_owned(), card: Some(0), rows: 1 };
        let second = ListSite { list: "point_caches".to_owned(), card: Some(1), rows: 1 };

        assert_ne!(first.key(), second.key());
        assert_eq!(list_of_key(&first.key()), ("point_caches", Some(0)));
        assert_eq!(list_of_key(&second.key()), ("point_caches", Some(1)));
    }

    #[test]
    fn a_name_holding_the_mark_without_a_number_stays_whole() {
        assert_eq!(list_of_key("odd@name"), ("odd@name", None));
    }
}
