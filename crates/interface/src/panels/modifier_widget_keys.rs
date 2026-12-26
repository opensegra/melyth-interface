use crate::panels::properties_content::StackKind;

pub const FALLOFF_CURVE_KEY: &str = "falloff";
pub const PROFILE_KEY: &str = "profile";
pub const PROJECTORS_KEY: &str = "projectors";
pub const CACHE_FILE_KEY: &str = "cache_file";
pub const CACHE_LAYERS_KEY: &str = "cache_layers";
pub const CACHE_FILE_RELOAD: &str = "cache_file_reload";
pub const CACHE_FILE_UNLINK: &str = "cache_file_unlink";
pub const CACHE_LAYER_REMOVE: &str = "cache_file_layer_remove";
pub const CACHE_LAYER_MOVE: &str = "cache_file_layer_move";
pub const CACHE_FILE_OPEN: &str = "cache_file";
pub const CACHE_LAYER_ADD: &str = "cache_layer";

pub const STACK_FIELD: &str = "stack";

pub fn modifier_widget_key(index: usize, name: &str) -> String {
    stack_widget_key(StackKind::Modifier, index, name)
}

pub fn modifier_ramp_key(root: &str, name: &str) -> String {
    format!("{root}.{name}")
}

pub fn stack_widget_key(stack: StackKind, index: usize, name: &str) -> String {
    format!("{}.{index}.{name}", stack.id())
}

pub fn stack_place_of_key(key: &str, name: &str) -> Option<(StackKind, usize)> {
    let mut words = key.splitn(3, '.');
    let stack = StackKind::of_id(words.next()?)?;
    let index = words.next()?.parse().ok()?;

    (words.next()? == name).then_some((stack, index))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_widget_key_names_its_stack_and_place() {
        let key = stack_widget_key(StackKind::BoneConstraint, 2, CACHE_LAYERS_KEY);

        assert_eq!(stack_place_of_key(&key, CACHE_LAYERS_KEY), Some((StackKind::BoneConstraint, 2)));
        assert_eq!(stack_place_of_key(&key, CACHE_FILE_KEY), None);
        assert_eq!(
            stack_place_of_key(&modifier_widget_key(1, CACHE_FILE_KEY), CACHE_FILE_KEY),
            Some((StackKind::Modifier, 1))
        );
    }
}
