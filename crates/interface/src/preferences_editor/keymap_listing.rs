use std::collections::HashMap;

use melyth_action_values::operator_connection::OperatorId;
use melyth_actions::keymap::keymap_binding::{
    BlenderKeymap, KeymapBinding, KeymapChoices, KeymapOverride, KeymapPreferences,
};
use melyth_actions::keymap::pointer_binding::PointerBinding;
use melyth_actions::keymap_requests::held_keymap::HeldKeymap;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::keymap_rows::{
    BindingState, KEYMAP_ACTIVE_PREFIX, KEYMAP_CHILDREN_PREFIX, KEYMAP_ITEMS_PREFIX, KEYMAP_NEW_OPERATION_PREFIX,
    KEYMAP_PREFERENCE_PREFIX, KEYMAP_PRESET_PATH, KEYMAP_SETTINGS_OPEN_PATH, KeymapContent, KeymapLine,
};
use crate::panels::properties_content::PropertiesContent;
use crate::preferences_editor::keymap_hierarchy::{KEYMAP_HIERARCHY, branch_children, is_placed};
use crate::preferences_editor::keymap_search::KeymapSearch;
use crate::preferences_editor::preferences_values::preference_value;

const FILTER_TYPE_PATH: &str = "SpacePreferences.filter_type";
const FILTER_TEXT_PATH: &str = "SpacePreferences.filter_text";
const NESTED_KEY_LEVELS: u8 = 3;

#[derive(Clone, Debug, Default, PartialEq)]
struct KeymapGroup {
    bindings: Vec<(KeymapBinding, BindingState)>,
    pointers: Vec<PointerBinding>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct KeymapListing {
    revision: Option<i64>,
    presets: Vec<String>,
    active_preset: String,
    choices: KeymapChoices,
    order: Vec<String>,
    groups: HashMap<String, KeymapGroup>,
}

struct ShownLines<'shown> {
    listing: &'shown KeymapListing,
    values: &'shown HashMap<String, ShownValue>,
    lines: Vec<(u8, KeymapLine)>,
    held: Vec<(String, ShownValue)>,
}

fn listed_state(keymap: &BlenderKeymap, binding: KeymapBinding) -> (KeymapBinding, BindingState) {
    if keymap.is_added(&binding) {
        return (binding, BindingState::Added);
    }

    match keymap.override_of(&binding) {
        Some(KeymapOverride::Rebound { shortcut }) => (binding.rebound(shortcut), BindingState::Changed),
        Some(KeymapOverride::Removed) => (binding, BindingState::Removed),
        Some(KeymapOverride::Added { .. }) | None => (binding, BindingState::Standard),
    }
}

fn shown_text(path: &str, values: &HashMap<String, ShownValue>) -> String {
    match preference_value(path, values) {
        ShownValue::Choice(text) | ShownValue::Text(text) => text,
        _ => String::new(),
    }
}

impl KeymapListing {
    pub fn read() -> KeymapListing {
        let (presets, active_preset) = (HeldKeymap::preset_names(), HeldKeymap::active_preset());

        HeldKeymap::read(|keymap| Self::of_keymap(keymap, presets, active_preset))
    }

    pub fn of_keymap(keymap: &BlenderKeymap, presets: Vec<String>, active_preset: String) -> KeymapListing {
        let mut listing = KeymapListing {
            revision: Some(keymap.revision()),
            presets,
            active_preset,
            choices: keymap.choices().clone(),
            ..KeymapListing::default()
        };

        for binding in keymap.listed() {
            let state = listed_state(keymap, binding);

            listing.group_of(&state.0.keymap.clone()).bindings.push(state);
        }

        for pointer in &keymap.pointer_bindings().rows {
            listing.group_of(&pointer.keymap).pointers.push(pointer.clone());
        }

        listing
    }

    fn group_of(&mut self, keymap: &str) -> &mut KeymapGroup {
        if !self.groups.contains_key(keymap) {
            self.order.push(keymap.to_owned());
        }

        self.groups.entry(keymap.to_owned()).or_default()
    }

    pub fn is_current(&self) -> bool {
        self.revision == Some(HeldKeymap::read(BlenderKeymap::revision))
            && self.active_preset == HeldKeymap::active_preset()
            && self.presets == HeldKeymap::preset_names()
    }

