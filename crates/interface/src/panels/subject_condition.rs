use std::collections::BTreeSet;
use std::iter::Peekable;
use std::str::Chars;

use crate::panels::panel_subject::PanelSubject;

const SUBJECT_CONDITIONS: &str = include_str!("../../data/interface/panels/panel_subject_conditions.tsv");

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubjectRule {
    pub mode: String,
    pub types: Vec<String>,
    pub fields: Vec<(String, Vec<String>)>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SubjectCondition {
    pub rules: Vec<SubjectRule>,
}

enum JsonShape {
    Text(String),
    List(Vec<JsonShape>),
    Object(Vec<(String, JsonShape)>),
}

struct JsonReader<'text> {
    letters: Peekable<Chars<'text>>,
}

impl JsonReader<'_> {
    fn skip_spaces(&mut self) {
        while self.letters.next_if(|letter| letter.is_whitespace()).is_some() {}
    }

    fn read_shape(&mut self) -> Option<JsonShape> {
        self.skip_spaces();

        match self.letters.peek()? {
            '"' => self.read_text().map(JsonShape::Text),
            '[' => self.read_list().map(JsonShape::List),
            '{' => self.read_object().map(JsonShape::Object),
            _ => {
                let mut bare = String::new();

                while let Some(letter) = self.letters.next_if(|letter| !matches!(letter, ',' | ']' | '}')) {
                    bare.push(letter);
                }

                Some(JsonShape::Text(bare.trim().to_owned()))
            }
        }
    }

    fn read_text(&mut self) -> Option<String> {
        self.letters.next_if_eq(&'"')?;

        let mut text = String::new();

        loop {
            match self.letters.next()? {
                '"' => return Some(text),
                '\\' => text.push(self.letters.next()?),
                letter => text.push(letter),
            }
        }
    }

    fn read_list(&mut self) -> Option<Vec<JsonShape>> {
        self.letters.next_if_eq(&'[')?;

        let mut entries = Vec::new();

        loop {
            self.skip_spaces();
            if self.letters.next_if_eq(&']').is_some() {
                return Some(entries);
            }

            entries.push(self.read_shape()?);
            self.skip_spaces();
            self.letters.next_if_eq(&',');
        }
    }

    fn read_object(&mut self) -> Option<Vec<(String, JsonShape)>> {
        self.letters.next_if_eq(&'{')?;

        let mut members = Vec::new();

        loop {
            self.skip_spaces();
            if self.letters.next_if_eq(&'}').is_some() {
                return Some(members);
            }

            let key = self.read_text()?;

            self.skip_spaces();
            self.letters.next_if_eq(&':')?;
            members.push((key, self.read_shape()?));
            self.skip_spaces();
            self.letters.next_if_eq(&',');
        }
    }
}

fn texts_of(shape: &JsonShape) -> Vec<String> {
    match shape {
        JsonShape::List(entries) => entries
            .iter()
            .filter_map(|entry| match entry {
                JsonShape::Text(text) => Some(text.clone()),
                _ => None,
            })
            .collect(),
        JsonShape::Text(text) => vec![text.clone()],
        JsonShape::Object(_) => Vec::new(),
    }
}

impl SubjectCondition {
    pub fn parse(text: &str) -> Option<Self> {
        let mut reader = JsonReader { letters: text.chars().peekable() };
        let JsonShape::Object(modes) = reader.read_shape()? else {
            return None;
        };

        let rules = modes
            .into_iter()
            .map(|(mode, rule_shape)| {
                let mut rule = SubjectRule { mode, ..SubjectRule::default() };

                if let JsonShape::Object(members) = rule_shape {
                    for (key, member) in members {
                        match (key.as_str(), member) {
                            ("types", shape) => rule.types = texts_of(&shape),
                            ("fields", JsonShape::Object(fields)) => {
                                rule.fields =
                                    fields.iter().map(|(field, allowed)| (field.clone(), texts_of(allowed))).collect();
                            }
                            _ => {}
                        }
                    }
                }

                rule
            })
            .collect();

        Some(Self { rules })
    }

    pub fn holds(&self, subject: Option<&PanelSubject>) -> bool {
        if self.rules.is_empty() {
            return true;
        }
        let Some(subject) = subject else { return false };
        let Some(rule) = self.rules.iter().find(|rule| rule.mode == subject.mode) else { return false };

        if !rule.types.is_empty() && !rule.types.contains(&subject.subject_type) {
            return false;
        }

        rule.fields.iter().all(|(field, allowed)| {
            subject.fields.iter().find(|(name, _)| name == field).is_none_or(|(_, shown)| allowed.contains(shown))
        })
    }

    pub fn holds_text(text: &str, subject: Option<&PanelSubject>) -> bool {
        let trimmed = text.trim();
        if subject.is_none() {
            return trimmed == "{}";
        }

        Self::parse(trimmed).is_none_or(|condition| condition.holds(subject))
    }
}

pub fn subject_field_names(mode: &str) -> Vec<String> {
    let mut names = BTreeSet::new();

    for line in SUBJECT_CONDITIONS.lines() {
        let Some(condition) = SubjectCondition::parse(line) else { continue };

        for rule in condition.rules.iter().filter(|rule| rule.mode == mode) {
            names.extend(rule.fields.iter().map(|(field, _)| field.clone()));
        }
    }

    names.into_iter().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn brush(subject_type: &str, fields: &[(&str, &str)]) -> PanelSubject {
        PanelSubject {
            mode: "brush".to_owned(),
            subject_type: subject_type.to_owned(),
            fields: fields.iter().map(|(name, shown)| ((*name).to_owned(), (*shown).to_owned())).collect(),
        }
    }

    #[test]
    fn a_rule_holds_for_its_mode_types_and_fields() {
        let text = r#"{"brush":{"fields":{"extension":["repeat"]},"types":["image"]},"modifier":{"types":["image"]}}"#;
        let condition = SubjectCondition::parse(text);

        assert!(condition.as_ref().is_some_and(|found| found.holds(Some(&brush("image", &[])))));
        assert!(condition.as_ref().is_some_and(|found| !found.holds(Some(&brush("wood", &[])))));
        assert!(condition.as_ref().is_some_and(|found| !found.holds(Some(&brush("image", &[("extension", "clip")])))));
        assert!(condition.as_ref().is_some_and(|found| !found.holds(None)));
        assert!(SubjectCondition::holds_text("{}", None));
    }

    #[test]
    fn every_recorded_subject_condition_parses() {
        let unparsed = SUBJECT_CONDITIONS.lines().filter(|line| SubjectCondition::parse(line).is_none()).count();

        assert_eq!(unparsed, 0);
        assert!(subject_field_names("sculpt").iter().any(|name| name == "use_unified_size"));
    }
}
