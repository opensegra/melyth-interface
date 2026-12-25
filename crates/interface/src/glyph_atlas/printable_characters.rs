const FIRST_PRINTABLE: u32 = 32;

pub(crate) fn drawn_character(character: char) -> Option<char> {
    match character {
        '\n' | '\r' => None,
        control if u32::from(control) < FIRST_PRINTABLE => Some(' '),
        printable => Some(printable),
    }
}
