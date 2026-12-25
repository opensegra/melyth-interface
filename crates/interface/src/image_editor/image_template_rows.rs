use crate::hit_path::pressed_operation::PressedOperation;
use crate::image_editor_drawing::image_editor_widgets::choice_option;
use melyth_action_values::operator_connection::OperatorId;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_interface_draw::layout_tree::{ChoiceOption, PropertyControl};

use crate::image_editor::image_editor_controls::{
    ALPHA_MODE, ANIMATED_AUTO_REFRESH, ANIMATED_CYCLIC, ANIMATED_DEINTERLACE, ANIMATED_FRAMES, ANIMATED_OFFSET,
    ANIMATED_START, COLOUR_SPACE, GENERATED_COLOUR, GENERATED_FLOAT, GENERATED_HEIGHT, GENERATED_KIND, GENERATED_WIDTH,
    HALF_PRECISION, IMAGE_FILEPATH, IMAGE_SOURCE, ImageEditorPress, SEAM_MARGIN, STEREO_ANAGLYPH, STEREO_CROSSEYED,
    STEREO_DISPLAY_MODE, STEREO_INTERLACE, STEREO_INTERLACE_SWAP, STEREO_SQUEEZED, USE_MULTIVIEW, VIEW_AS_RENDER,
    VIEWS_FORMAT,
};
use crate::image_editor::image_editor_shown::{
    ALPHA_MODES, ANAGLYPH_TYPES, GeneratedKindShown, INDIVIDUAL_VIEWS, INTERLACE_TYPES, ImageDetails, ImageSourceShown,
    MultiViewShown, STEREO_DISPLAY_MODES, STEREO_VIEWS,
};
use crate::image_editor::image_editor_snapshot::{ImageEditorSnapshot, ShownPicture};
use crate::image_editor::image_forms::{DrawnRows, IMAGE_FORM, ImageForm};

const LARGEST_GENERATED_SIDE: f64 = 65536.0;
const LARGEST_SEAM_MARGIN: f64 = 64.0;
const LARGEST_IMAGE_FRAME: f64 = 1_048_574.0;
const INDIVIDUAL_TITLE: &str = "Individual";
const STEREO_TITLE: &str = "Stereo 3D";

const NO_IMAGE: &str = "form.no_image";
const UNLOADED: &str = "form.unloaded";
const LOADED: &str = "form.loaded";
const DIRTY: &str = "form.dirty";
const ANIMATED: &str = "form.animated";
const MOVIE: &str = "form.movie";
const MISSING_DRIVER: &str = "form.missing_driver";
const DRIVER_REASON: &str = "form.driver_reason";
const HAS_MOVIE_LENGTH: &str = "form.has_movie_length";
const GENERATED: &str = "form.generated";
const PACKED: &str = "form.packed";
const PIXELS: &str = "form.pixels";
const SCENE_VIEWS: &str = "form.scene_views";
const FLOAT: &str = "form.float";

fn whole_control(minimum: f64, maximum: f64) -> PropertyControl {
    PropertyControl::Number { minimum, maximum, step: 1.0, precision: 0, unit: None, soft_range: None }
}

fn choice_control(options: Vec<ChoiceOption>, expanded: bool) -> PropertyControl {
    PropertyControl::Choice { options, expanded }
}

fn named_options(names: &[(&str, &str)]) -> Vec<ChoiceOption> {
    names.iter().map(|(identifier, title)| choice_option(identifier, title, None)).collect()
}

fn whole(number: impl Into<f64>) -> ShownValue {
    ShownValue::Real(number.into())
}

fn choice(identifier: &str) -> ShownValue {
    ShownValue::Choice(identifier.to_owned())
}

fn animated_form(form: ImageForm, details: &ImageDetails) -> ImageForm {
    let animated = &details.animated;
    let frames = (-LARGEST_IMAGE_FRAME, LARGEST_IMAGE_FRAME);
    let movie = details.source == ImageSourceShown::Movie;
    let reason = animated.missing_driver.as_deref().filter(|_| movie && details.source.is_animated());

    form.flagged(ANIMATED, details.source.is_animated())
        .flagged(MOVIE, movie)
        .flagged(MISSING_DRIVER, reason.is_some())
        .texted(DRIVER_REASON, reason.unwrap_or_default())
        .flagged(HAS_MOVIE_LENGTH, animated.movie_frame_count > 0)
        .pressed(ImageEditorPress::MovieDriverInstall.into())
        .pressed(ImageEditorPress::MatchMovieLength.into())
        .controlled(ANIMATED_FRAMES, whole_control(0.0, LARGEST_IMAGE_FRAME), whole(animated.frame_duration))
        .controlled(ANIMATED_START, whole_control(frames.0, frames.1), whole(animated.frame_start))
        .controlled(ANIMATED_OFFSET, whole_control(frames.0, frames.1), whole(animated.frame_offset))
        .shown(ANIMATED_CYCLIC, ShownValue::Flag(animated.uses_cyclic))
        .shown(ANIMATED_AUTO_REFRESH, ShownValue::Flag(animated.uses_auto_refresh))
        .shown(ANIMATED_DEINTERLACE, ShownValue::Flag(animated.uses_deinterlace))
}

