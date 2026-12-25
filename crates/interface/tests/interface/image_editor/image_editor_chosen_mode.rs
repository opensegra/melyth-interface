use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_screen_values::workspace::image_editor_mode::ImageEditorMode;

#[test]
fn a_chosen_mode_replaces_the_one_the_engine_implies_and_mask_edits_masks() {
    let mut region = ImageEditorRegion::new(false);

    assert_eq!(region.settings().mode(false), ImageEditorMode::View);
    assert!(!region.edits_masks());

    region.choose_mode(ImageEditorMode::Paint);

    assert_eq!(region.settings().chosen_mode, Some(ImageEditorMode::Paint));
    assert_eq!(region.settings().mode(false), ImageEditorMode::Paint);
    assert!(!region.edits_masks());

    region.choose_mode(ImageEditorMode::Mask);

    assert_eq!(region.settings().mode(true), ImageEditorMode::Mask);
    assert!(region.edits_masks());

    region.choose_mode(ImageEditorMode::View);

    assert_eq!(region.settings().mode(true), ImageEditorMode::View);
    assert!(!region.edits_masks());
}
