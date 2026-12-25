use melyth_action_values::operator_connection::OperatorId;
use melyth_action_values::operator_connection::choice::{ChoicePart, OperatorChoice};
use melyth_action_values::operator_connection::choice_words::ChoiceWord;
use melyth_interface::glyph_atlas::GlyphAtlas;
use melyth_interface::hit_path::pressed_operation::PressedOperation;
use melyth_interface::hit_path::region_event::RegionEvent;
use melyth_interface::image_editor::armed_image_box::ArmedImageBox;
use melyth_interface::image_editor::image_editor_region::ImageEditorRegion;
use melyth_interface::image_editor::image_editor_snapshot::{ImageEditorSnapshot, ImageEntry, ShownPicture};
use melyth_interface::image_editor::image_view_actions::ImageViewAction;
use melyth_interface::image_editor::uv_editor_tools::BoxPurpose;
use melyth_interface::layout::region_view::RegionView;
use melyth_interface_draw::point_rect::RegionPoint;

const SYSTEM_FONT_PATH: &str = "/System/Library/Fonts/SFNS.ttf";
const REGION_VIEW: RegionView = RegionView { width_points: 1200.0, height_points: 700.0, scroll_y_points: 0.0 };
const TOLERANCE: f64 = 1e-6;

type TestOutcome = Result<(), Box<dyn std::error::Error>>;

fn region_showing(picture: Option<ShownPicture>) -> Result<ImageEditorRegion, Box<dyn std::error::Error>> {
    let mut atlas = GlyphAtlas::new(&std::fs::read(SYSTEM_FONT_PATH)?, 2.0)?;
    let mut region = ImageEditorRegion::new(false);

    region.respond(&RegionEvent::Resized {
        width_points: REGION_VIEW.width_points,
        height_points: REGION_VIEW.height_points,
        pixels_per_point: 2.0,
    });
    region.adopt(ImageEditorSnapshot {
        images: vec![ImageEntry { id: 7, name: "Checker".to_owned(), ..ImageEntry::default() }].into(),
        active_texture_image: Some(7),
        picture,
        ..ImageEditorSnapshot::default()
    });
    region.laid_out(&REGION_VIEW, &mut atlas);

    Ok(region)
}

fn checker() -> Option<ShownPicture> {
    Some(ShownPicture { image: 7, width_pixels: 512, height_pixels: 256, display_aspect: [1.0, 1.0], has_pixels: true })
}

fn read(operator: OperatorId, choice: OperatorChoice) -> Option<ImageViewAction> {
    ImageViewAction::of_operation(&PressedOperation::of_choice(operator, choice))
}

#[test]
fn view_operators_read_as_view_actions() {
    let half = OperatorChoice::of_parts(vec![ChoicePart::Number { word: ChoiceWord::Ratio, number: 0.5 }]);

    assert_eq!(read(OperatorId::IMAGE_VIEW_ALL, OperatorChoice::default()), Some(ImageViewAction::FrameAll));
    assert_eq!(
        read(OperatorId::IMAGE_VIEW_ALL, OperatorChoice::of_word(ChoiceWord::FitView)),
        Some(ImageViewAction::ZoomToFit)
    );
    assert_eq!(
        read(OperatorId::IMAGE_VIEW_ZOOM_RATIO, half),
        Some(ImageViewAction::ZoomRatio { numerator: 0.5, denominator: 1.0 })
    );
    assert_eq!(read(OperatorId::NODE_VIEW_ALL, OperatorChoice::default()), None);
}

#[test]
fn three_zoom_steps_double_the_picture() -> TestOutcome {
    let mut region = region_showing(checker())?;
    let before = region.view_transform().zoom;

    for _ in 0..3 {
        assert!(region.navigate_view(ImageViewAction::ZoomIn));
    }

    assert!((region.view_transform().zoom - 2.0 * before).abs() < TOLERANCE);

    Ok(())
}

#[test]
fn a_zoom_ratio_keeps_the_centre_on_a_whole_pixel_wherever_the_pointer_is() -> TestOutcome {
    let mut region = region_showing(checker())?;
    let at = RegionPoint { x: 700.0, y: 300.0 };

    region.respond(&RegionEvent::Scrolled { point: at, delta_x_points: 10.3, delta_y_points: 0.0 });

    let centre = region.view_transform().centre;

    assert!(region.navigate_view(ImageViewAction::ZoomRatio { numerator: 2.0, denominator: 1.0 }));

    let zoomed = region.view_transform();

    assert!((zoomed.zoom - 2.0).abs() < TOLERANCE);
    assert!((zoomed.centre.x_pixels - centre.x_pixels.trunc()).abs() < TOLERANCE);
    assert!((zoomed.centre.y_pixels - centre.y_pixels.trunc()).abs() < TOLERANCE);

    Ok(())
}

#[test]
fn scrolling_moves_the_picture_with_the_fingers() -> TestOutcome {
    let mut region = region_showing(checker())?;
    let before = region.view_transform().image_rect();

    region.respond(&RegionEvent::Scrolled {
        point: RegionPoint { x: 700.0, y: 300.0 },
        delta_x_points: 12.0,
        delta_y_points: 8.0,
    });

    let after = region.view_transform().image_rect();

    assert!((after.x - before.x - 12.0).abs() < 0.01, "from {before:?} to {after:?}");
    assert!((after.y - before.y - 8.0).abs() < 0.01, "from {before:?} to {after:?}");

    Ok(())
}

#[test]
fn zoom_region_waits_for_a_box_only_over_a_picture() -> TestOutcome {
    let mut empty = region_showing(None)?;
    let mut region = region_showing(checker())?;

    assert!(!empty.arm_box(ArmedImageBox::Zoom));

    assert!(region.arm_box(ArmedImageBox::Zoom));
    assert_eq!(region.settings().boxing, Some(BoxPurpose::Zoom));
    assert!(!region.arm_box(ArmedImageBox::CustomRegion), "the user region is set in Edit Mode");

    Ok(())
}
