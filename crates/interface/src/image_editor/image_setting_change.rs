use melyth_action_values::grease_pencil::image::data::{GeneratedImageType, ImageAlphaMode, ImageSource};
use melyth_action_values::grease_pencil::image::views::{ImageStereoFormat, ImageViewsFormat};
use melyth_actions::data::FileAction;

#[derive(Clone, Debug, PartialEq)]
pub enum ImageSetting {
    Name(String),
    Filepath(String),
    Source(ImageSource),
    ColourSpace(String),
    AlphaMode(ImageAlphaMode),
    UseViewAsRender(bool),
    UseHalfPrecision(bool),
    SeamMargin(i32),
    DisplayAspect([f32; 2]),
    UseMultiview(bool),
    ViewsFormat(ImageViewsFormat),
    Stereo3dFormat(ImageStereoFormat),
    GeneratedWidth(u32),
    GeneratedHeight(u32),
    GeneratedType(GeneratedImageType),
    GeneratedFloat(bool),
    GeneratedColour([f32; 4]),
    FrameDuration(i32),
    FrameStart(i32),
    FrameOffset(i32),
    UseCyclic(bool),
    UseAutoRefresh(bool),
    UseDeinterlace(bool),
}

pub fn image_settings_action(image: u64, setting: ImageSetting) -> FileAction {
    let mut changed = FileAction::SetImageSettings {
        image,
        name: None,
        fake_user: None,
        source: None,
        filepath: None,
        colour_space: None,
        alpha_mode: None,
        use_view_as_render: None,
        use_half_precision: None,
        seam_margin: None,
        display_aspect: None,
        use_multiview: None,
        views_format: None,
        stereo_3d_format: None,
        generated_width: None,
        generated_height: None,
        generated_type: None,
        generated_float: None,
        generated_color: None,
        frame_duration: None,
        frame_start: None,
        frame_offset: None,
        use_cyclic: None,
        use_auto_refresh: None,
        use_deinterlace: None,
    };
    let FileAction::SetImageSettings {
        name,
        filepath,
        source,
        colour_space,
        alpha_mode,
        use_view_as_render,
        use_half_precision,
        seam_margin,
        display_aspect,
        use_multiview,
        views_format,
        stereo_3d_format,
        generated_width,
        generated_height,
        generated_type,
        generated_float,
        generated_color,
        frame_duration,
        frame_start,
        frame_offset,
        use_cyclic,
        use_auto_refresh,
        use_deinterlace,
        ..
    } = &mut changed
    else {
        return changed;
    };

    match setting {
        ImageSetting::Name(chosen) => *name = Some(chosen),
        ImageSetting::Filepath(chosen) => *filepath = Some(chosen),
        ImageSetting::Source(chosen) => *source = Some(chosen),
        ImageSetting::ColourSpace(chosen) => *colour_space = Some(chosen),
        ImageSetting::AlphaMode(chosen) => *alpha_mode = Some(chosen),
        ImageSetting::UseViewAsRender(chosen) => *use_view_as_render = Some(chosen),
        ImageSetting::UseHalfPrecision(chosen) => *use_half_precision = Some(chosen),
        ImageSetting::SeamMargin(chosen) => *seam_margin = Some(chosen),
        ImageSetting::DisplayAspect(chosen) => *display_aspect = Some(chosen),
        ImageSetting::UseMultiview(chosen) => *use_multiview = Some(chosen),
        ImageSetting::ViewsFormat(chosen) => *views_format = Some(chosen),
        ImageSetting::Stereo3dFormat(chosen) => *stereo_3d_format = Some(chosen),
        ImageSetting::GeneratedWidth(chosen) => *generated_width = Some(chosen),
        ImageSetting::GeneratedHeight(chosen) => *generated_height = Some(chosen),
        ImageSetting::GeneratedType(chosen) => *generated_type = Some(chosen),
        ImageSetting::GeneratedFloat(chosen) => *generated_float = Some(chosen),
        ImageSetting::GeneratedColour(chosen) => *generated_color = Some(chosen),
        ImageSetting::FrameDuration(chosen) => *frame_duration = Some(chosen),
        ImageSetting::FrameStart(chosen) => *frame_start = Some(chosen),
        ImageSetting::FrameOffset(chosen) => *frame_offset = Some(chosen),
        ImageSetting::UseCyclic(chosen) => *use_cyclic = Some(chosen),
        ImageSetting::UseAutoRefresh(chosen) => *use_auto_refresh = Some(chosen),
        ImageSetting::UseDeinterlace(chosen) => *use_deinterlace = Some(chosen),
    }

    changed
}
