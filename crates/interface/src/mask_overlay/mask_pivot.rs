use melyth_interface_draw::point_rect::RegionPoint;

use crate::mask_overlay::mask_canvas_shown::MaskCanvasShown;

pub const BOUNDS_PIVOT: &str = "BOUNDING_BOX_CENTER";
pub const CURSOR_PIVOT: &str = "CURSOR";
pub const ORIGINS_PIVOT: &str = "INDIVIDUAL_ORIGINS";
pub const MEDIAN_PIVOT: &str = "MEDIAN_POINT";

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MaskPivot {
    pub place: RegionPoint,
    pub position: Option<[f32; 2]>,
    pub individual_origins: bool,
}

impl MaskPivot {
    pub fn at(place: RegionPoint) -> Self {
        Self { place, position: None, individual_origins: false }
    }

    pub fn of_selection(
        mask: &MaskCanvasShown,
        (pivot, cursor): (&str, RegionPoint),
        point_of: &dyn Fn([f32; 2]) -> RegionPoint,
        mask_at: &dyn Fn(RegionPoint) -> [f32; 2],
    ) -> Option<Self> {
        let median = Self::at(point_of(mask.selection_median?));

        Some(match pivot {
            CURSOR_PIVOT => Self { place: cursor, position: Some(mask_at(cursor)), ..median },
            BOUNDS_PIVOT => mask.selection_middle.map_or(median, |middle| Self {
                place: point_of(middle),
                position: Some(middle),
                ..median
            }),
            ORIGINS_PIVOT => Self { individual_origins: true, ..median },
            _ => median,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pivot_of(pivot: &str) -> Option<MaskPivot> {
        let mask = MaskCanvasShown {
            selection_median: Some([0.4, 0.5]),
            selection_middle: Some([0.5, 0.5]),
            ..MaskCanvasShown::default()
        };
        let point_of = |place: [f32; 2]| RegionPoint { x: place[0] * 100.0, y: place[1] * 100.0 };
        let mask_at = |point: RegionPoint| [point.x / 100.0, point.y / 100.0];

        MaskPivot::of_selection(&mask, (pivot, RegionPoint { x: 10.0, y: 20.0 }), &point_of, &mask_at)
    }

    #[test]
    fn each_pivot_choice_names_its_own_place() {
        let median = MaskPivot::at(RegionPoint { x: 40.0, y: 50.0 });

        assert_eq!(pivot_of(MEDIAN_PIVOT), Some(median));
        assert_eq!(pivot_of(ORIGINS_PIVOT), Some(MaskPivot { individual_origins: true, ..median }));
        assert_eq!(pivot_of(CURSOR_PIVOT).map(|pivot| pivot.position), Some(Some([0.1, 0.2])));
        assert_eq!(pivot_of(BOUNDS_PIVOT).map(|pivot| pivot.position), Some(Some([0.5, 0.5])));
    }

    #[test]
    fn nothing_selected_has_no_pivot() {
        let at = |_: [f32; 2]| RegionPoint::default();
        let back = |_: RegionPoint| [0.0, 0.0];

        assert!(
            MaskPivot::of_selection(&MaskCanvasShown::default(), (CURSOR_PIVOT, RegionPoint::default()), &at, &back)
                .is_none()
        );
    }
}
