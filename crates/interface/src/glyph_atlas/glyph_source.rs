#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum GlyphSource {
    #[default]
    TextFace,
    EmojiFallback,
}