    pub fn add_to(&self, values: &HashMap<String, ShownValue>, content: &mut PropertiesContent) {
        let search =
            KeymapSearch::of_filter(&shown_text(FILTER_TYPE_PATH, values), &shown_text(FILTER_TEXT_PATH, values));
        let mut shown = ShownLines { listing: self, values, lines: Vec::new(), held: Vec::new() };

        if search == KeymapSearch::Everything {
            shown.add_every_keymap();
        } else {
            shown.add_found(&search);
        }

        let settings_open = preference_value(KEYMAP_SETTINGS_OPEN_PATH, values) == ShownValue::Flag(true);
        let shows_settings = search == KeymapSearch::Everything
            && KeymapPreferences::preset(&self.choices) == KeymapPreferences::STANDARD_PRESET;
        let settings = shows_settings.then(|| {
            KeymapPreferences::all()
                .iter()
                .filter(|preference| KeymapPreferences::is_shown(preference, &self.choices))
                .cloned()
                .collect::<Vec<_>>()
        });

        shown.held.push((KEYMAP_PRESET_PATH.to_owned(), ShownValue::Choice(self.active_preset.clone())));
        for preference in settings.iter().flatten() {
            let chosen = KeymapPreferences::value_of(preference, &self.choices);
            let held = if preference.is_toggle() {
                ShownValue::Flag(chosen == KeymapPreferences::TOGGLE_ON)
            } else {
                ShownValue::Choice(chosen)
            };

            shown.held.push((format!("{KEYMAP_PREFERENCE_PREFIX}{}", preference.id), held));
        }

        content.local_values.extend(shown.held);
        content.keymap =
            Some(KeymapContent { presets: self.presets.clone(), settings, settings_open, lines: shown.lines });
    }
}

