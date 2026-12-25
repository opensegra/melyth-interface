use crate::panels::panel_subject::PanelSubject;
use crate::panels::properties_content::PropertiesContent;
use crate::panels::template_widgets::texture_user_path;
use melyth_action_values::document::part::id::PartId;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_action_values::io::export::property::PropertyValue;
use melyth_foundation::interface_draw_list::shown_value::ShownValue;
use melyth_operators::properties_property_tools::property_access::engine::PropertyReads;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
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

    let Some(found) = part.and_then(|id| engine.project().parts().by_id(id)) else {
        return users;
    };

    let object = format!("objects[\"{}\"]", found.name.replace('\\', "\\\\").replace('"', "\\\""));
    let modifiers: Vec<String> = found.modifiers.iter().map(|modifier| modifier.name.clone()).collect();

    for name in modifiers {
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
    let texture = engine.project().textures().iter().find(|texture| texture.name == name)?;

    Some(ShownTexture {
        id: texture.id.0,
        name: texture.name.clone(),
        subject: PanelSubject {
            mode: TEXTURE_SUBJECT_MODE.to_owned(),
            subject_type: texture.settings.type_identifier().to_lowercase(),
            fields: Vec::new(),
        },
    })
}