fn generated_form(form: ImageForm, details: &ImageDetails) -> ImageForm {
    let generated = details.generated;
    let sides = whole_control(1.0, LARGEST_GENERATED_SIDE);
    let kinds =
        GeneratedKindShown::ALL.iter().map(|kind| choice_option(kind.identifier(), kind.title(), None)).collect();

    form.controlled(GENERATED_WIDTH, sides.clone(), whole(generated.width_pixels))
        .controlled(GENERATED_HEIGHT, sides, whole(generated.height_pixels))
        .shown(GENERATED_FLOAT, ShownValue::Flag(generated.is_float))
        .controlled(GENERATED_KIND, choice_control(kinds, true), choice(generated.kind.identifier()))
        .shown(GENERATED_COLOUR, ShownValue::Reals(generated.colour.map(f64::from).to_vec()))
}

fn file_form(form: ImageForm, details: &ImageDetails, picture: &ShownPicture) -> ImageForm {
    form.flagged(PACKED, details.is_packed)
        .shown(IMAGE_FILEPATH, ShownValue::Text(details.filepath.clone()))
        .pressed(ImageEditorPress::PackToggle.into())
        .pressed(PressedOperation::of_operator(OperatorId::IMAGE_REPLACE))
        .pressed(ImageEditorPress::Reload.into())
        .texted(PIXELS, &details.described_pixels(picture.width_pixels, picture.height_pixels))
}

fn multiview_form(form: ImageForm, multiview: &MultiViewShown) -> ImageForm {
    let stereo = &multiview.stereo;
    let formats = named_options(&[(INDIVIDUAL_VIEWS, INDIVIDUAL_TITLE), (STEREO_VIEWS, STEREO_TITLE)]);

    form.flagged(SCENE_VIEWS, multiview.scene_uses_views)
        .shown(USE_MULTIVIEW, ShownValue::Flag(multiview.uses_multiview))
        .controlled(VIEWS_FORMAT, choice_control(formats, true), choice(&multiview.views_format))
        .controlled(
            STEREO_DISPLAY_MODE,
            choice_control(named_options(&STEREO_DISPLAY_MODES), false),
            choice(&stereo.display_mode),
        )
        .controlled(
            STEREO_ANAGLYPH,
            choice_control(named_options(&ANAGLYPH_TYPES), false),
            choice(&stereo.anaglyph_type),
        )
        .controlled(
            STEREO_INTERLACE,
            choice_control(named_options(&INTERLACE_TYPES), false),
            choice(&stereo.interlace_type),
        )
        .shown(STEREO_INTERLACE_SWAP, ShownValue::Flag(stereo.uses_interlace_swap))
        .shown(STEREO_CROSSEYED, ShownValue::Flag(stereo.uses_crosseyed))
        .shown(STEREO_SQUEEZED, ShownValue::Flag(stereo.uses_squeezed_frame))
}

fn colour_form(form: ImageForm, details: &ImageDetails, colour_spaces: &[String]) -> ImageForm {
    let spaces = colour_spaces.iter().map(|name| choice_option(name, name, None)).collect();

    form.flagged(FLOAT, details.is_float)
        .controlled(COLOUR_SPACE, choice_control(spaces, false), choice(&details.colour_space))
        .controlled(ALPHA_MODE, choice_control(named_options(&ALPHA_MODES), false), choice(&details.alpha_mode))
        .shown(HALF_PRECISION, ShownValue::Flag(details.uses_half_precision))
        .shown(VIEW_AS_RENDER, ShownValue::Flag(details.uses_view_as_render))
        .controlled(SEAM_MARGIN, whole_control(0.0, LARGEST_SEAM_MARGIN), whole(details.seam_margin_pixels))
}

fn image_form(details: &ImageDetails, picture: &ShownPicture, colour_spaces: &[String]) -> ImageForm {
    let sources = ImageSourceShown::CHOSEN
        .iter()
        .map(|source| choice_option(source.identifier(), source.title(), None))
        .collect();
    let form = ImageForm::plain()
        .flagged(LOADED, true)
        .flagged(DIRTY, details.is_dirty)
        .flagged(GENERATED, details.source == ImageSourceShown::Generated)
        .pressed(ImageEditorPress::Save.into())
        .controlled(IMAGE_SOURCE, choice_control(sources, false), choice(details.source.identifier()));
    let form = animated_form(form, details);
    let form = generated_form(form, details);
    let form = file_form(form, details, picture);
    let form = multiview_form(form, &details.multiview);

    colour_form(form, details, colour_spaces)
}

pub fn image_template_rows(snapshot: &ImageEditorSnapshot) -> DrawnRows {
    let form = match (&snapshot.details, &snapshot.picture) {
        (Some(details), Some(picture)) => image_form(details, picture, &snapshot.colour_spaces),
        (Some(_), None) => ImageForm::default().flagged(UNLOADED, true),
        _ => ImageForm::default().flagged(NO_IMAGE, true),
    };

    form.drawn(IMAGE_FORM)
}
