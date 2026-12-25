const STAND_IN_GLYPHS: &str = include_str!("../../assets/interface/glyph_atlas/fonts/stand_in_glyphs.tsv");

pub(crate) fn stand_in_of(character: char) -> Option<char> {
    STAND_IN_GLYPHS
        .lines()
        .skip(1)
        .filter_map(|line| line.split_once('\t'))
        .find(|(missing, _)| missing.starts_with(character))
        .and_then(|(_, drawn_with)| drawn_with.chars().next())
}
