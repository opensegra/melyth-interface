const SOLID_LIGHTS_PREFIX: &str = "Preferences.system.solid_lights[";

pub fn solid_light_definition_key(path: &str) -> Option<String> {
    let (index, identifier) = path.strip_prefix(SOLID_LIGHTS_PREFIX)?.split_once("].")?;

    index.parse::<usize>().ok()?;

    Some(format!("UserSolidLight.{identifier}"))
}

#[cfg(test)]
mod tests {
    use melyth_interface_draw::layout_tree::PropertyControl;

    use super::*;
    use crate::panels::property_definitions::property_definition;

    #[test]
    fn each_lamp_takes_the_definitions_of_a_solid_light() {
        let path = "Preferences.system.solid_lights[2].diffuse_color";
        let control = property_definition(path).map(|definition| definition.control.clone());

        assert_eq!(solid_light_definition_key(path).as_deref(), Some("UserSolidLight.diffuse_color"));
        assert_eq!(control, Some(PropertyControl::Colour { has_alpha: false }));
        assert_eq!(solid_light_definition_key("Preferences.system.solid_lights[key].use"), None);
        assert_eq!(solid_light_definition_key("Preferences.system.light_ambient"), None);
    }
}
