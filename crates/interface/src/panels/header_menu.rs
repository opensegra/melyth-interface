#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct HeaderMenu {
    pub title: String,
    pub menu_id: String,
}

impl HeaderMenu {
    pub fn new(title: &str, menu_id: &str) -> Self {
        Self { title: title.to_owned(), menu_id: menu_id.to_owned() }
    }
}
