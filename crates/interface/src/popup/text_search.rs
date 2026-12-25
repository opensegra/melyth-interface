use std::cmp::Reverse;
use std::collections::BTreeMap;

pub const MENU_PATH_ARROW: char = '\u{25b8}';

const BASE_SCORE: i64 = 1000;
const DEPRECATED_SCORE: i64 = 500;
const DEPRECATED_MARK: &str = "eprecated";
const START_IN_NAME_SCORE: i64 = 10;
const START_IN_PATH_SCORE: i64 = 9;
const INITIALS_IN_NAME_SCORE: i64 = 4;
const INITIALS_IN_PATH_SCORE: i64 = 3;
const CLOSE_WORD_SCORE: i64 = 3;
const LETTERS_PER_EXTRA_ERROR: usize = 8;

struct SplitWords {
    words: Vec<Vec<char>>,
    groups: Vec<usize>,
}

fn separates_words(letter: char) -> bool {
    matches!(letter, ' ' | '-' | '_' | '/' | MENU_PATH_ARROW)
}

fn split_words(text: &str) -> SplitWords {
    let mut split = SplitWords { words: Vec::new(), groups: Vec::new() };
    let mut group = 0;
    let mut word = Vec::new();

    for letter in text.chars() {
        if !separates_words(letter) {
            word.push(letter.to_ascii_lowercase());

            continue;
        }

        if !word.is_empty() {
            split.words.push(std::mem::take(&mut word));
            split.groups.push(group);
        }

        if letter == MENU_PATH_ARROW {
            group += 1;
        }
    }

    if !word.is_empty() {
        split.words.push(word);
        split.groups.push(group);
    }

    split
}

struct SearchedText {
    words: Vec<Vec<char>>,
    in_name: Vec<bool>,
    name_length: usize,
    length: usize,
    deprecated: bool,
    recency: Option<usize>,
}

impl SearchedText {
    fn of(text: &str, recent: &[String]) -> Self {
        let SplitWords { words, groups } = split_words(text);
        let name_group = groups.last().copied().unwrap_or_default();
        let in_name: Vec<bool> = groups.iter().map(|group| *group == name_group).collect();
        let name_length = words.iter().zip(&in_name).filter(|(_, named)| **named).map(|(word, _)| word.len()).sum();

        Self {
            words,
            in_name,
            name_length,
            length: text.len(),
            deprecated: text.contains(DEPRECATED_MARK),
            recency: recent.iter().position(|chosen| chosen == text),
        }
    }

    fn words_in_name(&self, matched: &[usize]) -> usize {
        matched.iter().filter(|index| self.in_name[**index]).count()
    }

    fn word_starting_with(&self, typed: &[char], taken: &[Option<usize>], waiting: &[Vec<char>]) -> Option<usize> {
        let wants_shortest = waiting.iter().any(|other| other.starts_with(typed));
        let mut best: Option<usize> = None;

        for (index, word) in self.words.iter().enumerate() {
            if taken[index].is_some() || !word.starts_with(typed) {
                continue;
            }

            let is_better = match best {
                None => true,
                Some(kept) if wants_shortest => word.len() < self.words[kept].len(),
                Some(kept) => !self.in_name[kept],
            };

            if is_better {
                best = Some(index);
            }
        }

        best
    }

    fn words_with_initials(&self, typed: &[char], taken: &[Option<usize>], start: usize) -> Option<Vec<usize>> {
        if start >= self.words.len() {
            return None;
        }

        let mut matched = Vec::with_capacity(typed.len());
        let mut index = start;
        let mut place = 0;

        for wanted in typed {
            loop {
                let Some(word) = self.words.get(index) else {
                    let first = *matched.first()?;

                    return self.words_with_initials(typed, taken, first + 1);
                };

                if taken[index].is_some() {
                    index += 1;

                    continue;
                }

                if word.get(place) == Some(wanted) {
                    matched.push(index);
                    place += 1;

                    break;
                }

                index += 1;
                place = 0;
            }
        }

        let first = *matched.first()?;

        match self.words_with_initials(typed, taken, first + 1) {
            Some(later) if self.words_in_name(&later) > self.words_in_name(&matched) => Some(later),
            _ => Some(matched),
        }
    }

    fn word_close_to(&self, typed: &[char], taken: &[Option<usize>]) -> Option<(usize, usize)> {
        self.words
            .iter()
            .enumerate()
            .filter(|(index, _)| taken[*index].is_none())
            .find_map(|(index, word)| spelling_errors(typed, word).map(|errors| (index, errors)))
    }

    fn score(&self, typed_words: &[Vec<char>]) -> Option<i64> {
        let mut taken: Vec<Option<usize>> = vec![None; self.words.len()];
        let mut score = if self.deprecated { DEPRECATED_SCORE } else { BASE_SCORE };

        for (order, typed) in typed_words.iter().enumerate() {
            if let Some(index) = self.word_starting_with(typed, &taken, &typed_words[order + 1..]) {
                score += if self.in_name[index] { START_IN_NAME_SCORE } else { START_IN_PATH_SCORE };
                taken[index] = Some(order);

                continue;
            }

            if let Some(matched) = self.words_with_initials(typed, &taken, 0) {
                let all_in_name = self.words_in_name(&matched) == matched.len();

                score += if all_in_name { INITIALS_IN_NAME_SCORE } else { INITIALS_IN_PATH_SCORE };

                for index in matched {
                    taken[index] = Some(order);
                }

                continue;
            }

            let (index, errors) = self.word_close_to(typed, &taken)?;

            score += CLOSE_WORD_SCORE - errors as i64;
            taken[index] = Some(order);
        }

        let orders: Vec<usize> = taken.into_iter().flatten().collect();
        let swapped = orders.windows(2).filter(|pair| pair[0] > pair[1]).count();

        Some(score - swapped as i64)
    }
}

