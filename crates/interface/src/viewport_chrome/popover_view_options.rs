use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::panels::enum_choices::enum_choices_of;
use crate::viewport_chrome::popover_transform::ORIENTATION_PROPERTY;
use crate::viewport_chrome::setting_path::CUSTOM_ORIENTATION_PREFIX;

pub const DEFAULT_ORIENTATION: &str = "default";

pub fn orientation_slot_options(custom_names: &[String], follows_scene: bool) -> Vec<ChoiceOption> {
    let default = ChoiceOption {
        identifier: DEFAULT_ORIENTATION.to_owned(),
        label: "Default".to_owned(),
        icon: None,
        tooltip: None,
        arrives: None,
    };
    let mut options: Vec<ChoiceOption> = follows_scene.then_some(default).into_iter().collect();

    options.extend(
        enum_choices_of(ORIENTATION_PROPERTY)
            .iter()
            .map(|choice| ChoiceOption { identifier: choice.identifier.to_lowercase(), ..choice.option() }),
    );
    options.extend(custom_names.iter().map(|name| ChoiceOption {
        identifier: format!("{CUSTOM_ORIENTATION_PREFIX}{name}"),
        label: name.clone(),
        icon: Some("OBJECT_ORIGIN".to_owned()),
        tooltip: None,
        arrives: None,
    }));

    options
}
