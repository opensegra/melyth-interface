use melyth_interface::text_editors::python_syntax::{
    LineOpening, SyntaxKind, colour_python_line, openings_of_python_lines,
};
use melyth_interface::text_editors::text_buffer::{CharacterTextPosition, TextBuffer};
use melyth_interface::text_editors::text_editor_snapshot::TextSpot;

fn kinds_of(line: &str) -> Vec<(String, SyntaxKind)> {
    let characters: Vec<char> = line.chars().collect();

    colour_python_line(line, LineOpening::Code)
        .0
        .iter()
        .map(|span| (characters[span.start_chars..span.end_chars].iter().collect(), span.kind))
        .filter(|(text, _): &(String, SyntaxKind)| !text.trim().is_empty())
        .collect()
}

#[test]
fn python_lines_are_coloured_like_the_reference_formatter() {
    let kinds = kinds_of("def area(r): return 3.14 * r  # circle");

    assert!(kinds.contains(&("def".to_owned(), SyntaxKind::Special)));
    assert!(kinds.contains(&("return".to_owned(), SyntaxKind::Keyword)));
    assert!(kinds.contains(&("3.14".to_owned(), SyntaxKind::Number)));
    assert!(kinds.contains(&("*".to_owned(), SyntaxKind::Symbol)));
    assert!(kinds.contains(&("# circle".to_owned(), SyntaxKind::Comment)));
    assert!(kinds_of("@property").contains(&("@property".to_owned(), SyntaxKind::Decorator)));
    assert!(kinds_of("x = 'a#b'").contains(&("'a#b'".to_owned(), SyntaxKind::String)));
    assert!(kinds_of("flag = None").contains(&("None".to_owned(), SyntaxKind::Number)));
}

#[test]
fn triple_quoted_strings_carry_across_lines() {
    let lines: Vec<String> = ["x = \"\"\"start", "middle # not a comment", "end\"\"\" + y", "z"]
        .iter()
        .map(|line| (*line).to_owned())
        .collect();
    let openings = openings_of_python_lines(&lines);

    assert_eq!(
        openings,
        vec![LineOpening::Code, LineOpening::InTripleQuote('"'), LineOpening::InTripleQuote('"'), LineOpening::Code]
    );

    let (spans, _) = colour_python_line(&lines[1], openings[1]);

    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].kind, SyntaxKind::String);
}

#[test]
fn the_engines_byte_caret_becomes_the_drawn_character_caret() {
    let mut buffer = TextBuffer::from_text(
        "héllo wörld
second",
    );

    buffer.place_caret(TextSpot::new(0, 7), TextSpot::new(0, 1));

    assert_eq!(
        buffer.cursor(),
        CharacterTextPosition::new(0, 6),
        "text_block.rs holds curc as a byte offset, as the reference's Text does, and the body draws characters"
    );
    assert_eq!(buffer.selected_text().as_deref(), Some("éllo "));
    assert_eq!(buffer.byte_column_of(CharacterTextPosition::new(0, 6)), 7);

    buffer.place_caret(TextSpot::new(9, 99), TextSpot::new(9, 99));

    assert_eq!(buffer.cursor(), CharacterTextPosition::new(1, 6), "a caret past the text is clamped to it");
    assert_eq!(buffer.selection(), None);
}
