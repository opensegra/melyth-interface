use melyth_action_values::io::export::property::PropertyValue;
use melyth_action_values::rigging::object::kind::ObjectKind;
use melyth_engine_session::object_facts::ObjectFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;

use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::IMAGE_INFORMATION;
use crate::region::path_key_quoting::quoted;
use crate::region::strip_tab_reading::read_property;

const HAS_ALPHA: &str = "ImageForm.has_alpha";
const NOT_LOADED: &str = "Can't Load Image";
const OUTPUT_SETTINGS: &str = "scene.render.image_settings";
const OVERRIDE: &str = "OVERRIDE";
const BYTE_ALPHA_BITS: i64 = 32;
const FLOAT_ALPHA_BITS: i64 = 128;

pub fn read_name(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    match read_property(engine, path)? {
        PropertyValue::Text(name) | PropertyValue::Choice(name) if !name.is_empty() => Some(name),
        _ => None,
    }
}

pub fn output_overrides_colours(engine: &dyn SnapshotReads) -> bool {
    read_name(engine, &format!("{OUTPUT_SETTINGS}.color_management")).is_some_and(|choice| choice == OVERRIDE)
}

pub fn output_colour_roots(engine: &dyn SnapshotReads) -> Vec<(&'static str, String)> {
    let mut roots = vec![("output:Stereo3dFormat", format!("{OUTPUT_SETTINGS}.stereo_3d_format"))];

    if output_overrides_colours(engine) {
        roots.push(("output:ColorManagedViewSettings", format!("{OUTPUT_SETTINGS}.view_settings")));
        roots.push(("output:ColorManagedDisplaySettings", format!("{OUTPUT_SETTINGS}.display_settings")));
    }

    roots
}

fn roots_of_image(
    [image, user, colours]: [&'static str; 3],
    name: &str,
    user_root: String,
) -> [(&'static str, String); 3] {
    let root = format!("images[\"{}\"]", quoted(name));

    [(colours, format!("{root}.colorspace_settings")), (image, root), (user, user_root)]
}

pub fn empty_image_roots(engine: &dyn SnapshotReads, object: &ObjectFacts) -> Vec<(&'static str, String)> {
    let root = format!("objects[\"{}\"]", quoted(&object.name));

    if !matches!(object.kind, ObjectKind::Empty { .. }) {
        return Vec::new();
    }

    let Some(image) = read_name(engine, &format!("{root}.data")) else { return Vec::new() };
    let owners = ["data:Image", "data:ImageUser", "data:ColorManagedInputColorspaceSettings"];

    roots_of_image(owners, &image, format!("{root}.image_user")).into()
}

fn described_pixels(size: &[i64], is_float: bool, has_alpha: bool) -> String {
    let [width_pixels, height_pixels] = size else { return NOT_LOADED.to_owned() };

    if *width_pixels == 0 || *height_pixels == 0 {
        return NOT_LOADED.to_owned();
    }

    let channels = if has_alpha { "RGBA" } else { "RGB" };
    let depth = if is_float { "float" } else { "byte" };

    format!("{width_pixels} x {height_pixels}, {channels} {depth}")
}

pub fn add_texture_image(
    engine: &dyn SnapshotReads,
    texture_root: &str,
    content: &mut PropertiesContent,
) -> Vec<(&'static str, String)> {
    let Some(image) = read_name(engine, &format!("{texture_root}.image")) else { return Vec::new() };
    let owners = ["texture:Image", "texture:ImageUser", "texture:ColorManagedInputColorspaceSettings"];
    let roots = roots_of_image(owners, &image, format!("{texture_root}.image_user"));
    let image_root = format!("images[\"{}\"]", quoted(&image));
    let read = |field: &str| read_property(engine, &format!("{image_root}.{field}"));
    let size = match read("size") {
        Some(PropertyValue::Ints(size)) => size,
        _ => Vec::new(),
    };
    let is_float = matches!(read("is_float"), Some(PropertyValue::Boolean(true)));
    let alpha_bits = if is_float { FLOAT_ALPHA_BITS } else { BYTE_ALPHA_BITS };
    let has_alpha = matches!(read("depth"), Some(PropertyValue::Int(bits)) if bits == alpha_bits);

    content.local_values.push((HAS_ALPHA.to_owned(), ShownValue::Flag(has_alpha)));
    content.computed_texts.push((IMAGE_INFORMATION.to_owned(), described_pixels(&size, is_float, has_alpha)));

    roots.into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loaded_image_names_its_size_and_channels() {
        assert_eq!(described_pixels(&[640, 480], false, true), "640 x 480, RGBA byte");
        assert_eq!(described_pixels(&[8, 8], true, false), "8 x 8, RGB float");
    }

    #[test]
    fn an_image_without_pixels_says_so() {
        assert_eq!(described_pixels(&[0, 0], false, false), NOT_LOADED);
        assert_eq!(described_pixels(&[], false, false), NOT_LOADED);
    }
}
