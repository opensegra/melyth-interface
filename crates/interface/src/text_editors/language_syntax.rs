use std::collections::HashMap;
use std::sync::LazyLock;

use melyth_action_values::text_buffer::syntax_language::{SyntaxLanguage, comment_prefix};

use crate::text_editors::python_syntax::{
    LineOpening, SyntaxKind, SyntaxSpan, colour_python_line, openings_of_python_lines,
};

const SYNTAX_WORDS: &str = include_str!("../../data/interface/text/syntax_words.tsv");
const DELIMITERS: &str = "():\"' ~!%^&*-+=[]{};/<>|.#\t,@";

#[derive(Default)]
struct LanguageWords {
    words: HashMap<&'static str, SyntaxKind>,
    phrases: Vec<(Vec<char>, SyntaxKind)>,
    constants: Vec<Vec<char>>,
}

static LANGUAGE_WORDS: LazyLock<HashMap<&'static str, LanguageWords>> = LazyLock::new(|| {
    let mut languages: HashMap<&'static str, LanguageWords> = HashMap::new();

    for line in SYNTAX_WORDS.lines() {
        let mut columns = line.split('\t');
        let (Some(language), Some(kind_name), Some(listed)) = (columns.next(), columns.next(), columns.next()) else {
            continue;
        };
        let known = languages.entry(language).or_default();
        let kind = match kind_name {
            "special" => SyntaxKind::Special,
            "keyword" => SyntaxKind::Keyword,
            "reserved" => SyntaxKind::Reserved,
            "directive" => SyntaxKind::Decorator,
            _ => {
                known.constants.extend(listed.split(',').map(|word| word.chars().collect::<Vec<char>>()));
                continue;
            }
        };

        for word in listed.split(',') {
            if word.contains(' ') {
                known.phrases.push((word.chars().collect(), kind));
            } else {
                known.words.entry(word).or_insert(kind);
            }
        }
    }

    languages
});

fn words_of(language: SyntaxLanguage) -> Option<&'static LanguageWords> {
    LANGUAGE_WORDS.get(match language {
        SyntaxLanguage::Python => return None,
        SyntaxLanguage::Osl => "osl",
        SyntaxLanguage::Glsl => "glsl",
        SyntaxLanguage::Pov => "pov",
        SyntaxLanguage::PovIni => "pov_ini",
    })
}

