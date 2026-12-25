pub const AREA_SEPARATOR: char = '.';

pub fn qualified_control_id(area: Option<i64>, family: Option<&str>, control_id: &str) -> String {
    let Some(area_id) = area else { return control_id.to_owned() };
    let Some(family) = family else { return format!("{area_id}{AREA_SEPARATOR}{control_id}") };

    match control_id.strip_prefix(family).and_then(|rest| rest.strip_prefix(AREA_SEPARATOR)) {
        Some(rest) => format!("{family}{AREA_SEPARATOR}{area_id}{AREA_SEPARATOR}{rest}"),
        None => format!("{family}{AREA_SEPARATOR}{area_id}{AREA_SEPARATOR}{control_id}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_id_carries_the_area_it_is_drawn_in() {
        assert_eq!(qualified_control_id(Some(1), Some("viewport"), "viewport.header.xray"), "viewport.1.header.xray");
        assert_eq!(qualified_control_id(Some(4), Some("properties"), "menu.options"), "properties.4.menu.options");
        assert_eq!(qualified_control_id(Some(2), None, "row.3"), "2.row.3");
        assert_eq!(qualified_control_id(None, None, "menu.file"), "menu.file");
    }
}