pub fn edit_distance(typed: &[char], word: &[char]) -> usize {
    let mut before = vec![0; word.len() + 1];
    let mut above: Vec<usize> = (0..=word.len()).collect();
    let mut current = vec![0; word.len() + 1];

    for (row, typed_letter) in typed.iter().enumerate() {
        current[0] = row + 1;

        for (column, letter) in word.iter().enumerate() {
            let changed = above[column] + usize::from(typed_letter != letter);
            let mut cost = changed.min(above[column + 1] + 1).min(current[column] + 1);

            if row > 0 && column > 0 && *typed_letter == word[column - 1] && typed[row - 1] == *letter {
                cost = cost.min(before[column - 1] + 1);
            }

            current[column + 1] = cost;
        }

        std::mem::swap(&mut before, &mut above);
        std::mem::swap(&mut above, &mut current);
    }

    above.last().copied().unwrap_or_default()
}

pub fn spelling_errors(typed: &[char], word: &[char]) -> Option<usize> {
    if typed.is_empty() || word.windows(typed.len()).any(|part| part == typed) {
        return Some(0);
    }

    if typed.len() == 1 {
        return None;
    }

    let allowed = typed.len() / LETTERS_PER_EXTRA_ERROR + 1;

    if typed.len() > word.len() + allowed {
        return None;
    }

    let window = (typed.len() + allowed).min(word.len());
    let accepted = allowed + window.saturating_sub(typed.len());
    let mut start = 0;

    loop {
        let part = &word[start..start + window];
        let mut distance = 0;

        if part.first().is_some_and(|first| *first == typed[0] || *first == typed[1]) {
            distance = edit_distance(typed, part);

            if distance <= accepted {
                return Some(distance);
            }
        }

        if start + window == word.len() {
            return None;
        }

        start = (start + (distance / 2).max(1)).min(word.len() - window);
    }
}

pub struct TextSearch {
    texts: Vec<SearchedText>,
}

impl TextSearch {
    pub fn of<'text>(texts: impl IntoIterator<Item = &'text str>, recent: &[String]) -> Self {
        Self { texts: texts.into_iter().map(|text| SearchedText::of(text, recent)).collect() }
    }

    pub fn matches(&self, typed: &str) -> Vec<usize> {
        let typed_words = split_words(typed).words;
        let mut by_score: BTreeMap<Reverse<i64>, Vec<usize>> = BTreeMap::new();

        for (index, text) in self.texts.iter().enumerate() {
            if let Some(score) = text.score(&typed_words) {
                by_score.entry(Reverse(score)).or_default().push(index);
            }
        }

        if let Some(mut best) = by_score.first_entry() {
            if !typed.is_empty() {
                best.get_mut().sort_by_key(|index| (self.texts[*index].name_length, self.texts[*index].length));
            }

            if typed.len() <= 1 {
                best.get_mut().sort_by_key(|index| Reverse(self.texts[*index].recency));
            }
        }

        by_score.into_values().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn found<'text>(texts: &[&'text str], typed: &str) -> Vec<&'text str> {
        TextSearch::of(texts.iter().copied(), &[]).matches(typed).into_iter().map(|index| texts[index]).collect()
    }

    fn letters(text: &str) -> Vec<char> {
        text.chars().collect()
    }

    #[test]
    fn swapping_two_letters_is_one_error() {
        assert_eq!(edit_distance(&letters("test"), &letters("tset")), 1);
        assert_eq!(edit_distance(&letters("test"), &letters("test")), 0);
        assert_eq!(edit_distance(&letters("test"), &letters("")), 4);
    }

    #[test]
    fn the_first_letters_of_words_find_an_entry() {
        assert_eq!(found(&["Select \u{25b8} Select Boundary Loop", "Edit \u{25b8} Undo"], "sbl").len(), 1);
        assert_eq!(found(&["Rotate Edge CCW"], "rocc"), ["Rotate Edge CCW"]);
        assert!(found(&["Select Boundary"], "bose").is_empty());
    }

    #[test]
    fn a_word_in_the_name_comes_before_the_same_word_in_the_path() {
        let texts = ["Bevel \u{25b8} Width", "Edge \u{25b8} Bevel Edges"];

        assert_eq!(found(&texts, "bevel"), ["Edge \u{25b8} Bevel Edges", "Bevel \u{25b8} Width"]);
    }

    #[test]
    fn a_misspelled_word_is_still_found() {
        assert_eq!(found(&["Object \u{25b8} Duplicate"], "dupilcate"), ["Object \u{25b8} Duplicate"]);
    }

    #[test]
    fn nothing_typed_keeps_every_entry_with_the_latest_choice_first() {
        let texts = ["Edit \u{25b8} Undo", "File \u{25b8} New", "File \u{25b8} Save"];
        let search = TextSearch::of(texts, &["File \u{25b8} New".to_owned(), "File \u{25b8} Save".to_owned()]);

        assert_eq!(search.matches(""), [2, 1, 0]);
    }
}
