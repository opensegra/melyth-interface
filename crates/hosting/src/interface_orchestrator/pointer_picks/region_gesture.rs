use crate::ffi_host::melyth_engine::MelythEngine;
use crate::operator_connector::{sculpt_gesture_in_view, select_in_view};
use glam::Vec2;
use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::OperatorChoice;
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_action_values::operator_connection::operator_region::{
    PlaceRegion, RegionMode, RegionShape, ViewSelectCall,
};
use melyth_action_values::operator_connection::sculpt_region_gesture::SculptRegionGesture;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::viewport_chrome::chrome_mode::ChromeMode;
use melyth_interface::viewport_chrome::chrome_readings::chrome_mode_of;

const CIRCLE_SELECT_RADIUS_PIXELS: f32 = 25.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RegionGestureKind {
    Select { mode: RegionMode },
    Zoom { out: bool },
    Sculpt(SculptRegionGesture),
}

#[derive(Clone, Debug, PartialEq)]
pub struct RegionGesture {
    pub view: u32,
    pub shape: RegionShape,
    pub kind: RegionGestureKind,
    pub pixels: Vec<Vec2>,
}

impl RegionGesture {
    pub fn began(view: u32, operation: &PressedOperation, from: Vec2, to: Vec2) -> Option<Self> {
        let (shape, kind) = region_gesture_of(operation)?;

        Some(Self { view, shape, kind, pixels: vec![from, to] })
    }

    pub fn names_region_operation(operation: &PressedOperation) -> bool {
        region_gesture_of(operation).is_some() && !Self::paints_from_press(operation)
    }

    pub fn paints_from_press(operation: &PressedOperation) -> bool {
        matches!(
            operation,
            PressedOperation::Operator { operator: OperatorId::VIEW3D_SELECT_CIRCLE, choice }
                if choice.names(ChoiceWord::NoWaitForInput)
        )
    }

    pub fn followed_to(&mut self, pixel: Vec2) {
        match self.shape {
            RegionShape::Lasso | RegionShape::Circle => self.pixels.push(pixel),
            RegionShape::Box | RegionShape::Line => {
                self.pixels.truncate(1);
                self.pixels.push(pixel);
            }
        }
    }

    pub fn pick_region(&self) -> PlaceRegion {
        let first = self.pixels.first().copied().unwrap_or(Vec2::ZERO);
        let last = self.pixels.last().copied().unwrap_or(first);

        match self.shape {
            RegionShape::Lasso => {
                PlaceRegion::Lasso { points: self.pixels.iter().map(|pixel| [pixel.x, pixel.y]).collect() }
            }
            RegionShape::Circle => PlaceRegion::Circle {
                centres: self.pixels.iter().map(|pixel| [pixel.x, pixel.y]).collect(),
                radius: CIRCLE_SELECT_RADIUS_PIXELS,
            },
            RegionShape::Box => PlaceRegion::Box {
                left: first.x.min(last.x),
                top: first.y.min(last.y),
                right: first.x.max(last.x),
                bottom: first.y.max(last.y),
            },
            RegionShape::Line => PlaceRegion::Line { start: [first.x, first.y], end: [last.x, last.y] },
        }
    }
}

