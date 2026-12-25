pub struct UnexplainedMenuRows;

impl UnexplainedMenuRows {
    pub const DEEPEST_SUBMENU: i64 = 8;
    pub const ARRIVAL_SEPARATOR: &'static str = " — ";

    pub fn names_arrival(arrives: Option<&str>) -> bool {
        let Some(arrives) = arrives else { return false };

        let characters: Vec<char> = arrives.chars().collect();

        characters.windows(2).any(|pair| pair[0] == '#' && pair[1].is_ascii_digit())
    }
}
