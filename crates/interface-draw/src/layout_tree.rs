use melyth_foundation::interface_draw_list::rgba::Rgba;

#[derive(Clone, Debug, PartialEq)]
pub enum PropertyControl {
    Toggle,
    Number { minimum: f64, maximum: f64, step: f64, precision: u8, unit: Option<String>, soft_range: Option<SoftRange> },
    Slider { minimum: f64, maximum: f64, precision: u8, unit: Option<String> },
    Choice { options: Vec<ChoiceOption>, expanded: bool },
    ChoiceGrid { options: Vec<ChoiceOption>, columns: u8 },
    Colour { has_alpha: bool },
    ColourWheel,
    PaletteSwatch { is_active: bool },
    Vector { length: u8, minimum: f64, maximum: f64, precision: u8, unit: Option<String> },
    Text,
    Search { options: Vec<ChoiceOption> },
    IdPointer { placeholder: String, icon: String },
    IconView { options: Vec<ChoiceOption>, pictures: Vec<u64> },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SoftRange {
    pub minimum: f64,
    pub maximum: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ChoiceOption {
    pub identifier: String,
    pub label: String,
    pub icon: Option<String>,
    pub tooltip: Option<String>,
    pub arrives: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelAlignment {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LabelTone {
    #[default]
    Normal,
    Dimmed,
    Info,
    Warning,
    Error,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RampStop {
    pub position: f32,
    pub colour: Rgba,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct CurvePoints {
    pub points: Vec<[f32; 2]>,
    pub selected: Vec<bool>,
    pub active: Option<usize>,
    pub line: Vec<[f32; 2]>,
    pub ground: Vec<[f32; 2]>,
    pub limits: Option<[f32; 4]>,
    pub spans_hues: bool,
}
