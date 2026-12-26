use melyth_action_values::text_buffer::syntax_language::SyntaxLanguage;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface::text_editors::info_log::{InfoLog, InfoReportKind};
use melyth_interface::text_editors::language_syntax::{colour_line, openings_of_lines};
use melyth_interface::text_editors::python_syntax::{LineOpening, SyntaxKind};

fn kinds_of(language: SyntaxLanguage, line: &str) -> Vec<(String, SyntaxKind)> {
    let characters: Vec<char> = line.chars().collect();

    colour_line(language, line, LineOpening::Code)
        .0
        .into_iter()
        .map(|span| (characters[span.start_chars..span.end_chars].iter().collect::<String>(), span.kind))
        .filter(|(text, _)| !text.trim().is_empty())
        .collect()
}

fn has(language: SyntaxLanguage, line: &str, text: &str, kind: SyntaxKind) {
    let found = kinds_of(language, line);

    assert!(found.contains(&(text.to_owned(), kind)), "{text} in {line}: {found:?}");
}

#[test]
fn each_language_colours_its_own_words() {
    has(SyntaxLanguage::Osl, "shader mix(color a)", "shader", SyntaxKind::Special);
    has(SyntaxLanguage::Osl, "shader mix(color a)", "color", SyntaxKind::Keyword);
    has(SyntaxLanguage::Osl, "bool on = 1;", "bool", SyntaxKind::Reserved);
    has(SyntaxLanguage::Osl, "#include <stdosl.h>", "#include", SyntaxKind::Decorator);
    has(SyntaxLanguage::Glsl, "default: EmitVertex(); // end", "default", SyntaxKind::Reserved);
    has(SyntaxLanguage::Glsl, "default: EmitVertex(); // end", "EmitVertex", SyntaxKind::Keyword);
    has(SyntaxLanguage::Glsl, "default: EmitVertex(); // end", "// end", SyntaxKind::Comment);
    has(SyntaxLanguage::Pov, "abs(4)", "abs", SyntaxKind::Reserved);
    has(SyntaxLanguage::Pov, "#break", "#", SyntaxKind::Symbol);
    has(SyntaxLanguage::PovIni, "All_Console=1 ; note", "All_Console", SyntaxKind::Reserved);
    has(SyntaxLanguage::PovIni, "All_Console=1 ; note", "; note", SyntaxKind::Comment);
    has(SyntaxLanguage::PovIni, "Warning Level=5", "Warning Level", SyntaxKind::Reserved);
    has(SyntaxLanguage::Osl, "boolean", "boolean", SyntaxKind::Plain);
}

#[test]
fn a_block_comment_goes_on_over_lines() {
    let lines = ["int a; /* one", "two", "three */ int b;"].map(str::to_owned);
    let openings = openings_of_lines(SyntaxLanguage::Glsl, &lines);

    assert_eq!(openings, [LineOpening::Code, LineOpening::InBlockComment, LineOpening::InBlockComment]);
    assert_eq!(colour_line(SyntaxLanguage::Glsl, &lines[2], openings[2]).0[0].kind, SyntaxKind::Comment);
    assert_eq!(colour_line(SyntaxLanguage::Glsl, &lines[2], openings[2]).0[0].end_chars, 8);
}

#[test]
fn a_changed_property_is_reported_once_per_drag_and_shows_no_banner() {
    let mut info_log = InfoLog::default();

    info_log.record_property("object.location", &ShownValue::Reals(vec![1.0, 2.0]), Some(4));
    info_log.record_property("object.location", &ShownValue::Reals(vec![1.5, 2.0]), Some(4));
    info_log.record_property("object.hide", &ShownValue::Flag(true), None);

    let reports: Vec<(InfoReportKind, &str)> =
        info_log.reports().iter().map(|report| (report.kind, report.text.as_str())).collect();

    assert_eq!(
        reports,
        [(InfoReportKind::Property, "object.location = (1.5, 2)"), (InfoReportKind::Property, "object.hide = True"),]
    );
    assert!(info_log.banner().is_none());
}
