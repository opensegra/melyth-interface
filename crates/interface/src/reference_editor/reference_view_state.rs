#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutlineSelect {
    Box,
    Lasso,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReferenceViewState {
    pub mode: String,
    pub active_reference: Option<u64>,
    pub active_joint: Option<String>,
    pub active_bone: Option<String>,
    pub measuring_widths: bool,
    pub shows_grid: bool,
    pub grid_rows: i64,
    pub snaps_to_grid: bool,
    pub traces_magnetically: bool,
    pub shows_sidebar: bool,
    pub outline_select: Option<OutlineSelect>,
    pub real_height_metres: f64,
}

pub const IMAGE_MODE: &str = "image";
pub const CUT_OUT_MODE: &str = "cutOut";
pub const ALIGN_MODE: &str = "align";
pub const RIG_MODE: &str = "rig";
pub const NET_MODE: &str = "net";
pub const GRID_ROW_CHOICES: [i64; 6] = [8, 16, 24, 32, 48, 64];

impl Default for ReferenceViewState {
    fn default() -> Self {
        Self::showing(IMAGE_MODE)
    }
}

impl ReferenceViewState {
    pub fn showing(mode: &str) -> Self {
        Self {
            mode: mode.to_owned(),
            active_reference: None,
            active_joint: None,
            active_bone: None,
            measuring_widths: false,
            shows_grid: false,
            grid_rows: 16,
            snaps_to_grid: true,
            traces_magnetically: false,
            shows_sidebar: true,
            outline_select: None,
            real_height_metres: 1.0,
        }
    }
}
