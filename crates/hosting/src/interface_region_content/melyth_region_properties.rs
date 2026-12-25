use crate::ffi_host::melyth_engine::MelythEngine;
use melyth_action_values::document::part::id::PartId;
use melyth_interface::region::live_property_reading::live_property_of;
use melyth_interface::region::melyth_region_content::viewport_mode_of;
use melyth_interface::region::melyth_region_properties::{
    BRUSH_ICON, OBJECT_STRUCT_ICON, active_strip_crumb, navigation_of, shown_part_of,
};
use melyth_interface::region::properties_editor::PropertiesEditor;
use melyth_interface::view_state::properties_subject::PropertiesSubject;
use melyth_operators::select_core::engine::engine_reads::EngineReads;
use melyth_action_values::data_keys::key_field::FieldKey;
use melyth_action_values::io::export::property::PropertyPath;
use melyth_operators::properties_property_tools::property_access::engine_property::engine_property_core::property_field_keys::property_field_keys;
use melyth_operators::select_core::engine::engine_snapshot::EngineSnapshot;
use melyth_screen_values::screen_layout::editor_kind::PropertiesTab;
use melyth_screen_values::screen_layout::properties_context_path::{
    PropertiesContext, PropertiesCrumb, PropertiesObjectFacts,
};

pub mod melyth_region_brush_subject;

pub mod melyth_region_content;

pub mod melyth_region_lists;

pub mod melyth_region_node_view;

pub mod melyth_region_physics_commands;

pub fn properties_revision(melyth: &MelythEngine) -> u64 {
    melyth.engine.project().revision()
}

pub fn refresh_properties_values(editor: &mut PropertiesEditor, melyth: &mut MelythEngine, tab: &str) -> bool {
    let revision = melyth.engine.project().revision();
    let published = melyth.engine.published_snapshot();

    let subject = PropertiesSubject { tab: tab.to_owned(), ..editor.shown_subject() };

    editor.request_tab(tab);
    refresh_properties_editor(editor, &published, &subject);

    if editor.active_panels_mut().is_none() {
        return false;
    }

    read_every_shown_value(editor, &published, revision);

    true
}

pub fn read_every_shown_value(editor: &mut PropertiesEditor, engine: &EngineSnapshot, revision: u64) {
    resolve_path_reads(editor, engine);
    editor.note_values_read_through(revision);

    let Some(panels) = editor.active_panels_mut() else { return };

    if !panels.needs_values(revision) {
        return;
    }

    let live = panels.property_paths().iter().map(|path| (path.clone(), live_property_of(engine, path))).collect();

    panels.adopt_values(revision, live);
}

pub fn read_changed_values(
    editor: &mut PropertiesEditor,
    engine: &EngineSnapshot,
    revision: u64,
    changed: &[FieldKey],
) {
    resolve_path_reads(editor, engine);
    editor.note_values_read_through(revision);

    let reached = editor.paths_reached_by(changed);
    if reached.is_empty() {
        return;
    }

    let live = reached
        .into_iter()
        .map(|path| {
            let property = live_property_of(engine, &path);

            (path, property)
        })
        .collect();

    editor.adopt_changed_values(revision, live, changed);
}

fn resolve_path_reads(editor: &mut PropertiesEditor, engine: &EngineSnapshot) {
    let Some(paths) = editor.paths_needing_reads() else { return };

    let resolved = paths
        .into_iter()
        .map(|path| {
            let keys =
                PropertyPath::parse(&path).map(|parsed| property_field_keys(engine, &parsed)).unwrap_or_default();

            (path, keys)
        })
        .collect();

    editor.adopt_path_reads(resolved);
}

pub fn refresh_properties_editor(
    editor: &mut PropertiesEditor,
    engine: &EngineSnapshot,
    subject: &PropertiesSubject,
) -> bool {
    let part = shown_part_of(engine, editor, subject);
    let chosen_texture_user = editor.chosen_texture_user().map(str::to_owned);
    let content = melyth_region_content::properties_content_of(engine, part, chosen_texture_user.as_deref());
    let context = properties_context_of(engine, part, !content.texture_users.is_empty());
    let navigation = navigation_of(&context, subject);
    let content_changed = editor.set_content(content);
    let chosen = editor.chosen_properties_tab().unwrap_or(PropertiesTab::Object);
    let previous = editor.shown_properties_tab();

    let shown = PropertiesTab::shown(chosen, previous, &context, &subject.hidden);
    let navigation_changed = editor.set_navigation(Some(navigation));
    let tab_changed = editor.show_tab(shown.id());

    navigation_changed || tab_changed || content_changed
}

fn properties_context_of(engine: &EngineSnapshot, part: Option<PartId>, has_texture_user: bool) -> PropertiesContext {
    let project = engine.project();
    let part = part.and_then(|id| project.parts().by_id(id));
    let collection = project
        .active_collection_id()
        .and_then(|id| project.collections().by_id(id))
        .map(|collection| collection.name.clone());
    let tool = viewport_mode_of(engine)
        .uses_brushes()
        .then(|| PropertiesCrumb { icon: BRUSH_ICON.to_owned(), title: "Brush".to_owned() });
    let active_strip = active_strip_crumb(engine);
    let Some(part) = part else {
        return PropertiesContext {
            object: None,
            object_data: None,
            collection,
            tool,
            object_facts: None,
            has_texture_user,
            active_strip,
        };
    };

    let kind = &part.kind;
    let mesh_name = part.mesh.and_then(|mesh| project.meshes().by_id(mesh)).map(|block| block.name.clone());
    let object_data = kind.data_title().map(|data_title| PropertiesCrumb {
        icon: kind.data_icon().unwrap_or_default().to_owned(),
        title: mesh_name.unwrap_or_else(|| data_title.to_owned()),
    });
    let holds_bone = kind
        .armature()
        .and_then(|armature| project.armatures().by_id(armature))
        .is_some_and(|block| block.active_bone.is_some());
    let facts = PropertiesObjectFacts {
        holds_modifiers: kind.holds_modifiers(),
        holds_particles: kind.holds_particles(),
        holds_materials: kind.holds_materials(),
        is_light_or_camera: kind.is_light_or_camera(),
        holds_bone,
        holds_pose_bone: holds_bone && project.editing().is_empty(),
    };

    PropertiesContext {
        object: Some(PropertiesCrumb { icon: OBJECT_STRUCT_ICON.to_owned(), title: part.name.clone() }),
        object_data,
        collection,
        tool,
        object_facts: Some(facts),
        has_texture_user,
        active_strip,
    }
}
