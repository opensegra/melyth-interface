use crate::panels::panel_subject::PanelSubject;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::texture_user_path;
use melyth_action_values::assets::library::data::block_key::DataBlockKind;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::document::texture_id::TextureId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_engine_session::part_modifier_facts::ModifierFacts;
use melyth_engine_session::snapshot_reads::SnapshotReads;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::viewport_mode::ViewportMode;

const MODIFIER_TEXTURE_FIELDS: [&str; 2] = ["texture", "mask_texture"];
const TEXTURE_SUBJECT_MODE: &str = "brush";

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

fn read_text(engine: &EngineSnapshot, path: &str) -> Option<String> {
    let parsed = PropertyPath::parse(path).ok()?;

    match engine.property(&parsed).ok()?.value? {
        PropertyValue::Text(text) | PropertyValue::Choice(text) => Some(text),
        _ => None,
    }
}

fn texture_users_of(engine: &EngineSnapshot, mode: ViewportMode, part: Option<PartId>) -> Vec<(String, String)> {
    let mut users = Vec::new();

    if let Some(settings) = paint_settings_path(mode) {
        users.push(("Brush".to_owned(), format!("{settings}.brush.texture_slot.texture")));
        if mode == ViewportMode::TexturePaint {
            users.push(("Brush Mask".to_owned(), format!("{settings}.brush.mask_texture_slot.texture")));
        }
    }

    let Some(part) = part else { return users };

    let facts = engine.part_modifier_facts(part);
    let object = format!("objects[\"{}\"]", facts.object_name.replace('\\', "\\\\").replace('"', "\\\""));

    for ModifierFacts { name, .. } in facts.modifiers {
        let owner = format!("{object}.modifiers[\"{}\"]", name.replace('\\', "\\\\").replace('"', "\\\""));
        for field in MODIFIER_TEXTURE_FIELDS {
            let path = format!("{owner}.{field}");
            let readable = PropertyPath::parse(&path).ok().is_some_and(|parsed| engine.property(&parsed).is_ok());

            if readable {
                users.push((name.clone(), path));
            }
        }
    }

    users
}

pub fn add_texture_users(
    engine: &EngineSnapshot,
    mode: ViewportMode,
    part: Option<PartId>,
    chosen: Option<&str>,
    content: &mut PropertiesContent,
) -> Option<ShownTexture> {
    let users = texture_users_of(engine, mode, part);
    let shown_user = chosen
        .and_then(|wanted| users.iter().find(|(_, path)| path == wanted))
        .or_else(|| users.first())
        .map(|(_, path)| path.clone());

    content.texture_users = users;
    content.chosen_texture_user.clone_from(&shown_user);

    let user_path = shown_user?;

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
