use melyth_foundation::interface_draw_list::rgba::Rgba;

#[derive(Clone, Debug, PartialEq)]
pub struct ScopeCurve {
    pub heights: Vec<f32>,
    pub colour: Rgba,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ScopeShape {
    Curves { curves: Vec<ScopeCurve>, filled: bool },
    Picture { picture: u64, square: bool },
}