fn region_gesture_of(operation: &PressedOperation) -> Option<(RegionShape, RegionGestureKind)> {
    let PressedOperation::Operator { operator, choice } = operation else { return None };

    let (shape, kind) = match *operator {
        OperatorId::VIEW3D_SELECT_BOX => (RegionShape::Box, RegionGestureKind::Select { mode: region_mode_of(choice) }),
        OperatorId::VIEW3D_SELECT_CIRCLE => {
            (RegionShape::Circle, RegionGestureKind::Select { mode: region_mode_of(choice) })
        }
        OperatorId::VIEW3D_ZOOM_BORDER if !choice.names(ChoiceWord::NoWaitForInput) => {
            (RegionShape::Box, RegionGestureKind::Zoom { out: choice.names(ChoiceWord::ZoomOut) })
        }
        OperatorId::VIEW3D_SELECT_LASSO => {
            (RegionShape::Lasso, RegionGestureKind::Select { mode: region_mode_of(choice) })
        }
        OperatorId::PAINT_MASK_BOX_GESTURE => {
            (RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: mask_value_of(choice) }))
        }
        OperatorId::PAINT_MASK_LASSO_GESTURE => {
            (RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: mask_value_of(choice) }))
        }
        OperatorId::PAINT_HIDE_SHOW => (
            RegionShape::Box,
            RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: choice.names(ChoiceWord::Show) }),
        ),
        OperatorId::PAINT_HIDE_SHOW_LASSO_GESTURE => (
            RegionShape::Lasso,
            RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: choice.names(ChoiceWord::Show) }),
        ),
        OperatorId::SCULPT_FACE_SET_BOX_GESTURE => {
            (RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::FaceSet))
        }
        OperatorId::SCULPT_TRIM_BOX_GESTURE => (
            RegionShape::Box,
            RegionGestureKind::Sculpt(SculptRegionGesture::Trim { join: choice.names(ChoiceWord::Join) }),
        ),
        OperatorId::SCULPT_TRIM_LASSO_GESTURE => (
            RegionShape::Lasso,
            RegionGestureKind::Sculpt(SculptRegionGesture::Trim { join: choice.names(ChoiceWord::Join) }),
        ),
        OperatorId::SCULPT_FACE_SET_LASSO_GESTURE => {
            (RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::FaceSet))
        }
        OperatorId::PAINT_MASK_LINE_GESTURE => {
            (RegionShape::Line, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: mask_value_of(choice) }))
        }
        OperatorId::PAINT_HIDE_SHOW_LINE_GESTURE => (
            RegionShape::Line,
            RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: choice.names(ChoiceWord::Show) }),
        ),
        OperatorId::SCULPT_FACE_SET_LINE_GESTURE => {
            (RegionShape::Line, RegionGestureKind::Sculpt(SculptRegionGesture::FaceSet))
        }
        OperatorId::SCULPT_TRIM_LINE_GESTURE => (
            RegionShape::Line,
            RegionGestureKind::Sculpt(SculptRegionGesture::Trim { join: choice.names(ChoiceWord::Join) }),
        ),
        OperatorId::SCULPT_PROJECT_LINE_GESTURE => {
            (RegionShape::Line, RegionGestureKind::Sculpt(SculptRegionGesture::Project))
        }
        _ => return None,
    };

    Some((shape, kind))
}

fn mask_value_of(choice: &OperatorChoice) -> f32 {
    choice.number_of(ChoiceWord::Value).map_or(1.0, |mask_value| mask_value as f32)
}

fn region_mode_of(choice: &OperatorChoice) -> RegionMode {
    [
        (ChoiceWord::Add, RegionMode::Add),
        (ChoiceWord::Sub, RegionMode::Subtract),
        (ChoiceWord::And, RegionMode::Intersect),
        (ChoiceWord::Xor, RegionMode::Difference),
    ]
    .into_iter()
    .find_map(|(word, mode)| choice.names(word).then_some(mode))
    .unwrap_or(RegionMode::Set)
}