impl ShownLines<'_> {
    fn is_open(&mut self, prefix: &str, keymap: &str) -> bool {
        let path = format!("{prefix}{keymap}");
        let open = self.values.get(&path) == Some(&ShownValue::Flag(true));

        self.held.push((path, ShownValue::Flag(open)));

        open
    }

    fn holds_keys(&self, keymap: &str) -> bool {
        self.listing.groups.contains_key(keymap)
    }

    fn add_every_keymap(&mut self) {
        let mut place = 0;

        while place < KEYMAP_HIERARCHY.len() {
            self.add_branch(place);
            place = branch_children(place).end;
        }

        let listing = self.listing;

        for keymap in listing.order.iter().filter(|keymap| !is_placed(keymap)) {
            self.add_keymap(keymap, 0, &[]);
        }
    }

    fn add_branch(&mut self, place: usize) {
        let (depth, keymap) = KEYMAP_HIERARCHY[place];
        let below = branch_children(place);
        let children: Vec<usize> = below
            .filter(|child| KEYMAP_HIERARCHY[*child].0 == depth + 1)
            .filter(|child| {
                self.holds_keys(KEYMAP_HIERARCHY[*child].1)
                    || branch_children(*child).any(|nested| self.holds_keys(KEYMAP_HIERARCHY[nested].1))
            })
            .collect();

        if !children.is_empty() || self.holds_keys(keymap) {
            self.add_keymap(keymap, depth, &children);
        }
    }

    fn add_keymap(&mut self, keymap: &str, depth: u8, children: &[usize]) {
        let restores = self
            .listing
            .groups
            .get(keymap)
            .is_some_and(|group| group.bindings.iter().any(|(_, state)| *state != BindingState::Standard));
        let open = self.is_open(KEYMAP_CHILDREN_PREFIX, keymap);

        self.lines.push((depth, KeymapLine::Heading { keymap: keymap.to_owned(), open, restores }));
        if !open {
            return;
        }

        if children.is_empty() {
            self.add_keys(keymap, depth + 1);

            return;
        }

        let shows_keys = self.is_open(KEYMAP_ITEMS_PREFIX, keymap);

        self.lines.push((depth + 1, KeymapLine::OwnKeys { keymap: keymap.to_owned(), open: shows_keys }));
        if shows_keys {
            self.add_keys(keymap, depth + NESTED_KEY_LEVELS);
        }

        for child in children {
            self.add_branch(*child);
        }
    }

    fn add_binding(&mut self, binding: &KeymapBinding, state: BindingState, levels: u8) {
        let path = format!("{KEYMAP_ACTIVE_PREFIX}{}", binding.identity());

        self.held.push((path, ShownValue::Flag(state != BindingState::Removed)));
        self.lines.push((levels, KeymapLine::Binding { binding: binding.clone(), state }));
    }

    fn add_pointer(&mut self, pointer: &PointerBinding, levels: u8) {
        self.lines.push((levels, KeymapLine::Pointer { title: pointer.title.clone(), label: pointer.label() }));
    }

    fn add_keys(&mut self, keymap: &str, levels: u8) {
        let listing = self.listing;

        if let Some(group) = listing.groups.get(keymap) {
            for (binding, state) in &group.bindings {
                self.add_binding(binding, *state, levels);
            }

            for pointer in group.pointers.iter().filter(|pointer| !pointer.is_internal) {
                self.add_pointer(pointer, levels);
            }
        }

        let path = format!("{KEYMAP_NEW_OPERATION_PREFIX}{keymap}");
        let typed = shown_text(&path, self.values);
        let operator = OperatorId::from_idname(typed.trim());

        self.held.push((path, ShownValue::Text(typed)));
        self.lines.push((levels, KeymapLine::NewBinding { keymap: keymap.to_owned(), operator }));
    }

    fn add_found(&mut self, search: &KeymapSearch) {
        let listing = self.listing;

        for keymap in &listing.order {
            let Some(group) = listing.groups.get(keymap) else { continue };
            let bindings: Vec<_> = group.bindings.iter().filter(|(binding, _)| search.finds_binding(binding)).collect();
            let pointers: Vec<_> =
                group.pointers.iter().filter(|pointer| !pointer.is_internal && search.finds_pointer(pointer)).collect();

            if bindings.is_empty() && pointers.is_empty() {
                continue;
            }

            let restores = bindings.iter().any(|(_, state)| *state != BindingState::Standard);

            self.held.push((format!("{KEYMAP_CHILDREN_PREFIX}{keymap}"), ShownValue::Flag(true)));
            self.lines.push((0, KeymapLine::Heading { keymap: keymap.clone(), open: true, restores }));

            for (binding, state) in bindings {
                self.add_binding(binding, *state, 1);
            }

            for pointer in pointers {
                self.add_pointer(pointer, 1);
            }
        }

        if self.lines.is_empty() {
            self.lines.push((0, KeymapLine::NothingFound));
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;

    fn fresh_keymap() -> BlenderKeymap {
        BlenderKeymap::loaded(&BTreeMap::new(), KeymapChoices::default()).0
    }

    fn content_of(keymap: &BlenderKeymap, values: &[(&str, ShownValue)]) -> PropertiesContent {
        let listing = KeymapListing::of_keymap(keymap, Vec::new(), "Default".to_owned());
        let values = values.iter().map(|(path, shown)| ((*path).to_owned(), shown.clone())).collect();
        let mut content = PropertiesContent::default();

        listing.add_to(&values, &mut content);

        content
    }

    fn lines_of(content: PropertiesContent) -> Vec<(u8, KeymapLine)> {
        content.keymap.unwrap_or_else(|| panic!("the keymaps are listed")).lines
    }

    #[test]
    fn closed_keymaps_show_only_their_headings_and_none_is_left_out() {
        let keymap = fresh_keymap();
        let lines = lines_of(content_of(&keymap, &[]));

        assert!(lines.iter().all(|(depth, line)| *depth == 0 && matches!(line, KeymapLine::Heading { .. })));
        assert!(matches!(&lines[0].1, KeymapLine::Heading { keymap, .. } if keymap == "Window"));
    }

    #[test]
    fn an_open_keymap_lists_its_keys_and_a_changed_one_offers_to_restore() {
        let mut keymap = fresh_keymap();
        let binding = keymap.listed().into_iter().find(|binding| binding.keymap == "Window");
        let binding = binding.unwrap_or_else(|| panic!("Window has keys"));

        keymap.remove(&binding);

        let open = [("KeyMap.show_expanded_children.Window", ShownValue::Flag(true))];
        let content = content_of(&keymap, &open);
        let active = format!("{KEYMAP_ACTIVE_PREFIX}{}", binding.identity());

        assert!(content.local_values.contains(&(active, ShownValue::Flag(false))));

        let lines = lines_of(content);

        assert!(matches!(&lines[0].1, KeymapLine::Heading { restores: true, open: true, .. }));
        assert!(lines.iter().any(|(levels, line)| {
            *levels == 1 && matches!(line, KeymapLine::Binding { state: BindingState::Removed, .. })
        }));
    }

    #[test]
    fn a_search_lists_only_what_it_finds_and_hides_the_settings() {
        let keymap = fresh_keymap();
        let typed = |text: &str| [("SpacePreferences.filter_text", ShownValue::Text(text.to_owned()))];
        let found = content_of(&keymap, &typed("wm.save_mainfile"));

        assert!(found.keymap.as_ref().is_some_and(|shown| shown.settings.is_none()));
        assert!(lines_of(found).iter().any(|(_, line)| {
            matches!(line, KeymapLine::Binding { binding, .. } if binding.operation.starts_with("wm.save_mainfile"))
        }));
        assert_eq!(lines_of(content_of(&keymap, &typed("no such key"))), [(0, KeymapLine::NothingFound)]);
    }
}
