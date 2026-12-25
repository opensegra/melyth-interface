use melyth_actions::keymap::keymap_binding::KeymapBinding;
use melyth_actions::keymap::pointer_binding::PointerBinding;
use melyth_actions::keymap::shortcut::{ModifierFlags, Shortcut};

const SEARCH_BY_KEY: &str = "KEY";
const MODIFIER_WORDS: [(&str, ModifierFlags); 10] = [
    ("ctrl", ModifierFlags::CONTROL),
    ("control", ModifierFlags::CONTROL),
    ("alt", ModifierFlags::OPTION),
    ("option", ModifierFlags::OPTION),
    ("shift", ModifierFlags::SHIFT),
    ("cmd", ModifierFlags::COMMAND),
    ("command", ModifierFlags::COMMAND),
    ("oskey", ModifierFlags::COMMAND),
    ("win", ModifierFlags::COMMAND),
    ("numpad", ModifierFlags::NUMERIC_PAD),
];
const BUTTON_WORDS: [(&str, &str); 3] = [("lmb", "left mouse"), ("rmb", "right mouse"), ("mmb", "middle mouse")];

#[derive(Clone, Debug, Default, PartialEq)]
pub enum KeymapSearch {
    #[default]
    Everything,
    Name(String),
    Keys {
        modifiers: ModifierFlags,
        words: Vec<String>,
    },
}

fn key_word(word: &str) -> String {
    if let Some((_, name)) = BUTTON_WORDS.iter().find(|(listed, _)| *listed == word) {
        return (*name).to_owned();
    }

    match Shortcut::pressed_key_named(word) {
        Some(key) => Shortcut::pressed(&key, ModifierFlags::NONE).label().to_lowercase(),
        None => word.to_owned(),
    }
}

fn holds_word(label: &str, word: &str) -> bool {
    if word.chars().count() == 1 {
        return label.split_whitespace().next_back() == Some(word);
    }

    label.contains(word)
}

impl KeymapSearch {
    pub fn of_filter(filter_type: &str, filter_text: &str) -> KeymapSearch {
        let typed = filter_text.trim().to_lowercase();

        if typed.is_empty() {
            return KeymapSearch::Everything;
        }
        if filter_type != SEARCH_BY_KEY {
            return KeymapSearch::Name(typed);
        }

        let mut modifiers = ModifierFlags::NONE;
        let mut words = Vec::new();

        for word in typed.split_whitespace() {
            match MODIFIER_WORDS.iter().find(|(listed, _)| *listed == word) {
                Some((_, flag)) => modifiers = modifiers.union(*flag),
                None => words.push(key_word(word)),
            }
        }

        KeymapSearch::Keys { modifiers, words }
    }

    fn matches_keys(&self, held: ModifierFlags, label: &str) -> bool {
        let KeymapSearch::Keys { modifiers, words } = self else { return false };
        let lowered = label.to_lowercase();

        held.contains(*modifiers) && words.iter().all(|word| holds_word(&lowered, word))
    }

    fn matches_name(&self, title: &str, operation: &str) -> bool {
        let KeymapSearch::Name(typed) = self else { return false };

        title.to_lowercase().contains(typed) || operation.to_lowercase().contains(typed)
    }

    pub fn finds_binding(&self, binding: &KeymapBinding) -> bool {
        self.matches_name(&binding.title, &binding.operation)
            || self.matches_keys(binding.shortcut.modifiers, &binding.shortcut.label())
    }

    pub fn finds_pointer(&self, pointer: &PointerBinding) -> bool {
        self.matches_name(&pointer.title, pointer.operation()) || self.matches_keys(pointer.modifiers, &pointer.label())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bound(key: &str, modifiers: ModifierFlags) -> KeymapBinding {
        KeymapBinding::new("Window", "wm.save_mainfile", "wm.save_mainfile", "Save", Shortcut::pressed(key, modifiers))
    }

    #[test]
    fn a_name_search_reads_the_title_and_the_operator() {
        let binding = bound("s", ModifierFlags::COMMAND);

        assert!(KeymapSearch::of_filter("NAME", " SAVE ").finds_binding(&binding));
        assert!(KeymapSearch::of_filter("NAME", "mainfile").finds_binding(&binding));
        assert!(!KeymapSearch::of_filter("NAME", "cmd s").finds_binding(&binding));
    }

    #[test]
    fn a_key_search_reads_modifiers_in_any_order_and_the_whole_key() {
        let binding = bound("s", ModifierFlags::COMMAND.union(ModifierFlags::SHIFT));
        let finds = |typed| KeymapSearch::of_filter("KEY", typed).finds_binding(&binding);

        assert!(finds("cmd s") && finds("shift cmd") && finds("s"));
        assert!(!finds("ctrl s") && !finds("a"));
        assert!(KeymapSearch::of_filter("KEY", "escape").finds_binding(&bound("\u{1B}", ModifierFlags::NONE)));
    }

    #[test]
    fn an_empty_search_is_no_search() {
        assert_eq!(KeymapSearch::of_filter("KEY", "  "), KeymapSearch::Everything);
    }
}
