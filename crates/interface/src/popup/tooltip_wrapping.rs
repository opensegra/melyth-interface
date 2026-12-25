#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TooltipWrapMode {
    Typographical,
    Path,
}

const BREAKING_SPACES: [char; 14] = [
    ' ', '\u{1680}', '\u{2000}', '\u{2001}', '\u{2002}', '\u{2003}', '\u{2004}', '\u{2005}', '\u{2006}', '\u{2008}',
    '\u{2009}', '\u{200A}', '\u{205F}', '\u{3000}',
];

const PATH_BREAKS_AFTER: [char; 5] = ['/', ' ', '?', '&', '='];
const PATH_BREAKS_BEFORE: [char; 4] = ['-', '_', '.', '%'];
const INFIX_SEPARATORS: [char; 9] =
    [',', ':', ';', '\u{037E}', '\u{0589}', '\u{060C}', '\u{060D}', '\u{07F8}', '\u{2044}'];
const CLOSING_PUNCTUATION: [char; 11] = [
    '\u{3001}', '\u{3002}', '\u{FE10}', '\u{FE11}', '\u{FE12}', '\u{FE50}', '\u{FE52}', '\u{FF0C}', '\u{FF0E}',
    '\u{FF61}', '\u{FF64}',
];
const EXCLAIMING_PUNCTUATION: [char; 11] = [
    '!', '?', '\u{05C6}', '\u{061B}', '\u{061E}', '\u{061F}', '\u{06D4}', '\u{07F9}', '\u{0F0D}', '\u{FF01}',
    '\u{FF1F}',
];

pub fn is_a_breaking_space(character: char) -> bool {
    BREAKING_SPACES.contains(&character)
}

fn is_an_ideograph(character: char) -> bool {
    matches!(character,
        '\u{2E80}'..='\u{2FFF}'
            | '\u{3040}'..='\u{309F}'
            | '\u{30A2}'..='\u{30FA}'
            | '\u{3130}'..='\u{318F}'
            | '\u{3400}'..='\u{4DBF}'
            | '\u{4E00}'..='\u{9FFF}')
}

fn breaks_after(character: char, previous: Option<char>) -> bool {
    if matches!(character, '\\' | '_') {
        return true;
    }
    if character == '/' && !previous.is_some_and(|earlier| earlier.is_ascii_digit()) {
        return true;
    }
    if matches!(character, '-' | '\u{2010}' | '\u{2014}') && !previous.is_some_and(is_a_breaking_space) {
        return true;
    }
    if matches!(character, '\u{0F0D}' | '\u{0F0B}') {
        return true;
    }

    is_an_ideograph(character)
}

fn breaks_before(character: char, previous: Option<char>) -> bool {
    if is_a_breaking_space(character) {
        return false;
    }
    let Some(previous) = previous else { return false };

    let before_a_digit = character.is_ascii_digit();

    if INFIX_SEPARATORS.contains(&previous) && !before_a_digit {
        return true;
    }
    if previous == '.' && character != '.' && !before_a_digit {
        return true;
    }
    if CLOSING_PUNCTUATION.contains(&previous) {
        return true;
    }

    EXCLAIMING_PUNCTUATION.contains(&previous)
}

fn break_opportunity(
    mode: TooltipWrapMode,
    character: char,
    previous: Option<char>,
    index: usize,
) -> Option<(usize, usize)> {
    if character != ' ' && previous == Some(' ') {
        return Some((index - 1, index));
    }
    if mode == TooltipWrapMode::Path {
        if PATH_BREAKS_AFTER.contains(&character) {
            return Some((index + 1, index + 1));
        }
        if PATH_BREAKS_BEFORE.contains(&character) {
            return Some((index, index));
        }

        return None;
    }
    if !is_a_breaking_space(character) && previous.is_some_and(is_a_breaking_space) {
        return Some((index - 1, index));
    }
    if breaks_after(character, previous) {
        return Some((index + 1, index + 1));
    }
    if breaks_before(character, previous) {
        return Some((index, index));
    }

    None
}

pub fn wrapped_tooltip_lines(
    text: &str,
    mode: TooltipWrapMode,
    room_points: f32,
    width_of: &mut impl FnMut(&str) -> f32,
) -> Vec<String> {
    let characters: Vec<char> = text.chars().collect();
    if characters.is_empty() {
        return Vec::new();
    }

    let mut lines: Vec<String> = Vec::new();
    let mut line_start = 0_usize;
    let mut break_at: Option<(usize, usize)> = None;
    let mut previous: Option<char> = None;
    let mut index = 0_usize;

    while index < characters.len() {
        let character = characters[index];

        if character == '\n' {
            lines.push(characters[line_start..index].iter().collect());
            line_start = index + 1;
            index = line_start;
            break_at = None;
            previous = None;

            continue;
        }

        let reached: String = characters[line_start..=index].iter().collect();
        let overflows = index > line_start && width_of(&reached) >= room_points;

        if overflows {
            let (cut, resume) = match break_at {
                Some((cut, resume)) if resume > line_start => (cut, resume),
                _ => (index, index),
            };

            lines.push(characters[line_start..cut].iter().collect());
            line_start = resume;
            index = resume;
            break_at = None;
            previous = None;

            continue;
        }

        if let Some(opportunity) = break_opportunity(mode, character, previous, index) {
            break_at = Some(opportunity);
        }

        previous = Some(character);
        index += 1;
    }

    if line_start < characters.len() {
        lines.push(characters[line_start..].iter().collect());
    }

    lines
}
