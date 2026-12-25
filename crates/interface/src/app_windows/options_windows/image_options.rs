use melyth_action_values::grease_pencil::tool::image_file::ImageMediaType;
use melyth_action_values::grease_pencil::tool::image_file::Jpeg2000Codec;
use melyth_action_values::grease_pencil::tool::image_file::TiffCodec;
use melyth_interface_draw::layout_tree::ChoiceOption;

use crate::app_windows::app_window_snapshot::AppWindowSnapshot;
use crate::app_windows::form_table::form_of_typed_table;
use crate::app_windows::options_windows::option_rows::typed_options;
use crate::panels::panel_row::RegionLayout;

const IMAGE_EXPORT_FORM: &str = include_str!("../../../data/interface/forms/options_image_export.tsv");

fn image_choice_options(field: &str) -> Vec<ChoiceOption> {
    match field {
        "media_type" => typed_options(&ImageMediaType::ALL, ImageMediaType::title),
        "jpeg2000_codec" => typed_options(&Jpeg2000Codec::ALL, Jpeg2000Codec::title),
        "tiff_codec" => typed_options(&TiffCodec::ALL, TiffCodec::title),
        _ => Vec::new(),
    }
}

pub fn image_export_layout(snapshot: &AppWindowSnapshot) -> RegionLayout {
    form_of_typed_table(IMAGE_EXPORT_FORM, snapshot, image_choice_options)
}
