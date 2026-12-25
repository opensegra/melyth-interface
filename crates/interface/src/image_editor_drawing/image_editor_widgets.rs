use melyth_interface_draw::layout_tree::ChoiceOption;

pub const DISABLED_OPACITY: f32 = 0.5;

pub fn choice_option(identifier: &str, label: &str, icon: Option<&str>) -> ChoiceOption {
    ChoiceOption {
        identifier: identifier.to_owned(),
        label: label.to_owned(),
        icon: icon.map(str::to_owned),
        tooltip: None,
        arrives: None,
    }
}