pub fn applied_region_gesture(melyth: &mut MelythEngine, gesture: &RegionGesture) -> bool {
    let region = gesture.pick_region();

    match gesture.kind {
        RegionGestureKind::Select { mode } => {
            let picks_elements =
                matches!(chrome_mode_of(&*melyth.engine.published_snapshot()), ChromeMode::Edit | ChromeMode::Pose);
            let mut meshes_drawn = None;

            if !picks_elements && matches!(region, PlaceRegion::Box { .. }) {
                melyth.with_session(gesture.view, |view, session| {
                    meshes_drawn = view.meshes_drawn_in(session, &region.pick_regions())
                });
            }

            let call = ViewSelectCall::Region { view: gesture.view, shape: gesture.shape, mode, region, meshes_drawn };

            select_in_view(melyth, &call)
        }
        RegionGestureKind::Zoom { out } => {
            let first = gesture.pixels.first().copied().unwrap_or(Vec2::ZERO);
            let last = gesture.pixels.last().copied().unwrap_or(first);
            let mut zoomed = false;

            melyth.with_session(gesture.view, |view, session| {
                zoomed = view.zoom_region(session, [first, last], out, true)
            });

            zoomed
        }
        RegionGestureKind::Sculpt(kind) => sculpt_gesture_in_view(melyth, gesture.view, kind, &region).finished(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_dragged_box_select_row_begins_a_box_gesture_with_the_variant_s_mode() {
        let from = Vec2::new(10.0, 10.0);
        let to = Vec2::new(40.0, 30.0);
        let began = |operation: &str| {
            let operation = PressedOperation::parsed(operation)?;

            RegionGesture::began(1, &operation, from, to).map(|gesture| (gesture.shape, gesture.kind))
        };

        assert_eq!(
            began(OperatorId::VIEW3D_SELECT_BOX.idname()),
            Some((RegionShape::Box, RegionGestureKind::Select { mode: RegionMode::Set }))
        );
        assert_eq!(
            began("view3d.select_box.add"),
            Some((RegionShape::Box, RegionGestureKind::Select { mode: RegionMode::Add }))
        );
        assert_eq!(
            began("view3d.select_box.sub"),
            Some((RegionShape::Box, RegionGestureKind::Select { mode: RegionMode::Subtract }))
        );
        assert_eq!(
            began("view3d.select_box.and"),
            Some((RegionShape::Box, RegionGestureKind::Select { mode: RegionMode::Intersect }))
        );
        assert_eq!(
            began(OperatorId::VIEW3D_SELECT_LASSO.idname()),
            Some((RegionShape::Lasso, RegionGestureKind::Select { mode: RegionMode::Set }))
        );
        assert_eq!(began("view3d.select_boxes"), None, "a longer id is another operator");
        assert_eq!(began("view3d.select.deselect_all"), None, "a click select is no region gesture");
        assert!(RegionGesture::names_region_operation(&PressedOperation::of_choice(
            OperatorId::VIEW3D_SELECT_BOX,
            OperatorChoice::of_word(ChoiceWord::Add),
        )));
        assert!(
            RegionGesture::names_region_operation(&PressedOperation::of_operator(OperatorId::VIEW3D_SELECT_CIRCLE)),
            "C waits for the pointer (wait_for_input defaults to True, view3d_select.cc)"
        );
        assert!(!RegionGesture::names_region_operation(&PressedOperation::of_choice(
            OperatorId::VIEW3D_SELECT_CIRCLE,
            OperatorChoice::of_word(ChoiceWord::NoWaitForInput),
        )));
        assert_eq!(
            began("view3d.zoom_border.zoom_out"),
            Some((RegionShape::Box, RegionGestureKind::Zoom { out: true })),
            "Shift B waits for the box to zoom to (view3d_zoom_border_exec)"
        );
        assert_eq!(
            began("view3d.select_circle.sub"),
            Some((RegionShape::Circle, RegionGestureKind::Select { mode: RegionMode::Subtract }))
        );
    }

    #[test]
    fn sculpt_line_tool_bindings_begin_line_gestures_from_the_press_to_the_pointer() {
        let from = Vec2::new(10.0, 10.0);
        let to = Vec2::new(40.0, 30.0);
        let began = |operation: &str| {
            let operation = PressedOperation::parsed(operation)?;

            RegionGesture::began(1, &operation, from, to)
        };
        let lines = [
            ("paint.mask_line_gesture", SculptRegionGesture::Mask { value: 1.0 }),
            ("paint.mask_line_gesture.value_0", SculptRegionGesture::Mask { value: 0.0 }),
            ("paint.hide_show_line_gesture", SculptRegionGesture::Visibility { show: false }),
            ("paint.hide_show_line_gesture.show", SculptRegionGesture::Visibility { show: true }),
            ("sculpt.face_set_line_gesture", SculptRegionGesture::FaceSet),
            ("sculpt.trim_line_gesture", SculptRegionGesture::Trim { join: false }),
            ("sculpt.project_line_gesture", SculptRegionGesture::Project),
        ];

        for (operation, kind) in lines {
            let Some(mut gesture) = began(operation) else { panic!("{operation} began no gesture") };

            assert_eq!((gesture.shape, gesture.kind), (RegionShape::Line, RegionGestureKind::Sculpt(kind)));

            gesture.followed_to(Vec2::new(50.0, 45.0));

            assert_eq!(gesture.pick_region(), PlaceRegion::Line { start: [10.0, 10.0], end: [50.0, 45.0] });
        }

        assert_eq!(
            began("sculpt.face_set_lasso_gesture").map(|gesture| (gesture.shape, gesture.kind)),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::FaceSet)))
        );
    }

    #[test]
    fn sculpt_box_and_lasso_tool_bindings_begin_matching_sculpt_region_gestures() {
        let from = Vec2::new(10.0, 10.0);
        let to = Vec2::new(40.0, 30.0);
        let began = |operation: &str| {
            let operation = PressedOperation::parsed(operation)?;

            RegionGesture::began(1, &operation, from, to).map(|gesture| (gesture.shape, gesture.kind))
        };

        assert_eq!(
            began("sculpt.face_set_box_gesture"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::FaceSet)))
        );
        assert_eq!(
            began("paint.hide_show"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: false })))
        );
        assert_eq!(
            began("paint.hide_show.show"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: true })))
        );
        assert_eq!(
            began("paint.mask_box_gesture"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: 1.0 })))
        );
        assert_eq!(
            began("paint.mask_box_gesture.value_0"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: 0.0 })))
        );
        assert_eq!(
            began("sculpt.trim_box_gesture"),
            Some((RegionShape::Box, RegionGestureKind::Sculpt(SculptRegionGesture::Trim { join: false })))
        );
        assert_eq!(
            began("paint.hide_show_lasso_gesture"),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: false })))
        );
        assert_eq!(
            began("paint.hide_show_lasso_gesture.show"),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Visibility { show: true })))
        );
        assert_eq!(
            began("paint.mask_lasso_gesture"),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: 1.0 })))
        );
        assert_eq!(
            began("paint.mask_lasso_gesture.value_0"),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Mask { value: 0.0 })))
        );
        assert_eq!(
            began("sculpt.trim_lasso_gesture"),
            Some((RegionShape::Lasso, RegionGestureKind::Sculpt(SculptRegionGesture::Trim { join: false })))
        );
    }

    #[test]
    fn a_box_follows_its_last_corner_and_a_lasso_keeps_every_point() {
        let mut box_gesture = RegionGesture::began(
            1,
            &PressedOperation::of_operator(OperatorId::VIEW3D_SELECT_BOX),
            Vec2::new(50.0, 50.0),
            Vec2::new(60.0, 60.0),
        )
        .unwrap_or_else(|| panic!("box select begins a gesture"));

        box_gesture.followed_to(Vec2::new(20.0, 80.0));

        assert_eq!(box_gesture.pick_region(), PlaceRegion::Box { left: 20.0, top: 50.0, right: 50.0, bottom: 80.0 });

        let mut lasso = RegionGesture::began(
            1,
            &PressedOperation::of_operator(OperatorId::VIEW3D_SELECT_LASSO),
            Vec2::new(0.0, 0.0),
            Vec2::new(5.0, 0.0),
        )
        .unwrap_or_else(|| panic!("lasso select begins a gesture"));

        lasso.followed_to(Vec2::new(5.0, 5.0));

        assert_eq!(lasso.pick_region(), PlaceRegion::Lasso { points: vec![[0.0, 0.0], [5.0, 0.0], [5.0, 5.0]] });
    }

    #[test]
    fn the_circle_tool_paints_from_its_press_and_never_waits_for_another() {
        let tool = PressedOperation::of_choice(
            OperatorId::VIEW3D_SELECT_CIRCLE,
            OperatorChoice::of_word(ChoiceWord::NoWaitForInput),
        );
        let painted = RegionGesture::began(1, &tool, Vec2::new(10.0, 10.0), Vec2::new(10.0, 10.0));

        assert!(RegionGesture::paints_from_press(&tool));
        assert!(!RegionGesture::names_region_operation(&tool));
        assert_eq!(painted.map(|gesture| gesture.shape), Some(RegionShape::Circle));
        assert!(!RegionGesture::paints_from_press(&PressedOperation::of_operator(OperatorId::VIEW3D_SELECT_CIRCLE)));
    }

    #[test]
    fn a_circle_selects_along_the_whole_drag_path_not_only_where_it_ends() {
        let mut circle = RegionGesture::began(
            1,
            &PressedOperation::of_operator(OperatorId::VIEW3D_SELECT_CIRCLE),
            Vec2::new(10.0, 10.0),
            Vec2::new(20.0, 10.0),
        )
        .unwrap_or_else(|| panic!("a waiting circle select begins a gesture"));

        circle.followed_to(Vec2::new(30.0, 15.0));

        assert_eq!(
            circle.pick_region(),
            PlaceRegion::Circle {
                centres: vec![[10.0, 10.0], [20.0, 10.0], [30.0, 15.0]],
                radius: CIRCLE_SELECT_RADIUS_PIXELS
            }
        );
    }
}
