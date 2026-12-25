use melyth_actions::render_gpu_core::AxisView;

pub const QUAD_SIDES: [AxisView; 3] = [AxisView::Front, AxisView::Top, AxisView::Right];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct QuadLinks {
    pub sides: [Option<u32>; 3],
    pub owner: Option<u32>,
}
