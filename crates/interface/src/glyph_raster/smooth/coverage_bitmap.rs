#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CoverageBitmap {
    pub left: i64,
    pub top: i64,
    pub width: usize,
    pub rows: usize,
    pub coverage: Vec<u8>,
}
