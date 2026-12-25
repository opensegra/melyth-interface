use melyth_interface_draw::layout_tree::ChoiceOption;

use serde::Serialize;

use melyth_foundation::names::variant_names::variant_name_or_empty;

pub const OPTIONS_LIST_PREFIX: &str = "options.";

pub fn serde_name<Variant: Serialize>(variant: Variant) -> String {
    variant_name_or_empty(&variant)
}

pub fn typed_options<Variant: Serialize + Copy>(
    variants: &[Variant],
    title_of: fn(Variant) -> &'static str,
) -> Vec<ChoiceOption> {
    variants
        .iter()
        .map(|variant| ChoiceOption {
            identifier: serde_name(*variant),
            label: title_of(*variant).to_owned(),
            icon: None,
            tooltip: None,
            arrives: None,
        })
        .collect()
}
