use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::document::light_id::LightId;
use melyth_action_values::document::material_id::MaterialId;
use melyth_action_values::document::preview_subject::PreviewSubject;
use melyth_engine_session::picture_source::PictureSource;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_interface::region::melyth_region_previews::{PropertiesPreview, wanted_previews};
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::render_interface_region::retained_window::RetainedWindow;
use melyth_interface::screen::melyth_screen_pictures::{transparent_texels, upload_preview};
use melyth_interface_draw::draw_list::PictureId;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;

pub fn upload_engine_pictures(
    melyth: &mut MelythEngine,
    surface: &mut RetainedWindow,
    wanted: &[(PictureId, PictureSource)],
) {
    for (picture, source) in wanted {
        if let PictureSource::DataPreview(_) | PictureSource::TexturePreview(_) = source {
            if let Some(preview) = melyth.engine.picture_pixels(source) {
                upload_preview(surface, *picture, &preview, source.shows_transparency());
            }

            continue;
        }

        let revision = melyth.engine.picture_revision(source);
        if surface.picture_revision(*picture) == Some(revision) {
            continue;
        }
        let Some(shown) = melyth.engine.picture_pixels(source) else { continue };

        let shows_transparency = source.shows_transparency() && transparent_texels(&shown.rgba);

        if surface.set_picture(*picture, &shown.rgba, shown.width, shown.height, shows_transparency).is_ok() {
            surface.set_picture_revision(*picture, revision);
        }
    }
}

pub fn upload_properties_previews(melyth: &mut MelythEngine, surface: &mut RetainedWindow, editor: &PropertiesEditor) {
    let snapshot = melyth.engine.published_snapshot();
    let wanted: Vec<(PictureId, PictureSource)> = wanted_previews(editor.content())
        .into_iter()
        .filter_map(|(picture, subject)| Some((picture, preview_source_of(&snapshot, subject)?)))
        .collect();

    upload_engine_pictures(melyth, surface, &wanted);
}

fn preview_source_of(engine: &EngineSnapshot, subject: PropertiesPreview) -> Option<PictureSource> {
    let subject = match subject {
        PropertiesPreview::Texture(texture) => return Some(PictureSource::TexturePreview(texture)),
        PropertiesPreview::Light(light) => PreviewSubject::Light { light: LightId(light) },
        PropertiesPreview::Material(material) => {
            let found = engine.material(MaterialId(material))?;

            PreviewSubject::Material { material: found.id, shape: found.preview_render_type }
        }
        PropertiesPreview::World(_) => return None,
    };

    Some(PictureSource::DataPreview(subject))
}
