use melyth_foundation::names::name_words::words_after;

pub const MODIFIER_FAMILY: &str = "properties_modifier";

pub const MODIFIER_COMMAND_PREFIX: &str = "properties_modifier.";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModifierCommand {
    pub action: String,
    pub index: usize,
    pub fields: Vec<(String, String)>,
    pub part_only: bool,
}

impl ModifierCommand {
    pub fn id(&self) -> String {
        let mut extras: Vec<String> = self.fields.iter().map(|(key, shown)| format!("{key}={shown}")).collect();

        if self.part_only {
            extras.push("part_only".to_owned());
        }

        format!("{MODIFIER_COMMAND_PREFIX}{}.{}.{}", self.action, self.index, extras.join(","))
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::of_rest(words_after(id, &[MODIFIER_FAMILY], '.')?)
    }

    pub fn of_rest(rest: &str) -> Option<Self> {
        let mut parts = rest.splitn(3, '.');
        let action = parts.next()?.to_owned();
        let index = parts.next()?.parse().ok()?;
        let extras = parts.next().unwrap_or_default();

        Some(command_of(action, index, extras))
    }
}

pub fn command_of(action: String, index: usize, extras: &str) -> ModifierCommand {
    let mut command = ModifierCommand { action, index, fields: Vec::new(), part_only: false };

    for extra in extras.split(',').filter(|extra| !extra.is_empty()) {
        match extra.split_once('=') {
            Some((key, shown)) => command.fields.push((key.to_owned(), shown.to_owned())),
            None => command.part_only |= extra == "part_only",
        }
    }

    command
}
