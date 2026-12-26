use crate::panels::panel_subject::PanelSubject;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::texture_user_path;
use crate::region::path_key_quoting::quoted;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_engine_session::part_modifier_facts::ModifierFacts;
use melyth_engine_session::physics_facts::PartPhysicsFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

const MODIFIER_TEXTURE_FIELDS: [&str; 2] = ["texture", "mask_texture"];
const TEXTURE_SUBJECT_MODE: &str = "brush";
const ACTIVE_LINE_STYLE: &str = "scene.view_layer.freestyle_settings.linesets.active.linestyle";
const LINE_STYLE_SLOT_COUNT: usize = 18;
const TEXTURE_FIELD_TYPE: &str = "TEXTURE";
const TEXTURE_FIELD_LABEL: &str = "Texture Field";
const SLOT_OWNERS: [&str; 4] = [
    "texture:TextureSlot",
    "texture:LineStyleTextureSlot",
    "texture:ParticleSettingsTextureSlot",
    "texture:BrushTextureSlot",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TextureSlotOwner {
    Brush,
    LineStyle,
    ParticleSystem,
}

#[derive(Clone, Debug)]
struct TextureUser {
    label: String,
    path: String,
    slot: Option<TextureSlotOwner>,
}

pub struct TextureTab {
    pub texture: Option<ShownTexture>,
    pub slot_roots: Vec<(&'static str, String)>,
}

pub struct ShownTexture {
    pub id: u64,
    pub name: String,
    pub subject: PanelSubject,
}

fn paint_settings_path(mode: ViewportMode) -> Option<&'static str> {
    match mode {
        ViewportMode::Sculpt => Some("scene.tool_settings.sculpt"),
        ViewportMode::VertexPaint => Some("scene.tool_settings.vertex_paint"),
        ViewportMode::WeightPaint => Some("scene.tool_settings.weight_paint"),
        ViewportMode::TexturePaint => Some("scene.tool_settings.image_paint"),
        ViewportMode::Object | ViewportMode::Edit | ViewportMode::Pose | ViewportMode::SculptCurves => None,
    }
}

fn read_text(engine: &dyn SnapshotReads, path: &str) -> Option<String> {
    let parsed = PropertyPath::parse(path).ok()?;

    match engine.property_value(&parsed)? {
        PropertyValue::Text(text) | PropertyValue::Choice(text) => Some(text),
        _ => None,
    }
}

fn object_users_of(engine: &dyn SnapshotReads, part: PartId, physics: Option<&PartPhysicsFacts>) -> Vec<TextureUser> {
    let facts = engine.part_modifier_facts(part);
    let object = format!("objects[\"{}\"]", quoted(&facts.object_name));
    let mut users = Vec::new();

    for ModifierFacts { name, .. } in facts.modifiers {
        let owner = format!("{object}.modifiers[\"{}\"]", quoted(&name));
        for field in MODIFIER_TEXTURE_FIELDS {
            let path = format!("{owner}.{field}");
            let readable =
                PropertyPath::parse(&path).ok().and_then(|parsed| engine.property_reading(&parsed)).is_some();

            if readable {
                users.push(TextureUser { label: name.clone(), path, slot: None });
            }
        }
    }

    users.extend(physics.map(|facts| particle_slot_users(&object, facts)).unwrap_or_default());

    let field = format!("{object}.physics.field");
    if read_text(engine, &format!("{field}.type")).is_some_and(|kind| kind == TEXTURE_FIELD_TYPE) {
        users.push(TextureUser { label: TEXTURE_FIELD_LABEL.to_owned(), path: format!("{field}.texture"), slot: None });
    }

    users
}

fn particle_slot_users(object: &str, facts: &PartPhysicsFacts) -> Vec<TextureUser> {
    let active = facts.particle_systems.active;
    let slots = facts.particle_system_lists.get(active).and_then(|lists| lists.texture_slots.as_ref());
    let Some((system, slots)) = facts.particle_systems.rows.get(active).zip(slots) else { return Vec::new() };

    slots
        .rows
        .iter()
        .enumerate()
        .filter(|(_, texture)| !texture.is_empty())
        .map(|(index, _)| TextureUser {
            label: system.clone(),
            path: format!("{object}.physics.particle_systems[{active}].settings.texture_slots[{index}].texture"),
            slot: Some(TextureSlotOwner::ParticleSystem),
        })
        .collect()
}

fn line_style_users(engine: &dyn SnapshotReads) -> Vec<TextureUser> {
    (0..LINE_STYLE_SLOT_COUNT)
        .filter_map(|index| {
            let path = format!("{ACTIVE_LINE_STYLE}.texture_slots[{index}].texture");
            let label = read_text(engine, &path).filter(|name| !name.is_empty())?;

            Some(TextureUser { label, path, slot: Some(TextureSlotOwner::LineStyle) })
        })
        .collect()
}

fn brush_users(mode: ViewportMode) -> Vec<TextureUser> {
    let Some(settings) = paint_settings_path(mode) else { return Vec::new() };

    let user = |label: &str, slot: &str| TextureUser {
        label: label.to_owned(),
        path: format!("{settings}.brush.{slot}.texture"),
        slot: Some(TextureSlotOwner::Brush),
    };
    let mask = (mode == ViewportMode::TexturePaint).then(|| user("Brush Mask", "mask_texture_slot"));

    std::iter::once(user("Brush", "texture_slot")).chain(mask).collect()
}

fn slot_reads(slot: Option<TextureSlotOwner>, mode: ViewportMode) -> [(String, ShownValue); 4] {
    [
        ("context.texture_slot", slot.is_some()),
        ("context.brush", slot == Some(TextureSlotOwner::Brush)),
        ("context.line_style", slot == Some(TextureSlotOwner::LineStyle)),
        ("context.sculpt_object", mode == ViewportMode::Sculpt),
    ]
    .map(|(path, shown)| (path.to_owned(), ShownValue::Flag(shown)))
}

fn slot_roots_of(user: &TextureUser) -> Vec<(&'static str, String)> {
    let slot = user.slot.and_then(|_| user.path.strip_suffix(".texture"));

    slot.map(|slot| SLOT_OWNERS.iter().map(|owner| (*owner, slot.to_owned())).collect()).unwrap_or_default()
}

pub fn add_texture_users(
    engine: &dyn SnapshotReads,
    mode: ViewportMode,
    part: Option<PartId>,
    physics: Option<&PartPhysicsFacts>,
    chosen: Option<&str>,
    content: &mut PropertiesContent,
) -> TextureTab {
    let mut users = line_style_users(engine);

    users.extend(part.map(|part| object_users_of(engine, part, physics)).unwrap_or_default());
    users.extend(brush_users(mode));

    let shown_user =
        chosen.and_then(|wanted| users.iter().find(|user| user.path == wanted)).or_else(|| users.first()).cloned();

    content.local_values.extend(slot_reads(shown_user.as_ref().and_then(|user| user.slot), mode));
    content.texture_users = users.into_iter().map(|user| (user.label, user.path)).collect();
    content.chosen_texture_user = shown_user.as_ref().map(|user| user.path.clone());

    TextureTab {
        slot_roots: shown_user.as_ref().map(slot_roots_of).unwrap_or_default(),
        texture: shown_user.and_then(|user| shown_texture_of(engine, user.path, content)),
    }
}

fn shown_texture_of(
    engine: &dyn SnapshotReads,
    user_path: String,
    content: &mut PropertiesContent,
) -> Option<ShownTexture> {
    content.local_values.push((texture_user_path().to_owned(), ShownValue::Choice(user_path.clone())));

    let name = read_text(engine, &user_path).filter(|name| !name.is_empty())?;
    let id = engine.data_block_id(DataBlockKind::Texture, &name)?;
    let texture = engine.texture_facts(TextureId(id))?;

    Some(ShownTexture {
        id,
        name,
        subject: PanelSubject {
            mode: TEXTURE_SUBJECT_MODE.to_owned(),
            subject_type: texture.type_identifier.to_lowercase(),
            fields: Vec::new(),
        },
    })
}

#[cfg(test)]
mod tests {
    use melyth_engine_session::physics_facts::{ParticleSystemLists, PhysicsHolderKind, PhysicsListRows};

    use super::*;

    fn rows(names: &[&str], active: usize) -> PhysicsListRows {
        PhysicsListRows { rows: names.iter().map(|name| (*name).to_owned()).collect(), active }
    }

    #[test]
    fn the_active_particle_systems_filled_slots_are_users_and_own_the_slot_rows() {
        let slots = ParticleSystemLists { texture_slots: Some(rows(&["", "Clouds"], 0)), ..Default::default() };
        let facts = PartPhysicsFacts {
            name: "Cube".to_owned(),
            holder_kind: PhysicsHolderKind::Mesh,
            modifiers: Vec::new(),
            has_field: false,
            has_collision: false,
            has_rigid_body: false,
            has_rigid_body_constraint: false,
            particle_systems: rows(&["Dust", "Hair"], 1),
            particle_system_lists: vec![ParticleSystemLists::default(), slots],
            canvas_surfaces: None,
            active_canvas_surface: 0,
            point_caches: Vec::new(),
        };
        let users = particle_slot_users("objects[\"Cube\"]", &facts);
        let slot = "objects[\"Cube\"].physics.particle_systems[1].settings.texture_slots[1]";

        assert_eq!(users.len(), 1);
        assert_eq!((users[0].label.as_str(), users[0].path.as_str()), ("Hair", format!("{slot}.texture").as_str()));
        assert!(slot_roots_of(&users[0]).contains(&("texture:ParticleSettingsTextureSlot", slot.to_owned())));
    }

    #[test]
    fn a_modifiers_texture_has_no_slot() {
        let path = "objects[\"Cube\"].modifiers[\"Wave\"].texture".to_owned();
        let user = TextureUser { label: "Wave".to_owned(), path, slot: None };

        assert!(slot_roots_of(&user).is_empty());
        assert!(slot_reads(user.slot, ViewportMode::Object).iter().all(|(_, shown)| *shown == ShownValue::Flag(false)));
    }
}