fn is_identifier(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn starts_whole(characters: &[char], word: &[char]) -> bool {
    characters.starts_with(word) && !characters.get(word.len()).is_some_and(|next| is_identifier(*next))
}

fn directive_length(characters: &[char]) -> usize {
    let spaces = characters[1..].iter().take_while(|character| character.is_whitespace()).count();
    let name = characters[1 + spaces..].iter().take_while(|character| is_identifier(**character)).count();

    1 + spaces + name
}

fn word_at(known: &LanguageWords, characters: &[char]) -> Option<(usize, SyntaxKind)> {
    let word: String = characters.iter().take_while(|character| is_identifier(**character)).collect();

    if let Some((phrase, kind)) = known.phrases.iter().find(|(phrase, _)| starts_whole(characters, phrase)) {
        return Some((phrase.len(), *kind));
    }

    known.words.get(word.as_str()).map(|kind| (word.chars().count(), *kind))
}

#[derive(Clone, Copy)]
struct LineRules {
    language: SyntaxLanguage,
    known: &'static LanguageWords,
}

struct ColouredPiece {
    length: usize,
    kind: SyntaxKind,
    is_space: bool,
    opening: LineOpening,
}

impl ColouredPiece {
    fn of(length: usize, kind: SyntaxKind) -> Self {
        Self { length, kind, is_space: false, opening: LineOpening::Code }
    }

    fn leaving(self, opening: LineOpening) -> Self {
        Self { opening, ..self }
    }
}

fn piece_inside(rest: &[char], opening: LineOpening) -> Option<ColouredPiece> {
    match opening {
        LineOpening::InBlockComment if rest.starts_with(&['*', '/']) => Some(ColouredPiece::of(2, SyntaxKind::Comment)),
        LineOpening::InBlockComment => Some(ColouredPiece::of(1, SyntaxKind::Comment).leaving(opening)),
        LineOpening::InString(quote) if rest[0] == quote => Some(ColouredPiece::of(1, SyntaxKind::String)),
        LineOpening::InString(_) => Some(ColouredPiece::of(1, SyntaxKind::String).leaving(opening)),
        LineOpening::Code | LineOpening::InTripleQuote(_) => None,
    }
}

impl LineRules {
    fn piece_of_code(&self, rest: &[char], continues_word: bool) -> ColouredPiece {
        let first = rest[0];
        let comment: Vec<char> = comment_prefix(self.language).chars().collect();
        let has_directives = matches!(self.language, SyntaxLanguage::Osl | SyntaxLanguage::Glsl);

        if rest.starts_with(&comment) {
            return ColouredPiece::of(rest.len(), SyntaxKind::Comment);
        }
        if self.language != SyntaxLanguage::PovIni && rest.starts_with(&['/', '*']) {
            return ColouredPiece::of(2, SyntaxKind::Comment).leaving(LineOpening::InBlockComment);
        }
        if first == '"' || first == '\'' {
            return ColouredPiece::of(1, SyntaxKind::String).leaving(LineOpening::InString(first));
        }
        if first.is_whitespace() {
            return ColouredPiece { is_space: true, ..ColouredPiece::of(1, SyntaxKind::Plain) };
        }
        if !continues_word && let Some(constant) = self.known.constants.iter().find(|word| starts_whole(rest, word)) {
            return ColouredPiece::of(constant.len(), SyntaxKind::Number);
        }
        if (!continues_word && first.is_ascii_digit())
            || (first == '.' && rest.get(1).is_some_and(char::is_ascii_digit))
        {
            return ColouredPiece::of(1, SyntaxKind::Number);
        }
        if DELIMITERS.contains(first) && !(has_directives && first == '#') {
            return ColouredPiece::of(1, SyntaxKind::Symbol);
        }
        if continues_word {
            return ColouredPiece::of(1, SyntaxKind::Plain);
        }
        if first == '#' {
            return ColouredPiece::of(directive_length(rest), SyntaxKind::Decorator);
        }

        word_at(self.known, rest)
            .map_or_else(|| ColouredPiece::of(1, SyntaxKind::Plain), |(length, kind)| ColouredPiece::of(length, kind))
    }
}

fn push_span(spans: &mut Vec<SyntaxSpan>, start_chars: usize, end_chars: usize, kind: SyntaxKind) {
    match spans.last_mut() {
        Some(last) if last.kind == kind && last.end_chars == start_chars => last.end_chars = end_chars,
        _ => spans.push(SyntaxSpan { start_chars, end_chars, kind }),
    }
}

pub fn colour_line(language: SyntaxLanguage, line: &str, opening: LineOpening) -> (Vec<SyntaxSpan>, LineOpening) {
    let Some(known) = words_of(language) else { return colour_python_line(line, opening) };

    let rules = LineRules { language, known };
    let characters: Vec<char> = line.chars().collect();
    let mut spans = Vec::new();
    let mut opening = opening;
    let mut index = 0;
    let mut previous = SyntaxKind::Plain;
    let mut continues_word = false;

    while index < characters.len() {
        let rest = &characters[index..];

        if rest[0] == '\\' {
            let end = (index + 2).min(characters.len());

            push_span(&mut spans, index, end, previous);
            index = end;
            continue;
        }

        let piece = piece_inside(rest, opening).unwrap_or_else(|| rules.piece_of_code(rest, continues_word));

        push_span(&mut spans, index, index + piece.length, piece.kind);
        index += piece.length;
        opening = piece.opening;
        previous = piece.kind;
        continues_word = piece.kind == SyntaxKind::Plain && !piece.is_space;
    }

    (spans, opening)
}

pub fn openings_of_lines(language: SyntaxLanguage, lines: &[String]) -> Vec<LineOpening> {
    if language == SyntaxLanguage::Python {
        return openings_of_python_lines(lines);
    }

    let mut opening = LineOpening::Code;

    lines
        .iter()
        .map(|line| {
            let before = opening;

            opening = colour_line(language, line, before).1;

            before
        })
        .collect()
}
