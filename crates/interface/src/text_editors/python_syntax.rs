const KEYWORDS: [&str; 35] = [
    "and", "as", "assert", "async", "await", "break", "case", "continue", "del", "elif", "else", "except", "finally",
    "for", "from", "global", "if", "import", "in", "is", "lambda", "match", "nonlocal", "not", "or", "pass", "raise",
    "return", "try", "while", "with", "yield", "print", "type", "exec",
];
const SPECIAL_WORDS: [&str; 2] = ["def", "class"];
const CONSTANT_WORDS: [&str; 3] = ["True", "False", "None"];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum SyntaxKind {
    #[default]
    Plain,
    Keyword,
    Special,
    String,
    Number,
    Comment,
    Decorator,
    Symbol,
    Reserved,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SyntaxSpan {
    pub start_chars: usize,
    pub end_chars: usize,
    pub kind: SyntaxKind,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum LineOpening {
    #[default]
    Code,
    InTripleQuote(char),
    InString(char),
    InBlockComment,
}

struct LineScanner<'line> {
    characters: &'line [char],
    spans: Vec<SyntaxSpan>,
}

impl LineScanner<'_> {
    fn push_span(&mut self, start_chars: usize, end_chars: usize, kind: SyntaxKind) {
        if start_chars >= end_chars {
            return;
        }

        match self.spans.last_mut() {
            Some(last) if last.kind == kind && last.end_chars == start_chars => last.end_chars = end_chars,
            _ => self.spans.push(SyntaxSpan { start_chars, end_chars, kind }),
        }
    }

    fn triple_quote_at(&self, index: usize) -> Option<char> {
        let quote = *self.characters.get(index)?;
        let is_triple = (quote == '"' || quote == '\'')
            && self.characters.get(index + 1) == Some(&quote)
            && self.characters.get(index + 2) == Some(&quote);

        is_triple.then_some(quote)
    }

    fn end_of_triple_quote(&self, from: usize, quote: char) -> Option<usize> {
        let mut index = from;

        while index < self.characters.len() {
            if self.characters[index] == '\\' {
                index += 2;
                continue;
            }
            if self.triple_quote_at(index) == Some(quote) {
                return Some(index + 3);
            }

            index += 1;
        }

        None
    }

    fn end_of_string(&self, from: usize, quote: char) -> usize {
        let mut index = from;

        while index < self.characters.len() {
            match self.characters[index] {
                '\\' => index += 2,
                character if character == quote => return index + 1,
                _ => index += 1,
            }
        }

        self.characters.len()
    }

    fn end_of_while(&self, from: usize, keeps: impl Fn(char) -> bool) -> usize {
        self.characters[from.min(self.characters.len())..]
            .iter()
            .position(|character| !keeps(*character))
            .map_or(self.characters.len(), |offset| from + offset)
    }
}

fn kind_of_word(word: &str) -> SyntaxKind {
    if SPECIAL_WORDS.contains(&word) {
        SyntaxKind::Special
    } else if KEYWORDS.contains(&word) {
        SyntaxKind::Keyword
    } else if CONSTANT_WORDS.contains(&word) {
        SyntaxKind::Number
    } else {
        SyntaxKind::Plain
    }
}

fn is_word_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

fn is_symbol(character: char) -> bool {
    "+-*/%=<>!&|^~()[]{}:;,.".contains(character)
}

pub fn colour_python_line(line: &str, opening: LineOpening) -> (Vec<SyntaxSpan>, LineOpening) {
    let characters: Vec<char> = line.chars().collect();
    let mut scanner = LineScanner { characters: &characters, spans: Vec::new() };
    let mut index = 0;

    if let LineOpening::InTripleQuote(quote) = opening {
        match scanner.end_of_triple_quote(0, quote) {
            Some(end) => {
                scanner.push_span(0, end, SyntaxKind::String);
                index = end;
            }
            None => {
                scanner.push_span(0, characters.len(), SyntaxKind::String);
                return (scanner.spans, opening);
            }
        }
    }

    while index < characters.len() {
        let character = characters[index];
        let previous_is_word = index > 0 && is_word_character(characters[index - 1]);

        if let Some(quote) = scanner.triple_quote_at(index) {
            let Some(end) = scanner.end_of_triple_quote(index + 3, quote) else {
                scanner.push_span(index, characters.len(), SyntaxKind::String);
                return (scanner.spans, LineOpening::InTripleQuote(quote));
            };

            scanner.push_span(index, end, SyntaxKind::String);
            index = end;
        } else if character == '"' || character == '\'' {
            let end = scanner.end_of_string(index + 1, character);

            scanner.push_span(index, end, SyntaxKind::String);
            index = end;
        } else if character == '#' {
            scanner.push_span(index, characters.len(), SyntaxKind::Comment);
            index = characters.len();
        } else if character == '@' && characters[..index].iter().all(|before| before.is_whitespace()) {
            let end = scanner.end_of_while(index + 1, |next| is_word_character(next) || next == '.');

            scanner.push_span(index, end, SyntaxKind::Decorator);
            index = end;
        } else if character.is_ascii_digit() && !previous_is_word {
            let end = scanner.end_of_while(index, |next| next.is_ascii_alphanumeric() || next == '.' || next == '_');

            scanner.push_span(index, end, SyntaxKind::Number);
            index = end;
        } else if is_word_character(character) {
            let end = scanner.end_of_while(index, is_word_character);
            let word: String = characters[index..end].iter().collect();

            scanner.push_span(index, end, kind_of_word(&word));
            index = end;
        } else if is_symbol(character) {
            scanner.push_span(index, index + 1, SyntaxKind::Symbol);
            index += 1;
        } else {
            scanner.push_span(index, index + 1, SyntaxKind::Plain);
            index += 1;
        }
    }

    (scanner.spans, LineOpening::Code)
}

pub fn closing_of_python_line(line: &str, opening: LineOpening) -> LineOpening {
    colour_python_line(line, opening).1
}

pub fn openings_of_python_lines(lines: &[String]) -> Vec<LineOpening> {
    let mut openings = Vec::with_capacity(lines.len());
    let mut opening = LineOpening::Code;

    for line in lines {
        openings.push(opening);
        opening = if line.contains("\"\"\"") || line.contains("'''") || opening != LineOpening::Code {
            closing_of_python_line(line, opening)
        } else {
            LineOpening::Code
        };
    }

    openings
}
