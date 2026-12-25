use crate::outliner::outliner_row_value::{RowValue, RowValueShown, TypedValueKind};
use crate::region::live_property_reading::live_property_of;
use melyth_action_values::rigging::property_catalogue::property_definition;
use melyth_action_values::rigging::property_catalogue::struct_definition;
use melyth_interface_draw::layout_tree::PropertyControl;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

use crate::outliner::outliner_data_block_kinds::words_of;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;

pub struct PropertyNaming {
    pub owner_struct: String,
    pub name: String,
}

fn typed_kind_of(shown: &ShownValue) -> TypedValueKind {
    match shown {
        ShownValue::Whole(_) => TypedValueKind::Whole,
        ShownValue::Real(_) => TypedValueKind::Real,
        ShownValue::Reals(_) => TypedValueKind::Reals,
        _ => TypedValueKind::Text,
    }
}

fn typed_text_of(shown: &ShownValue) -> String {
    shown.shown_text().unwrap_or_default()
}

pub fn property_cell(engine: &EngineSnapshot, path: &str, label: &str) -> Option<RowValue> {
    let shown = live_property_of(engine, path);
    let control = shown.control?;
    let settable = shown.settable && shown.arrives.is_none();
    let tooltip = Some(label.to_owned());

    let cell = match (control, &shown.value) {
        (PropertyControl::Toggle, ShownValue::Flag(on)) => RowValueShown::Flag { path: path.to_owned(), on: *on },
        (PropertyControl::Choice { options, .. } | PropertyControl::ChoiceGrid { options, .. }, shown_value) => {
            let chosen = match shown_value {
                ShownValue::Choice(chosen) => chosen.clone(),
                other => typed_text_of(other),
            };

            RowValueShown::Chosen { path: path.to_owned(), chosen, options }
        }
        (_, ShownValue::Missing) => return None,
        (_, shown_value) => RowValueShown::Typed {
            path: path.to_owned(),
            text: typed_text_of(shown_value),
            kind: typed_kind_of(shown_value),
        },
    };

    Some(RowValue { shown: cell, settable, tooltip })
}

pub fn titled_words(segment: &str) -> String {
    segment
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();

            match letters.next() {
                Some(first) => first.to_uppercase().collect::<String>() + letters.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn subscript_name(segment: &str) -> Option<String> {
    let inner = segment.strip_prefix('[')?.strip_suffix(']')?;

    Some(inner.trim_matches('"').to_owned())
}

pub fn path_segments(rna_path: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut held = String::new();
    let mut quoted = false;

    for letter in rna_path.chars() {
        match letter {
            '"' => {
                quoted = !quoted;
                held.push(letter);
            }
            '.' if !quoted => {
                if !held.is_empty() {
                    segments.push(std::mem::take(&mut held));
                }
            }
            '[' if !quoted && !held.is_empty() => {
                segments.push(std::mem::take(&mut held));
                held.push(letter);
            }
            _ => held.push(letter),
        }
    }

    if !held.is_empty() {
        segments.push(held);
    }

    segments
}

pub fn named_path_steps(kind: DataBlockKind, rna_path: &str) -> Vec<PropertyNaming> {
    let mut owner = words_of(kind).map_or_else(String::new, |words| words.owner_struct.to_owned());
    let mut named = Vec::new();

    for segment in path_segments(rna_path) {
        if let Some(inside) = subscript_name(&segment) {
            named.push(PropertyNaming { owner_struct: owner.clone(), name: inside });

            continue;
        }

        let definition = property_definition(&owner, &segment);
        let name = definition.map_or_else(|| titled_words(&segment), |found| found.name.to_owned());

        named.push(PropertyNaming { owner_struct: owner.clone(), name });

        if let Some(found) = definition.filter(|found| struct_definition(found.fixed_type).is_some()) {
            owner = found.fixed_type.to_owned();
        }
    }

    named
}
