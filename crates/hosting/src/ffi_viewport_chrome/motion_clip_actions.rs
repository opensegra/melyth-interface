use std::path::Path;

use melyth_action_values::document::part::id::PartId;
use melyth_actions::actions_rigging::MotionLibraryAction;
use melyth_actions::operator_ids::Action;

const FALLBACK_CLIP_NAME: &str = "clip";
const BVH_METRES_PER_UNIT: f32 = 1.0;
const FLOOR_HEIGHT_METRES: f32 = 0.0;

pub fn motion_clip_import_action(path: &str) -> Action {
    let clip_name = Path::new(path)
        .file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .unwrap_or(FALLBACK_CLIP_NAME)
        .to_owned();

    Action::MotionLibrary(MotionLibraryAction::ImportMotionLibraryClipFromBvh {
        clip_name,
        path: path.to_owned(),
        metres_per_unit: BVH_METRES_PER_UNIT,
        source: String::new(),
        licence: String::new(),
    })
}

pub fn motion_clip_apply_action(armature_part: PartId, clip_name: &str) -> Action {
    Action::MotionLibrary(MotionLibraryAction::ApplyMotionLibraryClip {
        armature_part: armature_part.0,
        clip_name: clip_name.to_owned(),
        floor_height_metres: FLOOR_HEIGHT_METRES,
        foot_support_height_metres: None,
        seat_height_metres: None,
    })
}

pub fn motion_clip_remove_action(clip_name: &str) -> Action {
    Action::MotionLibrary(MotionLibraryAction::RemoveMotionLibraryClip { clip_name: clip_name.to_owned() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picked_file_becomes_a_clip_named_after_it_with_no_licence() {
        let Action::MotionLibrary(MotionLibraryAction::ImportMotionLibraryClipFromBvh { clip_name, licence, source, .. }) =
            motion_clip_import_action("/motion/walk_forward.bvh")
        else {
            panic!("not an import");
        };

        assert_eq!(clip_name, "walk_forward");
        assert!(licence.is_empty() && source.is_empty());
    }

    #[test]
    fn applying_a_clip_names_the_armature_and_leaves_the_marks_to_the_action() {
        let Action::MotionLibrary(MotionLibraryAction::ApplyMotionLibraryClip {
            armature_part,
            foot_support_height_metres,
            seat_height_metres,
            ..
        }) = motion_clip_apply_action(PartId(7), "walk")
        else {
            panic!("not an apply");
        };

        assert_eq!(armature_part, 7);
        assert_eq!((foot_support_height_metres, seat_height_metres), (None, None));
    }
}
