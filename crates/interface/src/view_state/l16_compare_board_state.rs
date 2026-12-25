use melyth_operators::session_preset_core::l16_compare_board::{
    CompareBoardCell, CompareBoardExport, build_four_view_compare_board,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CompareBoardPanelState {
    pub visible: bool,
    pub show_diff_overlay: bool,
    pub scale_metres_per_pixel: f32,
    pub cells: Vec<CompareBoardCell>,
    pub last_update_micros: u64,
}

impl Default for CompareBoardPanelState {
    fn default() -> Self {
        Self {
            visible: false,
            show_diff_overlay: true,
            scale_metres_per_pixel: 0.002,
            cells: Vec::new(),
            last_update_micros: 0,
        }
    }
}

impl CompareBoardPanelState {
    pub fn refresh(
        &mut self,
        cell_width: u32,
        cell_height: u32,
        model_silhouettes: &[Vec<u8>; 4],
        reference_silhouettes: &[Vec<u8>; 4],
    ) -> CompareBoardExport {
        let export = build_four_view_compare_board(
            cell_width,
            cell_height,
            self.scale_metres_per_pixel,
            model_silhouettes,
            reference_silhouettes,
        );

        self.cells = export.cells.clone();
        self.visible = true;

        export
    }
}
