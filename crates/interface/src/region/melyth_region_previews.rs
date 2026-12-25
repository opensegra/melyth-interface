use crate::panels::properties_content::PropertiesContent;
use melyth_interface_draw::draw_list::PictureId;

const KIND_SHIFT: u32 = 56;
const VALUE_MASK: u64 = (1 << KIND_SHIFT) - 1;
const PREVIEW_TAG: u64 = 0x80;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PropertiesPreview {
    Material(u64),
    Texture(u64),
    Light(u64),
    World(u64),
}

impl PropertiesPreview {
    fn kind_byte(self) -> u64 {
        match self {
            PropertiesPreview::Material(_) => PREVIEW_TAG,
            PropertiesPreview::Texture(_) => PREVIEW_TAG | 1,
            PropertiesPreview::Light(_) => PREVIEW_TAG | 2,
            PropertiesPreview::World(_) => PREVIEW_TAG | 3,
        }
    }

    fn subject_id(self) -> u64 {
        match self {
            PropertiesPreview::Material(id)
            | PropertiesPreview::Texture(id)
            | PropertiesPreview::Light(id)
            | PropertiesPreview::World(id) => id,
        }
    }
}

pub fn preview_picture_id(subject: PropertiesPreview) -> u64 {
    subject.kind_byte() << KIND_SHIFT | (subject.subject_id() & VALUE_MASK)
}

fn preview_subject_of(picture: u64) -> Option<PropertiesPreview> {
    let subject_id = picture & VALUE_MASK;

    match picture >> KIND_SHIFT {
        kind if kind == PREVIEW_TAG => Some(PropertiesPreview::Material(subject_id)),
        kind if kind == PREVIEW_TAG | 1 => Some(PropertiesPreview::Texture(subject_id)),
        kind if kind == PREVIEW_TAG | 2 => Some(PropertiesPreview::Light(subject_id)),
        kind if kind == PREVIEW_TAG | 3 => Some(PropertiesPreview::World(subject_id)),
        _ => None,
    }
}

pub fn wanted_previews(content: &PropertiesContent) -> Vec<(PictureId, PropertiesPreview)> {
    content
        .pictures
        .iter()
        .filter_map(|(_, picture)| preview_subject_of(*picture).map(|subject| (PictureId(*picture), subject)))
        .collect()
}
